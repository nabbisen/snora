#!/usr/bin/env python3
"""0.67 follow-up, Unit 3: the book states `snora`'s default features the way `crates/snora/Cargo.toml` has them.

The default feature set is the first thing an application reads about `snora` ("what do I get from a plain `cargo add`?"), and
it has changed (0.54 added `iced-default`, RFC-112). A page that still says `default = ["widgets"]` tells an adopter the engine
is lighter than it is.

What it reads. The `default = [...]` of `crates/snora/Cargo.toml`'s `[features]` table is the source. Every `.md` file under
`docs/src` and `README.md` at the root are scanned for two spellings of the claim:

  1. `default = [ ... ]`           (a TOML-looking line, in a comment or a block)
  2. `the default is `[ ... ]``    (prose that gives the list)

and each list found is compared with the Cargo.toml one **as a set** (order does not matter). The files are found by a walk of
`docs/src`, not from a list of pages here, so a page added tomorrow is read tomorrow.

What it does not read, on purpose.
  - **A migration guide** (`docs/src/guides/migration-*.md`). A guide records what the default was *at that release* ("the
    default feature set is unchanged: `default = ["widgets"]`", 0.19), and rewriting history would be the wrong repair.
  - A sentence that says what the default **was** ("was given as `[...]`"): spelling 2 needs "the default is", and the spelling
    1 only matches the `default =` form.
  - Another crate's `default`: only `crates/snora/Cargo.toml`, which is the one the book means.

The premise: the Cargo.toml list is found, and at least three claims are found in the book (three today), so a regex that reads
nothing cannot pass.

Usage: python3 scripts/check-book-defaults.py            Exit: 0 every claim matches; 1 one does not (or the premise fails).
"""

import glob
import os
import re
import sys

CARGO = "crates/snora/Cargo.toml"
# `default = ["a", "b"]`, the list possibly over several lines
TOML_DEFAULT_RE = re.compile(r'^default\s*=\s*\[([^\]]*)\]', re.M)
# prose / comment spellings in the book
BOOK_RES = [
    ("`default = [..]`", re.compile(r'\bdefault\s*=\s*\[([^\]]*)\]')),
    ("`the default is [..]`", re.compile(r'\bthe default is\s*`\[([^\]]*)\]`', re.I)),
]
MIN_CLAIMS = 3


def parse_list(text):
    return {x.strip().strip('"').strip("'") for x in text.replace("\n", " ").split(",") if x.strip()}


def cargo_default():
    with open(CARGO, encoding="utf-8") as f:
        text = f.read()
    m = TOML_DEFAULT_RE.search(text[text.index("[features]"):])
    if not m:
        raise SystemExit(f"error: no `default = [...]` in the [features] table of {CARGO}")
    return parse_list(m.group(1))


def book_files():
    files = ["README.md"] if os.path.isfile("README.md") else []
    for p in sorted(glob.glob("docs/src/**/*.md", recursive=True)):
        if os.path.basename(p).startswith("migration-"):
            continue  # a record of what the default was at that release
        files.append(p)
    return files


def main():
    if not os.path.isfile(CARGO):
        print(f"error: {CARGO} not found (run from the repository root)", file=sys.stderr)
        return 2
    truth = cargo_default()
    claims = []   # (file, line, spelling, set)
    for path in book_files():
        with open(path, encoding="utf-8") as f:
            text = f.read()
        for label, rx in BOOK_RES:
            for m in rx.finditer(text):
                line = text.count("\n", 0, m.start()) + 1
                claims.append((path, line, label, parse_list(m.group(1))))
    wrong = [c for c in claims if c[3] != truth]
    print(f"{CARGO} default = {sorted(truth)}")
    print(f"Claims found in the book: {len(claims)} (files scanned: {len(book_files())}); wrong: {len(wrong)}")
    for path, line, label, got in claims:
        print(f"  {'WRONG' if got != truth else 'ok   '} {path}:{line}  {label}  {sorted(got)}")
    if len(claims) < MIN_CLAIMS:
        print(f"FAIL: expected at least {MIN_CLAIMS} claims about the default; found {len(claims)}, so the scan is reading nothing it should.", file=sys.stderr)
        return 1
    if wrong:
        print(f"FAIL: {len(wrong)} claim(s) differ from {CARGO}.", file=sys.stderr)
        return 1
    print("OK: every claim about the default features matches Cargo.toml.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
