#!/usr/bin/env python3
"""Coverage tranche 4, P93 (A2-040, C1-I07): every feature combination `docs/src/guides/icons.md` offers is a row of CI's feature matrix.

The page's "Supported feature combinations" block lists five `snora = { .. }` lines and says "CI's feature matrix compiles each of
these combinations on every push". Before this check it did not (the fifth, both icon sources, had no row; the page's own
correction note says the same of an earlier claim), and nothing read the page against the matrix.

What it reads.
  - the `snora = ..` lines of the "## Supported feature combinations" section of `icons.md`, each turned into the **set of features it
    turns on**: `default-features = false` gives only what `features` lists, otherwise the manifest's `default` plus those; the page's
    own sentence says the engine-only build is compiled with `iced-default` on (an application's `iced` line supplies it), so
    `iced-default` is added to each set;
  - the rows of `ci.yaml`'s `feature-matrix` job that check the `snora` package (no `package:` key), each turned into the same kind of
    set from its `args` (`--no-default-features --features a,b` gives {a, b}; no flags gives `default`; `--all-features` is not a
    combination and is skipped).
The check: every set the page offers equals the set of some row. It does not read the other direction (a row the page does not offer
is allowed: the design rows, and the icons-without-widgets row, which the page does not recommend).

The premise: five combinations are read from the page and at least eight rows from the matrix, so a regex that reads nothing cannot pass.

Usage: python3 scripts/check-icon-matrix.py            Exit: 0 every combination has a row; 1 one has none (or the premise fails).
"""

import re
import sys

CARGO = "crates/snora/Cargo.toml"
PAGE = "docs/src/guides/icons.md"
CI = ".github/workflows/ci.yaml"


def default_features():
    text = open(CARGO, encoding="utf-8").read()
    m = re.search(r"^default\s*=\s*\[([^\]]*)\]", text, re.M)
    if not m:
        sys.exit(f"error: no `default = [..]` in {CARGO}")
    return set(re.findall(r'"([^"]+)"', m.group(1)))


def page_combinations(default):
    text = open(PAGE, encoding="utf-8").read()
    start = text.find("## Supported feature combinations")
    if start < 0:
        sys.exit(f"error: no \"Supported feature combinations\" section in {PAGE}")
    end = text.find("\n## ", start + 1)
    section = text[start : end if end > 0 else len(text)]
    out = []
    for line in section.splitlines():
        m = re.match(r"^snora\s*=\s*(\{.*\})\s*$", line)
        if not m:
            continue
        body = m.group(1)
        listed = set()
        fm = re.search(r"features\s*=\s*\[([^\]]*)\]", body)
        if fm:
            listed = set(re.findall(r'"([^"]+)"', fm.group(1)))
        off = re.search(r"default-features\s*=\s*false", body) is not None
        features = listed if off else default | listed
        out.append((line, features | {"iced-default"}))
    return out


def matrix_rows(default):
    text = open(CI, encoding="utf-8").read()
    start = text.index("  feature-matrix:")
    end = text.index("  design-isolation:")
    block = text[start:end]
    rows = []
    for m in re.finditer(r"- name: (\S+)\n((?:\s+(?:package|args):.*\n)+)", block):
        name, rest = m.group(1), m.group(2)
        if "package:" in rest:
            continue
        am = re.search(r'args:\s*"([^"]*)"', rest)
        args = am.group(1) if am else ""
        if "--all-features" in args:
            continue
        fm = re.search(r"--features\s+(\S+)", args)
        listed = set(fm.group(1).split(",")) if fm else set()
        features = listed if "--no-default-features" in args else default | listed
        rows.append((name, features))
    return rows


def main():
    default = default_features()
    combos = page_combinations(default)
    rows = matrix_rows(default)
    if len(combos) < 5 or len(rows) < 8:
        print(f"error: premise: read {len(combos)} combinations from {PAGE} and {len(rows)} rows from {CI}", file=sys.stderr)
        return 1
    bad = 0
    for line, features in combos:
        names = [n for n, f in rows if f == features]
        if names:
            print(f"ok: {line}  ->  matrix row {names[0]}")
        else:
            bad += 1
            print(f"error: {PAGE} offers `{line}` = {sorted(features)}, and no row of ci.yaml's feature-matrix checks that set", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
