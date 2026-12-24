//! LP (Linear Programming) file support for the [tree-sitter] parsing library.
//!
//! Pass [`LANGUAGE`] to a tree-sitter [`Parser`], then parse LP source:
//!
//! ```
//! let code = r#"
//! min
//!   x
//! subject to
//!   x >= 0
//! end
//! "#;
//! let mut parser = tree_sitter::Parser::new();
//! let language = tree_sitter_lp::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading LP parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [`Parser`]: https://docs.rs/tree-sitter/latest/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_lp() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for this grammar.
///
/// Convert it with `.into()` to get a `tree_sitter::Language`.
// SAFETY: `tree_sitter_lp` is the generated parser's entry point; it takes no
// arguments and returns a pointer to a static `TSLanguage`.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_lp) };

/// The content of the [`node-types.json`] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers/6-static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// The syntax highlighting query for this grammar (`queries/highlights.scm`).
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

/// The local variable query for this grammar (`queries/locals.scm`).
pub const LOCALS_QUERY: &str = include_str!("../../queries/locals.scm");

/// The folding query for this grammar (`queries/folds.scm`).
pub const FOLDS_QUERY: &str = include_str!("../../queries/folds.scm");

/// The indentation query for this grammar (`queries/indents.scm`).
pub const INDENTS_QUERY: &str = include_str!("../../queries/indents.scm");

/// The symbol tagging query for this grammar (`queries/tags.scm`).
pub const TAGS_QUERY: &str = include_str!("../../queries/tags.scm");

#[cfg(test)]
mod tests {
    mod differential;
    mod fixtures;
    mod incremental;
    mod node_types;
    mod queries;
    mod recovery;
    mod smoke;

    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading LP parser");
    }

    #[test]
    fn test_parses_minimal_problem() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading LP parser");
        let tree = parser
            .parse("min\n x\nsubject to\n c1: x >= 0\nend\n", None)
            .expect("parse returned no tree");
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_queries_compile() {
        let language = super::LANGUAGE.into();
        for (name, source) in [
            ("highlights", super::HIGHLIGHTS_QUERY),
            ("locals", super::LOCALS_QUERY),
            ("folds", super::FOLDS_QUERY),
            ("indents", super::INDENTS_QUERY),
            ("tags", super::TAGS_QUERY),
        ] {
            if let Err(e) = tree_sitter::Query::new(&language, source) {
                panic!("{name} query does not compile: {e}");
            }
        }
    }
}
