#!/usr/bin/env python3
"""Keep the VS Code grammar in sync with the interpreter's keyword list.

The grammar is JSON with a few regex `match` strings. This script reads the
keyword table out of `src/keyword_list.rs` and compares it with the words the
grammar highlights, so adding or removing a keyword fails CI until both sides
agree.

Usage: python3 extensions/check_keywords.py
Exit code: 0 when in sync, 1 otherwise.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KEYWORD_SOURCE = ROOT / "src" / "keyword_list.rs"
GRAMMAR = ROOT / "extensions" / "syntaxes" / "framyr.tmLanguage.json"

ARM_RE = re.compile(r'^\s*((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>', re.MULTILINE)
WORD_RE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def rust_keywords(text: str) -> set[str]:
    """Every word mapped by keywords_lookup, ignoring the Identifier fallback."""
    body = text.split("pub fn keywords_lookup", 1)[1]
    body = body.split("pub fn is_element_keyword", 1)[0]
    words: set[str] = set()
    for arm in ARM_RE.finditer(body):
        words.update(re.findall(r'"([^"]+)"', arm.group(1)))
    return words


def grammar_words(pattern: str) -> set[str]:
    """Literal alternatives of a grammar regex, ignoring character classes."""
    words: set[str] = set()
    for group in re.findall(r"\(([^)]*)\)", pattern):
        words.update(word for word in group.split("|") if WORD_RE.fullmatch(word))
    if not words:
        plain = pattern.replace(r"\b", "")
        if WORD_RE.fullmatch(plain):
            words.add(plain)
    return words


def main() -> int:
    keywords = rust_keywords(KEYWORD_SOURCE.read_text(encoding="utf-8"))
    grammar = json.loads(GRAMMAR.read_text(encoding="utf-8"))
    repo = grammar["repository"]

    grammar_keywords: set[str] = set()
    for pattern in repo["keywords"]["patterns"]:
        grammar_keywords |= grammar_words(pattern["match"])
    grammar_elements = grammar_words(repo["elements"]["match"])
    grammar_attributes = grammar_words(repo["attributes"]["match"])
    highlighted = grammar_keywords | grammar_elements | grammar_attributes

    failures = []

    missing = sorted(keywords - highlighted)
    if missing:
        failures.append(
            "keyword_list.rs defines words the grammar does not highlight: "
            + ", ".join(missing)
        )

    stale = sorted((grammar_keywords | grammar_elements) - keywords)
    if stale:
        failures.append(
            "the grammar highlights words not defined in keyword_list.rs: "
            + ", ".join(stale)
        )

    if failures:
        print(f"{GRAMMAR.relative_to(ROOT)} is out of sync with {KEYWORD_SOURCE.relative_to(ROOT)}:")
        for failure in failures:
            print(f"  - {failure}")
        return 1

    print(
        f"Grammar matches keyword_list.rs "
        f"({len(keywords)} keywords, {len(grammar_elements)} elements)."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
