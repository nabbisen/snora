#!/usr/bin/env python3
"""Built-output link check for the mdBook site (RFC-073).

Parses every `<a href="...">` under `docs/book/` (mdBook's built HTML,
not the `.md` source) and confirms each internal link resolves to a
file that actually exists in the built output.

Why built-output, not source-level: a source-level check confirms every
relative `.md` link in `docs/src` resolves to another `.md` file on
disk. That misses a page that exists on disk but was never wired into
`SUMMARY.md` — mdBook silently never builds it, so a reader gets a 404
on the published site while every source-level check stays green. This
is the check that caught RFC-073's Unit 1 (three migration guides
linked from `guides/migrations.md` but absent from `SUMMARY.md`) and a
second, independent instance in `contributing/recipes.md` (an
`mdBook`-rewrite asymmetry: `README.md` -> `index.html` happens for
`SUMMARY.md`'s own nav entries but not for an ordinary prose link).

Usage:
    mdbook build docs
    python3 scripts/check-built-links.py

Fragments (0.67 follow-up, Unit 3). A link to `page.html#anchor` (or to `#anchor` on its own page) fails if the built target has no
element with that `id` (or an `<a name>`): a renamed heading breaks every link to it, the page still loads, and the reader lands at
the top of a long page. mdBook derives a heading's id from its text, so a heading reworded for another reason is the usual cause.
The targets' ids are read from the built HTML, not guessed from the source.

Known limits:
- Site-root-absolute links (leading `/`, e.g. `book.toml`'s `site-url` prefix as seen in `404.html`) are skipped — they
  resolve against the deployed site root, not the local `docs/book/` tree.
- A fragment on a link to a non-HTML file is not checked.
- An empty fragment (`href="#"`) is not a link to anything.
"""

import os
import re
import sys
from urllib.parse import unquote, urlparse

BOOK_DIR = "docs/book"
HREF_RE = re.compile(r'href="([^"]+)"')
ID_RE = re.compile(r'\b(?:id|name)="([^"]+)"')

_ids_cache = {}


def ids_of(path):
    """Every `id` and `name` attribute value of a built page (cached)."""
    if path not in _ids_cache:
        with open(path, encoding="utf-8", errors="replace") as f:
            _ids_cache[path] = set(ID_RE.findall(f.read()))
    return _ids_cache[path]


def main() -> int:
    if not os.path.isdir(BOOK_DIR):
        print(f"error: {BOOK_DIR} not found — run `mdbook build docs` first", file=sys.stderr)
        return 2

    total_links = 0
    internal_links = 0
    fragment_links = 0
    broken = []
    broken_fragments = []

    for root, _dirs, files in os.walk(BOOK_DIR):
        for fname in files:
            if not fname.endswith(".html"):
                continue
            page_path = os.path.join(root, fname)
            with open(page_path, encoding="utf-8", errors="replace") as f:
                content = f.read()
            for href in HREF_RE.findall(content):
                total_links += 1
                if href.startswith("/"):
                    continue  # site-root-absolute; see module docstring
                parsed = urlparse(href)
                if parsed.scheme in ("http", "https", "mailto", "javascript"):
                    continue
                if not parsed.path and not parsed.fragment:
                    continue
                if parsed.path:
                    internal_links += 1
                    target = unquote(parsed.path)
                    resolved = os.path.normpath(os.path.join(root, target))
                    if not os.path.isfile(resolved):
                        broken.append((page_path, href, resolved))
                        continue
                else:
                    resolved = page_path  # `#anchor` on its own page
                if parsed.fragment and resolved.endswith(".html"):
                    fragment_links += 1
                    if unquote(parsed.fragment) not in ids_of(resolved):
                        broken_fragments.append((page_path, href, resolved))

    print(f"Total <a href> occurrences scanned: {total_links}")
    print(f"Internal (local-file) links checked: {internal_links}")
    print(f"Links with a fragment checked against the target's ids: {fragment_links}")
    print(f"Broken: {len(broken)}")
    print(f"Broken fragments: {len(broken_fragments)}")
    if broken:
        print()
        for page, href, resolved in broken:
            print(f"  {page} -> {href!r} (resolved: {resolved})")
    if broken_fragments:
        print()
        for page, href, resolved in broken_fragments:
            print(f"  {page} -> {href!r}: no element with that id in {resolved}")
    if broken or broken_fragments:
        return 1
    print("No broken internal links found.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
