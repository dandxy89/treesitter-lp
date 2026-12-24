//! Stable-toolchain smoke test with the same invariants as the cargo-fuzz
//! target (`fuzz/fuzz_targets/parse.rs`), driven by a fixed-seed generator:
//! parsing never panics and the root lies inside the input. Incremental
//! reparses are covered in `incremental.rs`.

use std::fmt::Write as _;

use tree_sitter::{Parser, Point};

/// xorshift64*: deterministic, no dependency.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        debug_assert!(n > 0, "empty range");
        let n = u64::try_from(n).expect("range fits in u64");
        usize::try_from(self.next() % n).expect("below a usize bound")
    }
}

fn bytecount(bytes: &[u8]) -> usize {
    bytes.split(|&b| b == b'\n').count() - 1
}

/// The position of byte `at`, as tree-sitter counts it (columns in bytes).
pub fn point(text: &[u8], at: usize) -> Point {
    let before = &text[..at];
    let row = bytecount(before);
    let line_start = before
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |nl| nl + 1);
    Point::new(row, at - line_start)
}

pub const NOISE: &[&[u8]] = &[
    b"\n",
    b" ",
    b"+",
    b"-",
    b">=",
    b"<=",
    b":",
    b"::",
    b"[",
    b"]",
    b"\\* ",
    b"*\\",
    b"\\",
    b"st\n",
    b"bounds\n",
    b"end\n",
    b"\xc3\xa9",
    b"\xff",
    b"0",
    b"1e",
    b"inf",
    b"->",
];

#[test]
fn random_bytes_never_panic_and_stay_inside_the_input() {
    let mut parser = Parser::new();
    parser
        .set_language(&crate::LANGUAGE.into())
        .expect("Error loading LP parser");
    let mut rng = Rng(42);
    for _ in 0..2_000 {
        let len = rng.below(200);
        let text: Vec<u8> = (0..len)
            .map(|_| match rng.below(4) {
                0 => NOISE[rng.below(NOISE.len())][0],
                1 => b"abxyz019 \n"[rng.below(10)],
                _ => (rng.next() & 0xff) as u8,
            })
            .collect();
        let tree = parser.parse(&text, None).expect("parse returned no tree");
        assert!(tree.root_node().end_byte() <= text.len());
    }
}

#[test]
fn deeply_repeated_input_parses_without_overflow() {
    let mut parser = Parser::new();
    parser
        .set_language(&crate::LANGUAGE.into())
        .expect("Error loading LP parser");
    let mut text = String::from("min\n obj: x\nst\n");
    for i in 0..5_000 {
        writeln!(text, " c{i}: x + [ x ^ 2 ] <= {i}").expect("writing to a String cannot fail");
    }
    let tree = parser.parse(&text, None).expect("parse returned no tree");
    assert!(!tree.root_node().has_error());
    let brackets = "[".repeat(10_000);
    let tree = parser
        .parse(format!("min\n obj: x {brackets}\nst\n c: x >= 1\n"), None)
        .expect("parse returned no tree");
    assert!(tree.root_node().end_byte() > 0);
}
