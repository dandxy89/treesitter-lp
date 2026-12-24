//! Fuzz target `parse`.
//!
//! Invariants, for any byte string and any single edit of it (the last six
//! bytes of the input choose the edit):
//! 1. parsing never panics or hangs;
//! 2. the root node lies inside the input;
//! 3. when the edited text has no syntax error, reparsing it incrementally
//!    gives the tree, positions included, of parsing it from scratch;
//! 4. when the original text has none, undoing the edit gives its tree back.
//!
//! With a syntax error the two trees may differ: which of several equally
//! cheap recoveries tree-sitter picks depends on the nodes it could reuse (see
//! `bindings/rust/tests/incremental.rs`).
//!
//! Run from the repository root, starting from the checked-in seeds:
//! `mkdir -p fuzz/corpus/parse`, then
//! `cargo +nightly fuzz run parse fuzz/corpus/parse fuzz/seeds`.

#![no_main]

use libfuzzer_sys::fuzz_target;
use tree_sitter::{InputEdit, Parser, Point, Tree};

/// Trailing bytes of the input that choose the edit; the rest is the text.
const PARAMS: usize = 6;

/// The `Point` of byte offset `at`.
fn point(text: &[u8], at: usize) -> Point {
    let before = &text[..at];
    let row = before.iter().filter(|&&b| b == b'\n').count();
    let line_start = before
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |nl| nl + 1);
    Point::new(row, at - line_start)
}

/// Fail unless the trees have the same nodes at the same places.
fn assert_same(incremental: &Tree, fresh: &Tree, what: &str) {
    let (mut a, mut b) = (incremental.walk(), fresh.walk());
    loop {
        let (x, y) = (a.node(), b.node());
        assert_eq!(
            (x.kind_id(), x.range(), a.field_id(), x.is_missing()),
            (y.kind_id(), y.range(), b.field_id(), y.is_missing()),
            "{what}: {} instead of {}",
            incremental.root_node().to_sexp(),
            fresh.root_node().to_sexp()
        );
        let down = a.goto_first_child();
        assert_eq!(down, b.goto_first_child(), "{what}: a node lost children");
        if down {
            continue;
        }
        loop {
            let next = a.goto_next_sibling();
            assert_eq!(next, b.goto_next_sibling(), "{what}: a node lost siblings");
            if next {
                break;
            }
            let up = a.goto_parent();
            assert_eq!(up, b.goto_parent(), "{what}: different depths");
            if !up {
                return;
            }
        }
    }
}

fuzz_target!(|data: &[u8]| {
    // Bound the work per run: the target also reparses.
    if data.len() <= PARAMS || data.len() > 8192 {
        return;
    }
    let (text, params) = data.split_at(data.len() - PARAMS);
    let scale = |byte: u8, modulus: usize| usize::from(byte) * 257 % (modulus + 1);

    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_lp::LANGUAGE.into())
        .expect("Error loading LP parser");

    let original = parser.parse(text, None).expect("parse returned no tree");
    assert!(original.root_node().end_byte() <= text.len());
    let mut tree = original.clone();

    // Replace `text[start..end]` with a slice copied from elsewhere in the text.
    let start = scale(params[0], text.len());
    let end = (start + scale(params[1], 64)).min(text.len());
    let from = scale(params[2], text.len());
    let to = (from + scale(params[3], 64)).min(text.len());
    let inserted = &text[from..to];

    let mut edited = text[..start].to_vec();
    edited.extend_from_slice(inserted);
    edited.extend_from_slice(&text[end..]);

    let new_end = start + inserted.len();
    let edit = InputEdit {
        start_byte: start,
        old_end_byte: end,
        new_end_byte: new_end,
        start_position: point(text, start),
        old_end_position: point(text, end),
        new_end_position: point(&edited, new_end),
    };
    tree.edit(&edit);
    let mut incremental = parser
        .parse(&edited, Some(&tree))
        .expect("incremental parse returned no tree");
    let fresh = parser
        .parse(&edited, None)
        .expect("fresh parse returned no tree");
    assert!(incremental.root_node().end_byte() <= edited.len());
    if !fresh.root_node().has_error() {
        assert_same(&incremental, &fresh, "edited");
    }

    if !original.root_node().has_error() {
        incremental.edit(&InputEdit {
            old_end_byte: edit.new_end_byte,
            new_end_byte: edit.old_end_byte,
            old_end_position: edit.new_end_position,
            new_end_position: edit.old_end_position,
            ..edit
        });
        let undone = parser
            .parse(text, Some(&incremental))
            .expect("undoing parse returned no tree");
        assert_same(&undone, &original, "undone");
    }
});
