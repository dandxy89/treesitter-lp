"""Tree-sitter grammar for LP (Linear Programming) files.

Use :func:`language` with ``tree_sitter.Language`` to build a parser.
"""

from importlib.resources import files as _files
from pathlib import Path as _Path

from ._binding import language

# Exported name: the file holding it, in the repository checkout.
_FILES = {
    "HIGHLIGHTS_QUERY": "queries/highlights.scm",
    "LOCALS_QUERY": "queries/locals.scm",
    "FOLDS_QUERY": "queries/folds.scm",
    "INDENTS_QUERY": "queries/indents.scm",
    "TAGS_QUERY": "queries/tags.scm",
    "NODE_TYPES": "src/node-types.json",
}

__all__ = [
    "language",
    "HIGHLIGHTS_QUERY",
    "LOCALS_QUERY",
    "FOLDS_QUERY",
    "INDENTS_QUERY",
    "TAGS_QUERY",
    "NODE_TYPES",
]


def __getattr__(name):
    # Read lazily. Built wheels bundle the files (without `src/`); an editable
    # install reads them from the repository checkout instead.
    if name in _FILES:
        file = _files(__package__) / _FILES[name].removeprefix("src/")
        if not file.is_file():
            file = _Path(__file__).resolve().parents[3] / _FILES[name]
        globals()[name] = text = file.read_text(encoding="utf-8")
        return text
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


def __dir__():
    return sorted({*globals(), *__all__})
