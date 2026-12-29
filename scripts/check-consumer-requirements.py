#!/usr/bin/env python3
"""0.67 follow-up, Unit 3: each `### REQ-` entry of the consumer-requirements register has one current status, and it comes first.

The register (`docs/src/contributing/consumer-requirements.md`) answers "is requirement N met, today?" for the applications that
adopt snora. Until 0.67 the answer was the *last* of a list of dated statuses, which a reader had to find; a status line added
at a release without the older ones kept below it left two answers on the page. The form (settled by the architect, `d09cc5b`):

  - the current status is a paragraph that begins `**Status at <version>: ` and it is the first status in the entry;
  - the earlier statuses follow a line `**Earlier statuses, newest first:**`, each a list item that begins
    `- **Status at <version>`, in descending version order.

This checks, for every entry (an entry runs from its `### REQ-` heading to the next `###` or `##` heading):

  1. exactly one current-status paragraph (a line that begins `**Status at `), and it comes before any earlier status;
  2. if there are earlier statuses, the line `**Earlier statuses, newest first:**` is there exactly once, after the current
     status and before them (and if the line is there, there is at least one);
  3. the earlier statuses' versions descend, strictly;
  4. the current status's version is newer than every earlier one.

The premise: at least 6 entries are found (the live ones; the Record holds them again), so a heading regex that finds none cannot pass.

Usage: python3 scripts/check-consumer-requirements.py      Exit: 0 the register has the form; 1 an entry does not.
"""

import re
import sys

PAGE = "docs/src/contributing/consumer-requirements.md"
LABEL = "**Earlier statuses, newest first:**"
CURRENT_RE = re.compile(r"^\*\*Status at (\d+\.\d+\.\d+)\b")
EARLIER_RE = re.compile(r"^- \*\*Status at (\d+\.\d+\.\d+)\b")
MIN_ENTRIES = 6


def ver(s):
    return tuple(int(x) for x in s.split("."))


def entries(lines):
    out, cur = [], None
    for i, line in enumerate(lines, 1):
        if line.startswith("### REQ-"):
            cur = (line.strip(), i, [])
            out.append(cur)
        elif line.startswith("## ") or (line.startswith("### ") and not line.startswith("### REQ-")):
            cur = None
        elif cur is not None:
            cur[2].append((i, line))
    return out


def check_entry(title, start, body):
    problems = []
    current = [(n, m.group(1)) for n, l in body if (m := CURRENT_RE.match(l))]
    earlier = [(n, m.group(1)) for n, l in body if (m := EARLIER_RE.match(l))]
    labels = [n for n, l in body if l.strip() == LABEL]
    if len(current) != 1:
        problems.append(f"{len(current)} current-status paragraphs ('**Status at <version>'), expected exactly 1: lines {[n for n, _ in current]}")
    if earlier and not labels:
        problems.append(f"earlier statuses at lines {[n for n, _ in earlier]} but no '{LABEL}' line")
    if len(labels) > 1:
        problems.append(f"the '{LABEL}' line appears {len(labels)} times")
    if labels and not earlier:
        problems.append(f"'{LABEL}' at line {labels[0]} is followed by no earlier status")
    if current and earlier and current[0][0] > min(n for n, _ in earlier):
        problems.append(f"the current status (line {current[0][0]}) comes after an earlier one (line {min(n for n, _ in earlier)}): it must be first")
    if current and labels and current[0][0] > labels[0]:
        problems.append(f"the current status (line {current[0][0]}) comes after the '{LABEL}' line (line {labels[0]})")
    if labels and earlier and min(n for n, _ in earlier) < labels[0]:
        problems.append("an earlier status comes before the label line")
    vs = [ver(v) for _, v in earlier]
    for (n1, v1), (n2, v2) in zip(earlier, earlier[1:]):
        if ver(v1) <= ver(v2):
            problems.append(f"earlier statuses do not descend: {v1} (line {n1}) is followed by {v2} (line {n2})")
    if current and earlier and ver(current[0][1]) <= max(vs):
        problems.append(f"the current status ({current[0][1]}) is not newer than the newest earlier one ({'.'.join(map(str, max(vs)))})")
    return problems


def main():
    with open(PAGE, encoding="utf-8") as f:
        lines = f.read().splitlines()
    ents = entries(lines)
    print(f"{PAGE}: {len(ents)} entries")
    bad = 0
    for title, start, body in ents:
        problems = check_entry(title, start, body)
        print(f"  {'FAIL' if problems else 'ok  '} {title} (line {start})")
        for p in problems:
            print(f"        {p}")
        bad += bool(problems)
    if len(ents) < MIN_ENTRIES:
        print(f"FAIL: found {len(ents)} entries; the premise is at least {MIN_ENTRIES}.", file=sys.stderr)
        return 1
    if bad:
        print(f"FAIL: {bad} entr{'y' if bad == 1 else 'ies'} without the one-current-status-first form.", file=sys.stderr)
        return 1
    print("OK: every entry has one current status, first, and descending earlier statuses.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
