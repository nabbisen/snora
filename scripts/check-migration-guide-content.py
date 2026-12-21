#!/usr/bin/env python3
"""What a migration guide is, beyond that it exists (RFC-155 C3: D1-002, D1-003, D1-006).

`check-migration-guides.sh` holds that a guide *file* exists for every minor from 0.39 and that the index names every gap. The book
also says what a guide is: "Every minor release ships a migration guide. No condition ... including a release that only adds API,
where the guide says plainly that nothing is required" (`versioning-policy.md`), and the template opens a guide with a heading
naming its two versions and a one-sentence summary of the most important change (`migration-template.md`). Nothing read a guide's
content, so an empty file with the right name satisfied "ships a migration guide". Three rules, over every
`docs/src/guides/migration-X.Y-to-X.Z.md` from the adoption minor (the constant in `check-migration-guides.sh`, read from it):

  1. **It is a guide.** Its first line is `# Migration X.Y → X.Z` with the two versions its file name has, and an opening blockquote
     follows (the summary), at least 40 characters, which is not the template's placeholder.
  2. **A release that only adds says so.** If the CHANGELOG entry for X.Z.0 has no `### Changed`, `### Removed` or `### Fixed`
     section (its sections are only Added, Deprecated, Security), the guide's opening blockquote says plainly that nothing is
     required: "nothing breaks", "not breaking", "additions only", "nothing in your application needs to change", "nothing is
     required", "no code change", "none required" or "no API change".
  3. **And only such a release says "Additions only".** An opening that says "Additions only" belongs to an entry that has no
     `### Changed`, `### Removed` or `### Fixed` section.

What this does not hold: that the guide's *content* is right (the mechanical steps, the table of who is affected), which
releases break at compile time (the index's table names them, by hand), a release with no CHANGELOG entry (not classified, and
said so: `check-changelog.sh` refuses a tag without one), and anything about a guide before the adoption minor.

The premise: it read guides, and a CHANGELOG entry for most of them; a regex that read nothing cannot pass.

Usage: python3 scripts/check-migration-guide-content.py [repo-root]   (default: the repository root)
Exit: 0 every guide is one; 1 a guide is not (or the premise fails); 2 usage.
"""

import glob
import os
import re
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PLAIN = re.compile(
    r"nothing breaks|not breaking|additions only|nothing in your application needs to change|nothing is required|no code change|none required|no api change",
    re.I,
)
BREAKING_SECTIONS = {"Changed", "Removed", "Fixed"}


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def adoption_minor():
    m = re.search(r"^ADOPTION_MINOR=(\d+)", read("scripts/check-migration-guides.sh"), re.M)
    if not m:
        sys.exit("cannot read ADOPTION_MINOR from scripts/check-migration-guides.sh")
    return int(m.group(1))


def changelog_entries():
    """{ 'X.Y': set of its ### section names } for every `## [X.Y.0]` entry in CHANGELOG.md and changelog/*.md."""
    files = [os.path.join(ROOT, "CHANGELOG.md")] + sorted(glob.glob(os.path.join(ROOT, "changelog", "*.md")))
    entries = {}
    for path in files:
        if not os.path.isfile(path):
            continue
        current = None
        with open(path, encoding="utf-8") as f:
            for line in f:
                m = re.match(r"^## \[(\d+\.\d+)\.0\]", line)
                if m:
                    current = m.group(1)
                    entries.setdefault(current, set())
                elif line.startswith("## "):
                    current = None
                elif current:
                    s = re.match(r"^### (\w+)", line)
                    if s:
                        entries[current].add(s.group(1))
    return entries


def opening(lines):
    """(heading, blockquote text) of a guide: the first line and the `>` lines that follow it after blank lines."""
    heading = lines[0] if lines else ""
    i = 1
    while i < len(lines) and not lines[i].strip():
        i += 1
    quote = []
    while i < len(lines) and lines[i].startswith(">"):
        quote.append(lines[i][1:].strip())
        i += 1
    return heading, " ".join(quote)


def main():
    first = adoption_minor()
    entries = changelog_entries()
    problems = []
    guides = unclassified = additive = 0
    for path in sorted(glob.glob(os.path.join(ROOT, "docs/src/guides/migration-*-to-*.md"))):
        m = re.match(r"migration-(\d+)\.(\d+)-to-(\d+)\.(\d+)\.md$", os.path.basename(path))
        if not m or int(m.group(4)) < first:
            continue
        a, b = f"{m.group(1)}.{m.group(2)}", f"{m.group(3)}.{m.group(4)}"
        rel = os.path.relpath(path, ROOT)
        guides += 1
        heading, quote = opening(read(rel).split("\n"))
        if heading != f"# Migration {a} → {b}":
            problems.append(f"{rel}: first line is '{heading}', expected '# Migration {a} → {b}' (the two versions of its file name)")
        if len(quote) < 40 or "Replace this line" in quote:
            problems.append(f"{rel}: no opening blockquote of a summary (at least 40 characters, not the template's placeholder) after the heading")
        sections = entries.get(b)
        if sections is None:
            unclassified += 1
            print(f"  note: no CHANGELOG entry for {b}.0, so {rel} is not classified (check-changelog.sh refuses a tag without one)")
            continue
        only_adds = not (sections & BREAKING_SECTIONS) and bool(sections)
        additive += only_adds
        if only_adds and not PLAIN.search(quote):
            problems.append(f"{rel}: the {b}.0 entry only adds (sections: {', '.join(sorted(sections))}), so the guide must say plainly that nothing is required; its opening says: '{quote[:120]}'")
        if re.search(r"additions only", quote, re.I) and not only_adds:
            problems.append(f"{rel}: opens 'Additions only', but the {b}.0 entry has {', '.join(sorted(sections & BREAKING_SECTIONS)) or 'no sections'}")
    print(f"Guides read: {guides} (from 0.{first}); CHANGELOG entries: {len(entries)}; guides without an entry: {unclassified}; releases that only add: {additive}")
    if guides < 20 or len(entries) < 20 or unclassified > guides // 2:
        problems.append(f"premise: read {guides} guide(s), {len(entries)} entr(ies), {unclassified} unclassified; expected at least 20 of each and most classified")
    for p in problems:
        print("  FAIL", p)
    print(f"{'FAIL' if problems else 'OK'}: {len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
