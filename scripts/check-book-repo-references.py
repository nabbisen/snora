#!/usr/bin/env python3
"""The book's references to the repository exist (RFC-155 C2: A2-033, A2-053, A2-064, A2-072).

The book tells a reader to run a command or open a file in the repository:

    cargo run -p snora-example-workbench
    the starter example (`snora-example-starter`)
    `examples/starter`, `docs/src/guides/overlays.md`

Renaming a package or moving a file leaves those sentences pointing at nothing, and nothing failed
(`check-repo-links.py` reads Markdown links only; the book's `rust` snippets are held by
`check-book-snippets.py`). Two rules, over every `*.md` under `docs/src`:

1. **Package names.** Every `-p NAME` / `--package NAME` of a `cargo` command (but `cargo update`, whose `-p` names a
   dependency), and every backticked
   `snora-example-*` name, is a package of this workspace (`[workspace] members` of `Cargo.toml`, each
   member's `[package] name`; no `cargo` needed, so it is quick and offline).
2. **Paths.** Every backticked path that begins `examples/` or `docs/src/` exists, relative to the
   repository root (a `:LINE` suffix and a `#anchor` are dropped first; a trailing `/` is kept, so `x.md/` is not a file).

Not read, on purpose, each mechanical so that a reader can predict it:

- **Migration guides** (`docs/src/guides/migration-*.md`): they record the past, and a past guide
  names what has since been renamed or removed (`check-book-defaults.py` makes the same exception).
- **A path in another repository**, named in `OTHER_REPOSITORIES` with the page, the path and the reason (an entry that
  matches nothing fails).
- **A path with a placeholder**: one containing `*`, `<`, `>` or a version placeholder `X.Y`
  (`examples/*`, `examples/<n>/`, `migration-X.Y-to-X.Z.md`) names no one file.

What this does not hold: that a command *works* (the package builds, the example runs: CI builds
every member), that a path is the *right* file, or a path written without backticks or with another
root (`crates/...` is not read: the rule is the two roots the audit found).

Usage: python3 scripts/check-book-repo-references.py [repo-root]   (default: the repository root)
Exit: 0 every reference exists; 1 a reference does not (or the premise fails); 2 usage.
"""

import glob
import os
import re
import sys
import tomllib

if len(sys.argv) > 2:
    print(__doc__.split("Usage:")[1].split("\n")[0].strip(), file=sys.stderr)
    sys.exit(2)
ROOT = sys.argv[1] if len(sys.argv) == 2 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ROOT = os.path.normpath(ROOT)

# `cargo run -p X`, `cargo build --release -p X`, `cargo clean -p X -p Y`, `cargo test --package=X`: on one line, in a code span or
# block. Only `cargo update` is left out: its `-p` names a *dependency* (`cargo update -p tinyvec`), not a workspace package.
CARGO_COMMAND = re.compile(r"\bcargo\s+(?:\+\S+\s+)?(?!update\b)[a-z-]+\b([^`\n]*)")
PACKAGE_FLAG = re.compile(r"(?:^|\s)(?:-p|--package)[ =]([A-Za-z0-9_-]+)")
EXAMPLE_NAME = re.compile(r"`(snora-example-[A-Za-z0-9_-]+)`")
BACKTICKED_PATH = re.compile(r"`((?:examples|docs/src)/[^`\s]*)`")
PLACEHOLDER = re.compile(r"[*<>]|\bX\.Y\b")
SKIP_FILES = re.compile(r"(^|/)migration-[^/]*\.md$")

# A backticked path that begins `docs/src/` or `examples/` and is not this repository's: (the page, the path as written) -> why. An
# entry that matches nothing fails, so the list cannot outlive the sentence it excuses.
OTHER_REPOSITORIES = {
    ("docs/src/contributing/release-process.md", "docs/src/dev/workspace.md"): (
        "arama's own file: the row says where arama cites snora's AA contrast claim, in their repository"
    ),
}


def workspace_packages(root):
    with open(os.path.join(root, "Cargo.toml"), "rb") as fh:
        members = tomllib.load(fh)["workspace"]["members"]
    names = set()
    for pattern in members:
        for member in sorted(glob.glob(os.path.join(root, pattern))):
            manifest = os.path.join(member, "Cargo.toml")
            if os.path.isfile(manifest):
                with open(manifest, "rb") as fh:
                    names.add(tomllib.load(fh)["package"]["name"])
    return names


def book_pages(root):
    for base, _, files in os.walk(os.path.join(root, "docs/src")):
        for name in sorted(files):
            if name.endswith(".md"):
                path = os.path.join(base, name)
                rel = os.path.relpath(path, root)
                if not SKIP_FILES.search(rel):
                    yield rel, path


def main():
    packages = workspace_packages(ROOT)
    problems, pkg_refs, path_refs, pages = [], 0, 0, 0
    used = set()
    for rel, path in book_pages(ROOT):
        pages += 1
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
        for n, line in enumerate(lines, 1):
            names = [n for c in CARGO_COMMAND.finditer(line) for n in PACKAGE_FLAG.findall(c.group(1))]
            names += EXAMPLE_NAME.findall(line)
            for name in names:
                pkg_refs += 1
                if name not in packages:
                    problems.append(f"{rel}:{n}: `{name}` is not a package of this workspace")
            for m in BACKTICKED_PATH.finditer(line):
                target = m.group(1)
                if PLACEHOLDER.search(target):
                    continue
                target = re.sub(r"[:#].*$", "", target)
                if (rel, m.group(1)) in OTHER_REPOSITORIES:
                    used.add((rel, m.group(1)))
                    continue
                path_refs += 1
                if not os.path.exists(os.path.join(ROOT, target)):
                    problems.append(f"{rel}:{n}: `{m.group(1)}` does not exist (relative to the repository root)")
    for entry, why in OTHER_REPOSITORIES.items():
        if entry not in used:
            problems.append(f"the entry {entry} of OTHER_REPOSITORIES matches no reference ({why})")
    # The premise: something was read. A tree that parses to nothing checks nothing.
    if pages < 50 or len(packages) < 10 or pkg_refs < 10 or path_refs < 30:
        problems.append(
            f"premise: read {pages} page(s), {len(packages)} package(s), {pkg_refs} package reference(s) and "
            f"{path_refs} path(s); expected at least 50, 10, 10 and 30"
        )
    print(f"Pages read: {pages}; workspace packages: {len(packages)}; package references: {pkg_refs}; paths: {path_refs}")
    print(f"Problems: {len(problems)}")
    for p in problems:
        print(f"  {p}")
    return 1 if problems else 0


sys.exit(main())
