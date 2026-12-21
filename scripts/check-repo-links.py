#!/usr/bin/env python3
"""Repo-wide relative Markdown link check (RFC-084 follow-up, 2026-09-01).

Complements `check-built-links.py`, which reads the *built book* under
`docs/book/` and therefore cannot see `rfcs/` at all — where fourteen
handoff back-links had gone stale unnoticed because every RFC moves
between `accepted/`, `done/` and `archive/` as it ships.

Checks every relative `.md` link in every tracked Markdown file outside
`target/`, `.git/`, `docs/book/` and `.git-exclude/`.

Manual from RFC-064 on, per its precedent: the count was zero and should be
stable for a release before a gate is pointed at it. Wired into CI's `docs`
job (RFC-155 C3), when it had been zero for the releases since: a move of an
RFC between `accepted/`, `done/` and `archive/` that leaves a link behind now
fails the push that moves it, not the next time someone runs this by hand.
"""

import os
import re
import sys

SKIP = ("/target", "/.git", "/docs/book", ".git-exclude")

# The RFC lifecycle policy is the owner's shared text, kept byte-identical to
# the owner's own copy (owner, 2026-12-16). Its examples link to RFCs that
# exist only in the example. Each is listed by file and target, so that any
# other link in the file is still checked.
EXAMPLE_LINKS = {
    ("./rfcs/done/000-rfc-lifecycle-policy.md", target)
    for target in (
        "../done/010-revoke-tokens.md",
        "./proposed/042-feature-flags.md",
        "./proposed/047-caching.md",
        "./done/010-revoke-tokens.md",
        "./done/015-deprecate-old-api.md",
        "./archive/023-multi-region.md",
        "./archive/035-old-caching.md",
    )
}
LINK = re.compile(r"\]\((\.[^)#:]+\.md)\)")

broken, checked = [], 0
for root, _, files in os.walk("."):
    if any(s in root for s in SKIP):
        continue
    for name in files:
        if not name.endswith(".md"):
            continue
        path = os.path.join(root, name)
        with open(path, encoding="utf-8", errors="replace") as fh:
            for target in LINK.findall(fh.read()):
                checked += 1
                if (path, target) in EXAMPLE_LINKS:
                    continue
                if not os.path.exists(os.path.normpath(os.path.join(root, target))):
                    broken.append((path, target))

print(f"Relative .md links checked: {checked}")
print(f"Broken: {len(broken)}")
for path, target in broken:
    print(f"  {path} -> {target}")
sys.exit(1 if broken else 0)
