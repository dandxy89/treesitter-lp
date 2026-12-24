//! Behaviour of the bundled queries over the fixtures and a small model.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use streaming_iterator::StreamingIterator as _;
use tree_sitter::{Node, Parser, Query, QueryCursor};

use super::fixtures::{fixtures_dir, lp_files};
use super::node_types::node_types;

const MODEL: &str = "\
minimize
 obj: 2 x + 3 y
subject to
 cap: x + y <= 10
 c2: z - x >= -4
bounds
 0 <= x <= 40
integers
 y
sos
 s1: S1 ::
 x : 1
end
";

fn language() -> tree_sitter::Language {
    crate::LANGUAGE.into()
}

fn parse(source: &str) -> tree_sitter::Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&language())
        .expect("Error loading LP parser");
    parser.parse(source, None).expect("parse returned no tree")
}

/// `(capture name, node)` pairs a query produces over a tree, in match order.
fn captured<'t>(
    query: &Query,
    tree: &'t tree_sitter::Tree,
    source: &str,
) -> Vec<(String, Node<'t>)> {
    let names = query.capture_names();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, tree.root_node(), source.as_bytes());
    let mut found = Vec::new();
    while let Some(m) = matches.next() {
        for capture in m.captures() {
            found.push((names[capture.index as usize].to_string(), capture.node));
        }
    }
    found
}

/// The same with the text of each node.
fn captures(query_source: &str, source: &str) -> Vec<(String, String)> {
    let query = Query::new(&language(), query_source).expect("query compiles");
    captured(&query, &parse(source), source)
        .into_iter()
        .map(|(name, node)| (name, source[node.byte_range()].to_string()))
        .collect()
}

fn set_of(found: &[(String, String)], capture: &str) -> BTreeSet<String> {
    names_of(found, capture).into_iter().collect()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(ToString::to_string).collect()
}

fn names_of(found: &[(String, String)], capture: &str) -> Vec<String> {
    found
        .iter()
        .filter(|(c, _)| c == capture)
        .map(|(_, t)| t.clone())
        .collect()
}

#[test]
fn tags_define_constraint_objective_and_sos_names() {
    let found = captures(crate::TAGS_QUERY, MODEL);
    // Each definition is paired with the `@name` capture holding its name.
    let defined: Vec<String> = names_of(&found, "definition.constant");
    assert_eq!(defined.len(), 4, "{defined:?}");
    let names: BTreeSet<String> = names_of(&found, "name").into_iter().collect();
    for expected in ["obj", "cap", "c2", "s1"] {
        assert!(
            names.contains(expected),
            "no tag named {expected}: {names:?}"
        );
    }
}

#[test]
fn tags_reference_variables_in_expressions_and_sos_entries() {
    let found = captures(crate::TAGS_QUERY, MODEL);
    let references: BTreeSet<String> = names_of(&found, "reference.variable").into_iter().collect();
    let expected: BTreeSet<String> = ["x", "y", "z"].map(String::from).into();
    assert_eq!(references, expected);
}

#[test]
fn tags_define_variables_in_bounds_and_type_sections() {
    let found = captures(crate::TAGS_QUERY, MODEL);
    // The bound is tagged as a whole, the integer by its name alone.
    assert_eq!(
        set_of(&found, "definition.variable"),
        set(&["0 <= x <= 40", "y"])
    );
}

#[test]
fn tags_use_only_known_capture_names() {
    let query = Query::new(&language(), crate::TAGS_QUERY).expect("tags query compiles");
    for name in query.capture_names() {
        assert!(
            *name == "name" || name.starts_with("definition.") || name.starts_with("reference."),
            "unexpected tags capture `{name}`"
        );
    }
}

#[test]
fn every_fixture_has_tagged_definitions() {
    for path in lp_files(&fixtures_dir()) {
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let found = captures(crate::TAGS_QUERY, &source);
        assert!(
            !names_of(&found, "definition.constant").is_empty(),
            "{} has no tagged definitions",
            path.display()
        );
        assert!(
            !names_of(&found, "reference.variable").is_empty(),
            "{} has no tagged references",
            path.display()
        );
    }
}

/// The fixtures and the highlight tests: together they must show every section
/// and keyword of the grammar.
fn query_samples() -> Vec<PathBuf> {
    let mut files = lp_files(&fixtures_dir());
    files.extend(lp_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("test/highlight"),
    ));
    files
}

fn leaves<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    if node.child_count() == 0 {
        out.push(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        leaves(child, out);
    }
}

/// A token added to the grammar must get a highlight too.
#[test]
fn highlights_cover_every_token() {
    let query = Query::new(&language(), crate::HIGHLIGHTS_QUERY).expect("query compiles");
    let mut keywords = BTreeSet::new();
    for path in query_samples() {
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let tree = parse(&source);
        let mut highlighted = HashSet::new();
        for (name, node) in captured(&query, &tree, &source) {
            highlighted.insert(node.id());
            // `comparison_operator` is captured, its `<=` child is not.
            let mut cursor = node.walk();
            highlighted.extend(node.children(&mut cursor).map(|child| child.id()));
            if name.starts_with("keyword") {
                keywords.insert(node.kind().to_string());
            }
        }
        let mut tokens = Vec::new();
        leaves(tree.root_node(), &mut tokens);
        for token in tokens {
            assert!(
                highlighted.contains(&token.id()),
                "{}: `{}` at {} has no highlight",
                path.display(),
                token.kind(),
                token.start_position()
            );
        }
    }
    let expected: BTreeSet<String> = node_types()
        .into_iter()
        .map(|(kind, _, _)| kind)
        .filter(|kind| kind.ends_with("_keyword") || kind == "sense" || kind == "end_marker")
        .collect();
    assert_eq!(keywords, expected, "keywords highlighted in the samples");
}

#[test]
fn locals_resolve_variables_declared_in_sections() {
    let found = captures(crate::LOCALS_QUERY, MODEL);
    assert_eq!(set_of(&found, "local.definition"), set(&["x", "y"]));
    assert_eq!(set_of(&found, "local.reference"), set(&["x", "y", "z"]));
    assert_eq!(names_of(&found, "local.scope"), [MODEL]);
}

/// Every kind of section folds and indents its body.
#[test]
fn folds_and_indents_cover_every_section() {
    let expected: BTreeSet<String> = node_types()
        .into_iter()
        .map(|(kind, _, _)| kind)
        .filter(|kind| kind.ends_with("_section"))
        .collect();
    assert!(!expected.is_empty(), "no section kinds in node-types.json");
    for (source, capture) in [
        (crate::FOLDS_QUERY, "fold"),
        (crate::INDENTS_QUERY, "indent.begin"),
    ] {
        let query = Query::new(&language(), source).expect("query compiles");
        let mut found = BTreeSet::new();
        for path in query_samples() {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            let tree = parse(&text);
            found.extend(
                captured(&query, &tree, &text)
                    .into_iter()
                    .filter(|(name, _)| name == capture)
                    .map(|(_, node)| node.kind().to_string()),
            );
        }
        assert_eq!(found, expected, "sections captured as @{capture}");
    }
}

#[test]
fn every_query_file_is_exported() {
    let exported = [
        ("highlights.scm", crate::HIGHLIGHTS_QUERY),
        ("locals.scm", crate::LOCALS_QUERY),
        ("folds.scm", crate::FOLDS_QUERY),
        ("indents.scm", crate::INDENTS_QUERY),
        ("tags.scm", crate::TAGS_QUERY),
    ];
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("queries");
    let files: BTreeSet<String> = fs::read_dir(&dir)
        .expect("queries/ is readable")
        .map(|entry| entry.expect("entry is readable").file_name())
        .map(|name| name.into_string().expect("file name is UTF-8"))
        .collect();
    assert_eq!(files, set(&exported.map(|(file, _)| file)));
    for (file, query) in exported {
        let source = fs::read_to_string(dir.join(file)).expect("query is readable");
        assert_eq!(query, source, "{file}");
    }
}
