//! Incremental parsing: after any edit, reparsing with the old tree must give
//! the tree a fresh parse gives, node for node and position for position.
//!
//! This is where the external scanner is most exposed. It looks far ahead (a
//! `:` after a name may sit behind several comments) and carries state from a
//! block comment to the next token (`Scanner.carry`), so a stale node could be
//! reused if either went unaccounted for. The edits therefore aim at comments,
//! line breaks, line-start keywords, colons and names.
//!
//! Two properties are exact: a text without syntax errors reparses to the
//! fresh tree, and undoing the edits, through whatever broken states they led
//! to, gives the original tree back. On text *with* a syntax error a rare
//! difference (about one case in ten thousand) is tree-sitter's: which of
//! several equally cheap recoveries it picks depends on the nodes it could
//! reuse. It happens at the same rate with a scanner that never returns a
//! token, so those cases are only counted, and must stay rare.
//!
//! Run more cases, or another seed, with
//! `LP_EDIT_CASES=1000000 LP_EDIT_SEED=7 cargo test incremental`.

use std::fmt::Write as _;
use std::fs;
use std::num::NonZeroU16;
use std::ops::Range;

use tree_sitter::{InputEdit, Parser, Point, Tree};

use super::differential::tests::{env_number, generate};
use super::fixtures::{fixtures_dir, lp_files};
use super::smoke::{point, Rng, NOISE};

/// Snippets that change how the text around them is read.
const SNIPPETS: &[&str] = &[
    "\n",
    ":",
    "::",
    "\\",
    "\\*",
    "*\\",
    "\nst\n",
    "\nst:",
    "\nbounds\n",
    "\nbin ",
    "\ngen",
    " cons",
    "\nend\n",
    "\nsos\n",
    "\nsemi-continuous\n",
    " multi-objectives",
    "bin",
    "end",
    "s.t.",
    "inf",
    "x",
    " c1:",
    "1",
    "-",
    ">",
    "->",
    "=",
    "[",
    "]",
    " 3 x + ",
];

/// What may separate two tokens. Swapping one for another keeps most files
/// valid while it moves line starts and comments, and so changes keywords.
const SEPARATORS: &[&str] = &[
    " ",
    "\n",
    "\r\n",
    "\t",
    "\n\n ",
    " \\* c *\\ ",
    "\\* a\n b *\\",
    "\n\\* c *\\ ",
    " \\* a\n*\\ \\* b *\\ ",
    " \\* x **\\\n",
    " \\ note: x\n",
    "\n\\\n",
];

/// Replace `start..end` of the text by `inserted`.
#[derive(Clone, Debug)]
struct Edit {
    start: usize,
    end: usize,
    inserted: Vec<u8>,
}

impl Edit {
    /// Apply the edit and return the one that undoes it.
    fn apply(&self, text: &mut Vec<u8>) -> Self {
        assert!(self.start <= self.end && self.end <= text.len());
        let removed = text
            .splice(self.start..self.end, self.inserted.iter().copied())
            .collect();
        Self {
            start: self.start,
            end: self.start + self.inserted.len(),
            inserted: removed,
        }
    }

    /// Apply the edit to the text and tell the tree about it.
    fn apply_with_tree(&self, text: &mut Vec<u8>, tree: &mut Tree) -> Self {
        let start_position = point(text, self.start);
        let old_end_position = point(text, self.end);
        let undo = self.apply(text);
        tree.edit(&InputEdit {
            start_byte: self.start,
            old_end_byte: self.end,
            new_end_byte: undo.end,
            start_position,
            old_end_position,
            new_end_position: point(text, undo.end),
        });
        undo
    }
}

/// All a consumer can observe of a node. `to_sexp` alone would miss wrong
/// positions and anonymous tokens.
// Independent node flags, not a state machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, PartialEq, Eq)]
struct NodeShape<'t> {
    depth: u32,
    kind: &'t str,
    field: Option<NonZeroU16>,
    bytes: Range<usize>,
    points: Range<Point>,
    named: bool,
    extra: bool,
    missing: bool,
    has_error: bool,
}

/// Every node in document order.
fn shape(tree: &Tree) -> Vec<NodeShape<'_>> {
    let mut cursor = tree.walk();
    let mut nodes = Vec::new();
    loop {
        let node = cursor.node();
        nodes.push(NodeShape {
            depth: cursor.depth(),
            kind: node.kind(),
            field: cursor.field_id(),
            bytes: node.byte_range(),
            points: node.start_position()..node.end_position(),
            named: node.is_named(),
            extra: node.is_extra(),
            missing: node.is_missing(),
            has_error: node.has_error(),
        });
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return nodes;
            }
        }
    }
}

/// The first place the trees differ; `None` when they are the same.
fn difference(incremental: &Tree, fresh: &Tree) -> Option<String> {
    let (incremental, fresh) = (shape(incremental), shape(fresh));
    if incremental == fresh {
        return None;
    }
    let same = incremental
        .iter()
        .zip(&fresh)
        .take_while(|(a, b)| a == b)
        .count();
    Some(format!(
        "incremental: {:?}\n      fresh: {:?}",
        incremental.get(same),
        fresh.get(same)
    ))
}

/// Swap a run of blanks for another separator; `None` when the text has none
/// at or after a random place.
fn separator_edit(rng: &mut Rng, text: &[u8]) -> Option<Edit> {
    let from = rng.below(text.len() + 1);
    let start = from + text[from..].iter().position(u8::is_ascii_whitespace)?;
    let run = text[start..]
        .iter()
        .take_while(|b| b.is_ascii_whitespace())
        .count();
    Some(Edit {
        start,
        end: start + run,
        inserted: SEPARATORS[rng.below(SEPARATORS.len())].into(),
    })
}

/// Splice noise, a snippet or a copied piece of the text over a random range.
fn splice_edit(rng: &mut Rng, text: &[u8]) -> Edit {
    let start = rng.below(text.len() + 1);
    let longest = [1, 2, 6, 40][rng.below(4)];
    let end = (start + rng.below(longest)).min(text.len());
    let inserted = match rng.below(8) {
        0..=3 => SNIPPETS[rng.below(SNIPPETS.len())].into(),
        4 => NOISE[rng.below(NOISE.len())].to_vec(),
        5 => {
            let from = rng.below(text.len() + 1);
            text[from..(from + rng.below(48)).min(text.len())].to_vec()
        }
        _ => Vec::new(),
    };
    Edit {
        start,
        end,
        inserted,
    }
}

#[derive(Default)]
struct Tally {
    cases: u64,
    /// Edited texts without a syntax error, compared exactly.
    valid: u64,
    /// Texts with a syntax error where the recovered trees differ.
    recovered_differently: u64,
}

/// Edit `text` up to four times, then undo it all, checking both ends.
fn check(parser: &mut Parser, rng: &mut Rng, source: &[u8], tally: &mut Tally) {
    let original = parser.parse(source, None).expect("parse returned no tree");
    let mut text = source.to_vec();
    let mut tree = original.clone();
    // Most cases only move separators, so the edited text is often valid.
    let gentle = rng.below(3) > 0;
    // Editors reparse after each edit or after a batch of them.
    let batched = rng.below(4) == 0;
    let mut reparse = |text: &[u8], tree: &Tree| {
        parser
            .parse(text, Some(tree))
            .expect("incremental parse returned no tree")
    };

    let (mut edits, mut undo) = (Vec::new(), Vec::new());
    for _ in 0..=rng.below(4) {
        let separator = if gentle {
            separator_edit(rng, &text)
        } else {
            None
        };
        let edit = separator.unwrap_or_else(|| splice_edit(rng, &text));
        undo.push(edit.apply_with_tree(&mut text, &mut tree));
        edits.push(edit);
        if !batched {
            tree = reparse(&text, &tree);
        }
    }
    if batched {
        tree = reparse(&text, &tree);
    }
    let edited = text.clone();
    let edited_tree = tree.clone();

    for edit in undo.iter().rev() {
        edit.apply_with_tree(&mut text, &mut tree);
        tree = reparse(&text, &tree);
    }
    assert_eq!(text, source, "undoing the edits must restore the text");

    let fresh = parser
        .parse(&edited, None)
        .expect("fresh parse returned no tree");
    let describe = |what: &str, difference: &str| {
        format!(
            "{what} (batched: {batched})\n{difference}\nsource: {:?}\nedits: {edits:?}\nedited: {:?}",
            String::from_utf8_lossy(source),
            String::from_utf8_lossy(&edited),
        )
    };

    tally.cases += 1;
    let edited_is_valid = !fresh.root_node().has_error();
    tally.valid += u64::from(edited_is_valid);
    if let Some(found) = difference(&edited_tree, &fresh) {
        assert!(
            !edited_is_valid,
            "{}",
            describe("the edited text is valid, but reparses differently", &found)
        );
        tally.recovered_differently += 1;
    }
    if let Some(found) = difference(&tree, &original) {
        assert!(
            original.root_node().has_error(),
            "{}",
            describe("undoing the edits gives another tree", &found)
        );
        tally.recovered_differently += 1;
    }
}

#[test]
fn incremental_reparse_equals_fresh_parse() {
    let mut parser = Parser::new();
    parser
        .set_language(&crate::LANGUAGE.into())
        .expect("Error loading LP parser");
    let cases = env_number("LP_EDIT_CASES", 3_000);
    let seed = env_number("LP_EDIT_SEED", 1);
    // xorshift needs a state other than 0.
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut tally = Tally::default();

    for path in lp_files(&fixtures_dir()) {
        let source =
            fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        // The generated medium fixture is large: fewer rounds keep this quick.
        let rounds = if source.len() > 8_000 { 5 } else { 100 };
        for _ in 0..rounds {
            check(&mut parser, &mut rng, &source, &mut tally);
        }
    }
    // The differential generator's files are denser in adversarial names,
    // comments and line breaks than the fixtures.
    for _ in 0..cases {
        let source = generate::lp_file(rng.next()).into_bytes();
        check(&mut parser, &mut rng, &source, &mut tally);
    }

    eprintln!(
        "{} cases, {} valid after the edits, {} recovered differently",
        tally.cases, tally.valid, tally.recovered_differently
    );
    assert!(
        tally.valid * 4 > tally.cases,
        "too few edited texts are valid to compare exactly"
    );
    assert!(
        tally.recovered_differently * 1_000 <= tally.cases,
        "error recovery depends on the old tree too often"
    );
}

/// Reparsing must also be cheap: a constraint far after the edit is reused, not
/// parsed again. Scanner state left over from the word after a block comment
/// would differ from the old tree's for the rest of the file, and nothing there
/// could be reused.
#[test]
fn editing_a_word_after_a_block_comment_keeps_later_nodes() {
    const LAST: &str = "c199: x + y >= 199";
    let mut source = String::from("min\n obj: x\nst\n\\* note *\\ row0: x >= 1\n");
    for i in 0..200 {
        writeln!(source, " c{i}: x + y >= {i}").expect("writing to a String cannot fail");
    }
    source.push_str("end\n");
    let last = source
        .find(LAST)
        .expect("the last constraint is in the file");
    let at = source.find("row0").expect("the edited name is in the file");

    let mut parser = Parser::new();
    parser
        .set_language(&crate::LANGUAGE.into())
        .expect("Error loading LP parser");
    // An id is the place a node has in its parent, and the list holding the
    // constraints is rebuilt; so look at a child of the constraint.
    let expression = |tree: &Tree, start: usize| {
        let constraint = tree
            .root_node()
            .named_descendant_for_byte_range(start, start + LAST.len())
            .expect("the constraint has a node");
        assert_eq!(constraint.kind(), "constraint");
        let expression = constraint.named_child(1).expect("it has an expression");
        assert_eq!(expression.kind(), "linear_expression");
        expression.id()
    };

    let mut text = source.into_bytes();
    let mut old = parser.parse(&text, None).expect("parse returned no tree");
    let edit = Edit {
        start: at,
        end: at + "row0".len(),
        inserted: b"other".to_vec(),
    };
    edit.apply_with_tree(&mut text, &mut old);
    let new = parser
        .parse(&text, Some(&old))
        .expect("incremental parse returned no tree");
    assert!(!new.root_node().has_error());
    // `old` is still alive, so equal ids mean one shared node.
    assert_eq!(
        expression(&old, last + 1),
        expression(&new, last + 1),
        "the last constraint was parsed again"
    );
}
