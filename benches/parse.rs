//! Parse throughput over a generated 50 000-row model, plus
//! incremental reparses after a one-character edit.
//!
//! Run with `cargo bench`; `cargo bench --no-run` only builds it.

// `criterion_group!` generates an undocumented public function.
#![allow(missing_docs)]

use std::fmt::Write as _;
use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{criterion_group, criterion_main, BenchmarkGroup, Criterion, Throughput};
use tree_sitter::{InputEdit, Parser, Point};

const ROWS: usize = 50_000;
const COLUMNS: usize = 5_000;

/// A deterministic model with `ROWS` constraints over `COLUMNS` variables.
fn generate() -> String {
    let mut s = String::with_capacity(ROWS * 48);
    s.push_str("Minimize\n obj:");
    for c in 0..COLUMNS {
        write!(s, " + {} x{c}", c % 9 + 1).expect("writing to a String cannot fail");
    }
    s.push_str("\nSubject To\n");
    for r in 0..ROWS {
        let (a, b, c) = (r % COLUMNS, (r * 7 + 1) % COLUMNS, (r * 13 + 2) % COLUMNS);
        writeln!(
            s,
            " row{r}: {} x{a} + {} x{b} - x{c} >= {}",
            r % 5 + 1,
            r % 3 + 1,
            r % 40
        )
        .expect("writing to a String cannot fail");
    }
    s.push_str("Bounds\n");
    for c in 0..COLUMNS {
        writeln!(s, " 0 <= x{c} <= {}", c % 90 + 10).expect("writing to a String cannot fail");
    }
    s.push_str("End\n");
    s
}

fn parser() -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_lp::LANGUAGE.into())
        .expect("Error loading LP parser");
    parser
}

/// Reparse `source` after replacing the character at byte `at` with a `9` or,
/// at a letter, a `z`.
fn bench_edit(group: &mut BenchmarkGroup<'_, WallTime>, name: &str, source: &str, at: usize) {
    let mut parser = parser();
    let tree = parser.parse(source, None).expect("parse returned no tree");
    let is_letter = source.as_bytes()[at].is_ascii_alphabetic();
    let mut edited = source.to_owned();
    edited.replace_range(at..=at, if is_letter { "z" } else { "9" });
    debug_assert_ne!(source, edited);
    let row = source[..at].matches('\n').count();
    let column = at - source[..at].rfind('\n').map_or(0, |nl| nl + 1);
    let edit = InputEdit {
        start_byte: at,
        old_end_byte: at + 1,
        new_end_byte: at + 1,
        start_position: Point::new(row, column),
        old_end_position: Point::new(row, column + 1),
        new_end_position: Point::new(row, column + 1),
    };
    group.bench_function(name, |b| {
        b.iter_batched(
            || {
                let mut old = tree.clone();
                old.edit(&edit);
                old
            },
            |old| {
                black_box(
                    parser
                        .parse(black_box(&edited), Some(&old))
                        .expect("parse returned no tree"),
                )
            },
            criterion::BatchSize::LargeInput,
        );
    });
}

fn bench_parse(c: &mut Criterion) {
    let source = generate();
    debug_assert!(source.lines().count() > ROWS);
    let mut parser = parser();
    let check = parser.parse(&source, None).expect("parse returned no tree");
    assert!(
        !check.root_node().has_error(),
        "the generated benchmark model must parse cleanly"
    );

    let mut group = c.benchmark_group("parse");
    group.sample_size(10);
    group.throughput(Throughput::Bytes(source.len() as u64));
    group.bench_function("full_50k_rows", |b| {
        b.iter(|| {
            black_box(
                parser
                    .parse(black_box(&source), None)
                    .expect("parse returned no tree"),
            )
        });
    });

    // Change the digit of the first row's right-hand side and reparse.
    let at = source.find(" >= ").expect("model has a constraint") + 4;
    bench_edit(&mut group, "incremental_one_char_edit", &source, at);

    // Rename a constraint that follows a block comment on its line: the
    // scanner reads that word for the comment, and must not leave it in the
    // state of every later token, or none of them can be reused.
    let commented = source.replacen(" row0:", "\\* note *\\ row0:", 1);
    let at = commented.find("row0:").expect("model has a first row");
    bench_edit(&mut group, "incremental_name_after_comment", &commented, at);
    group.finish();
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
