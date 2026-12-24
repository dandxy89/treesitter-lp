import ast
import json
from importlib.resources import files
from pathlib import Path
from unittest import TestCase

from tree_sitter import Language, Parser, Query, QueryCursor

import tree_sitter_lp

QUERIES = {
    f"{path.stem.upper()}_QUERY": path
    for path in (Path(__file__).parents[3] / "queries").glob("*.scm")
}


class TestLanguage(TestCase):
    def test_parses_a_model(self):
        parser = Parser(Language(tree_sitter_lp.language()))
        tree = parser.parse(b"min\n obj: x\nst\n c1: x >= 1\nend\n")
        self.assertEqual(tree.root_node.type, "source_file")
        self.assertFalse(tree.root_node.has_error)


class TestExports(TestCase):
    def test_every_query_file_is_exported_and_compiles(self):
        self.assertTrue(QUERIES, "no query files found")
        language = Language(tree_sitter_lp.language())
        for name, path in QUERIES.items():
            with self.subTest(query=name):
                source = getattr(tree_sitter_lp, name)
                self.assertEqual(source, path.read_text(encoding="utf-8"))
                Query(language, source)

    def test_node_types_describe_the_language(self):
        language = Language(tree_sitter_lp.language())
        named = [n["type"] for n in json.loads(tree_sitter_lp.NODE_TYPES) if n["named"]]
        self.assertIn("source_file", named)
        for kind in named:
            self.assertIsNotNone(language.id_for_node_kind(kind, True), kind)

    def test_stub_declares_exactly_the_exports(self):
        stub = ast.parse((files(tree_sitter_lp) / "__init__.pyi").read_text("utf-8"))
        declared = {n.target.id for n in stub.body if isinstance(n, ast.AnnAssign)}
        declared |= {n.name for n in stub.body if isinstance(n, ast.FunctionDef)}
        self.assertEqual(declared, set(tree_sitter_lp.__all__))
        self.assertLessEqual({*QUERIES, "NODE_TYPES", "language"}, declared)
        self.assertLessEqual(declared, set(dir(tree_sitter_lp)))

    def test_unknown_attribute_is_an_error(self):
        with self.assertRaises(AttributeError):
            tree_sitter_lp.INJECTIONS_QUERY

    def test_tags_find_definitions(self):
        language = Language(tree_sitter_lp.language())
        tree = Parser(language).parse(b"min\n obj: x\nst\n c1: x >= 1\nend\n")
        query = Query(language, tree_sitter_lp.TAGS_QUERY)
        captures = QueryCursor(query).captures(tree.root_node)
        names = {node.text for node in captures["name"]}
        self.assertEqual(names, {b"obj", b"c1", b"x"})
        self.assertEqual(len(captures["definition.constant"]), 2)
        self.assertEqual(len(captures["reference.variable"]), 2)
