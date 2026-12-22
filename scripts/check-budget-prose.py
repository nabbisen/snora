#!/usr/bin/env python3
"""0.67 follow-up, Unit 3: the numbers the budget pages state in prose match the CSV rows they cite.

The budget CSVs are appended to by the release bot, one row per tag, and never edited by hand. The pages that read them are
written by hand. A page that says `widgets_diff_bytes` is 107,392 B when the last row says 108,544 is a stale record that no
test notices. This reads the numbers and compares them. **It checks these numbers, and only these** (not every number on the
pages is a CSV number: the pages are full of thresholds, dates, run counts and history):

  A. `docs/src/contributing/feature-gating-criteria.md`, the **"2. Binary size" row's Current cell**
     (against `docs/src/reference/binary-size-budget/binary-size.csv`):
       - the release it names ("from `binary-size.csv`'s 0.66.0 row") is the **last row's** version;
       - its `widgets_diff_bytes` (the bold "107,392 B") equals the last row's, and "(~105 KiB)" is that over 1024, rounded;
       - "69.9% of the 153,600 B bar" is that over 153,600, to one decimal;
       - "moved +1,280 B from 0.65.0's 106,112": the earlier release is the **previous row's**, 106,112 is its
         `widgets_diff_bytes`, and the move is the difference;
       - "`engine_bytes` rose 384 and `widgets_bytes` 1,664", "`design_bytes` fell 39,680", "`design_diff_bytes` is −31,616":
         each against the two rows (direction word included; `widgets_bytes` takes `engine_bytes`'s word unless it has its
         own, as in "`engine_bytes` fell 1,408 and `widgets_bytes` rose 7,424");
       - "(rustc 1.100.0, `ubuntu-latest` in both rows)": both rows carry that compiler and runner; or, when the
         compiler changed between the rows, "not a clean comparison (rustc A → B, `ubuntu-latest` in both rows)", with A
         the previous row's compiler and B the last row's.
  B. `docs/src/reference/build-cost-budget.md`, the paragraph that begins "**The next row," and gives
     "`X.Y.Z: ratio, ±pct%`" for the releases since the last explained crossing (against `compile-time.csv`):
       - each ratio equals that release's `design_overhead_ratio`; each percent is the change from the previous row, to one
         decimal; and the **last one named is the last row of the CSV**.
  C. `docs/src/reference/binary-size-budget.md` states **no last-row number** (it points at the CSV for the latest values). What
     it does state are historical tables whose columns are releases (0.39.1, 0.39.2, 0.39.3): every cell of such a table whose
     row names a CSV column is compared with that release's row.

  D. the same page's **"Current status" table, its `Met?` column** (RFC-155 C3, D2-46): indicator 2's cell is `**No**` exactly when the
     last row's `widgets_diff_bytes` is at or under 153,600, and the two sentences under the table hold only while the cells let them:
     "No indicator is met" while every cell is `**No**`, "The trigger needs two or more; it has none" while fewer than two are not.
     (A page that says an indicator is met while its figure is under the bar, or says none is while one is, was the "Within
     budget" beside a 3.2x-over figure that RFC-062 found; part A reads the cell's numbers, not its verdict.)

What it does not check: any number not listed above, the prose's reading of a number ("not attributed", "a clean comparison"),
and thresholds other than indicator 2's 153,600 (indicators 1, 3, 4 and 5 are measured by other means, or not at all). What it requires of a **new release**: the bot appends the row; this goes red until the page is updated to the
new last row, which is the point (a record that says the previous release's numbers are the latest).

The premise: each part finds what it reads (A: every field above; B: at least 3 pairs; C: at least 12 cells; D: five indicator rows,
each with a verdict), so a regex that reads nothing cannot pass.

Usage: python3 scripts/check-budget-prose.py      Exit: 0 every number matches; 1 one does not (or a premise fails).
"""

import csv
import re
import sys

GATING = "docs/src/contributing/feature-gating-criteria.md"
BIN_CSV = "docs/src/reference/binary-size-budget/binary-size.csv"
BIN_PAGE = "docs/src/reference/binary-size-budget.md"
BUILD_PAGE = "docs/src/reference/build-cost-budget.md"
BUILD_CSV = "docs/src/reference/build-cost-budget/compile-time.csv"
BAR = 153600

problems = []


def bad(msg):
    problems.append(msg)
    print("  FAIL", msg)


def ok(msg):
    print("  ok  ", msg)


def read_csv(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def num(s):
    """'107,392', '−31,616', '**+1,280**' -> int"""
    s = s.replace("−", "-").replace(",", "").replace("*", "").replace("B", "").strip()
    return int(s)


def text(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


# ---- A: the indicator 2 cell ------------------------------------------------------------------------------------------
def check_a():
    print(f"A. {GATING}, the '2. Binary size' row, against {BIN_CSV}")
    rows = [r for r in read_csv(BIN_CSV) if r["widgets_diff_bytes"] not in ("N/A", "")]
    last, prev = rows[-1], rows[-2]
    line = next((l for l in text(GATING).splitlines() if l.startswith("| 2. Binary size")), None)
    if line is None:
        return bad("A: no '| 2. Binary size' row")
    cell = line.replace("−", "-")

    def find(rx, what):
        m = re.search(rx, cell)
        if not m:
            bad(f"A: cannot find {what} in the cell (the premise: the sentence is the one this reads)")
        return m

    m = find(r"from `binary-size\.csv`'s (\d+\.\d+\.\d+) row", "the release the cell names")
    if m:
        (ok if m.group(1) == last["version"] else bad)(f"A: the cell names the {m.group(1)} row; the CSV's last row is {last['version']}")
    m = find(r"\*\*([\d,]+) B \(~(\d+) KiB\)\*\*", "'**N B (~K KiB)**'")
    last_v = int(last["widgets_diff_bytes"])
    if m:
        n, k = num(m.group(1)), int(m.group(2))
        (ok if n == last_v else bad)(f"A: widgets_diff_bytes is {n} in the cell, {last_v} in the last row")
        (ok if k == round(last_v / 1024) else bad)(f"A: '~{k} KiB' should be {round(last_v / 1024)} ({last_v}/1024)")
    m = find(r"\*\*([\d.]+)% of the 153,600 B bar\*\*", "'N% of the 153,600 B bar'")
    if m:
        want = round(last_v / BAR * 100, 1)
        (ok if abs(float(m.group(1)) - want) < 1e-9 else bad)(f"A: '{m.group(1)}% of the bar' should be {want}")
    m = find(r"moved \*\*([+-][\d,]+) B\*\* from (\d+\.\d+\.\d+)'s ([\d,]+)", "'moved +N B from V's M'")
    if m:
        d, v0, pv = num(m.group(1)), m.group(2), num(m.group(3))
        (ok if v0 == prev["version"] else bad)(f"A: the earlier release is {v0} in the cell, {prev['version']} (the previous row) in the CSV")
        (ok if pv == int(prev["widgets_diff_bytes"]) else bad)(f"A: {v0}'s widgets_diff_bytes is {pv} in the cell, {prev['widgets_diff_bytes']} in the CSV")
        (ok if d == last_v - int(prev["widgets_diff_bytes"]) else bad)(f"A: the move is {d:+d} in the cell, {last_v - int(prev['widgets_diff_bytes']):+d} by the CSV")
    m = find(r"`engine_bytes` (rose|fell) ([\d,]+) and `widgets_bytes` (?:(rose|fell) )?([\d,]+)",
             "'engine_bytes rose N and widgets_bytes [rose|fell] M'")
    if m:
        for col, word, amount in (("engine_bytes", m.group(1), num(m.group(2))), ("widgets_bytes", m.group(3) or m.group(1), num(m.group(4)))):
            diff = int(last[col]) - int(prev[col])
            want = amount if word == "rose" else -amount
            (ok if diff == want else bad)(f"A: {col} {word} {amount} in the cell; the CSV's change is {diff:+d}")
    m = find(r"`design_bytes` (rose|fell) ([\d,]+)", "'design_bytes fell N'")
    if m:
        diff = int(last["design_bytes"]) - int(prev["design_bytes"])
        want = num(m.group(2)) if m.group(1) == "rose" else -num(m.group(2))
        (ok if diff == want else bad)(f"A: design_bytes {m.group(1)} {num(m.group(2))} in the cell; the CSV's change is {diff:+d}")
    m = find(r"`design_diff_bytes` is (-?[\d,]+)", "'design_diff_bytes is N'")
    if m:
        (ok if num(m.group(1)) == int(last["design_diff_bytes"]) else bad)(
            f"A: design_diff_bytes is {m.group(1)} in the cell, {last['design_diff_bytes']} in the CSV")
    # The comparison is clean when both rows share a compiler, "(rustc X, `runner` in both rows)"; when the compiler
    # changed between them, the cell must say so, "not a clean comparison (rustc A → B, `runner` in both rows)", and A must
    # be the previous row's compiler and B the last row's (added at the 0.67.0 cut, the first release whose two rows
    # differed in compiler since this check existed: it accepted only the clean form, so an honest cell could not pass).
    clean = re.search(r"\(rustc ([\d.]+), `([\w-]+)` in both rows\)", cell)
    across = re.search(r"not a clean comparison \(rustc ([\d.]+) → ([\d.]+), `([\w-]+)` in both rows\)", cell)
    if clean:
        for r in (prev, last):
            has = clean.group(1) in r["rustc"] and r["runner_os"] == clean.group(2)
            (ok if has else bad)(f"A: {r['version']} row has rustc {r['rustc']} on {r['runner_os']}; the cell says {clean.group(1)} on {clean.group(2)}")
    elif across:
        for r, ver in ((prev, across.group(1)), (last, across.group(2))):
            has = ver in r["rustc"] and r["runner_os"] == across.group(3)
            (ok if has else bad)(f"A: {r['version']} row has rustc {r['rustc']} on {r['runner_os']}; the cell says {ver} on {across.group(3)}")
        (ok if across.group(1) != across.group(2) else bad)(f"A: the cell says the compiler changed, but names {across.group(1)} twice")
    else:
        bad("A: cannot find '(rustc X, `runner` in both rows)' or 'not a clean comparison (rustc A → B, `runner` in both rows)' in the cell")


# ---- B: the build-cost page's ratios ------------------------------------------------------------------------------------
def check_b():
    print(f"B. {BUILD_PAGE}, the paragraph '**The next row,', against {BUILD_CSV}")
    rows = [r for r in read_csv(BUILD_CSV) if r.get("design_overhead_ratio") not in (None, "", "N/A")]
    by_version = {r["version"]: i for i, r in enumerate(rows)}
    paras = [p for p in text(BUILD_PAGE).replace("−", "-").split("\n\n") if p.startswith("**The next row,")]
    para = paras[-1] if paras else None  # the last one: the series up to the latest row
    if para is None:
        return bad("B: no paragraph that begins '**The next row,'")
    pairs = re.findall(r"(\d+\.\d+\.\d+): (0\.\d{4,6}), ([+-][\d.]+)%", para)
    if len(pairs) < 3:
        return bad(f"B: found {len(pairs)} 'X.Y.Z: ratio, pct%' pair(s); the premise is at least 3")
    for v, ratio, pct in pairs:
        i = by_version.get(v)
        if i is None or i == 0:
            bad(f"B: {v} has no row (or no previous row) in {BUILD_CSV}")
            continue
        r, p = rows[i], rows[i - 1]
        digits = len(ratio) - 2
        same = round(float(r["design_overhead_ratio"]), digits) == float(ratio)
        (ok if same else bad)(f"B: {v} ratio is {ratio} on the page, {r['design_overhead_ratio']} in the CSV")
        want = round((float(r["design_overhead_ratio"]) / float(p["design_overhead_ratio"]) - 1) * 100, 1)
        (ok if abs(float(pct) - want) < 1e-9 else bad)(f"B: {v} change is {pct}% on the page, {want:+.1f}% by the CSV ({p['version']} -> {v})")
    last_named = pairs[-1][0]
    (ok if last_named == rows[-1]["version"] else bad)(f"B: the last release the paragraph names is {last_named}; the CSV's last row is {rows[-1]['version']}")


# ---- C: the binary-size page's version-labelled tables ---------------------------------------------------------------------
def check_c():
    print(f"C. {BIN_PAGE}, tables whose columns are releases, against {BIN_CSV}")
    rows = {r["version"]: r for r in read_csv(BIN_CSV)}
    checked = 0
    header = None
    for line in text(BIN_PAGE).replace("−", "-").splitlines():
        if not line.startswith("|"):
            header = None
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        vers = [re.match(r"(\d+\.\d+\.\d+)", c) for c in cells[1:]]
        if header is None and any(vers):
            header = [m.group(1) if m else None for m in vers]
            continue
        if header is None or set(cells[0]) <= set("-: "):
            continue
        col = cells[0].strip("*` ")
        if col not in next(iter(rows.values())):
            continue
        for v, cell in zip(header, cells[1:]):
            if v is None or v not in rows:
                continue
            cell_clean = cell.strip("*` ")
            want = rows[v][col]
            if col == "rustc":
                same = re.sub(r"[_ ]+", " ", re.sub(r"^rustc_", "", want)).strip() == re.sub(r"[_ ]+", " ", cell_clean).strip()
            else:
                try:
                    same = num(cell_clean) == int(want)
                except ValueError:
                    continue
            checked += 1
            (ok if same else bad)(f"C: {col} at {v} is '{cell_clean}' on the page, '{want}' in the CSV")
    if checked < 12:
        bad(f"C: compared {checked} cell(s); the premise is at least 12")


# ---- D: the indicator table's verdicts -------------------------------------------------------------------------------------
def check_d():
    print(f"D. {GATING}, the 'Met?' column, against the bar and the sentences under the table")
    page = text(GATING)
    start = page.find("## Current status")
    if start < 0:
        return bad("D: no '## Current status' heading (the premise: the table is under it)")
    section = page[start:]
    end = section.find("\n## ", 1)
    section = section if end < 0 else section[:end]
    verdicts = {}
    for line in section.splitlines():
        m = re.match(r"\|\s*([1-5])\.\s", line)
        if m:
            # The last cell: the text after the final `|` once the row's closing `|` is dropped. A cell above it may hold a `|`.
            verdicts[int(m.group(1))] = line.rstrip().rstrip("|").rsplit("|", 1)[1].strip()
    if sorted(verdicts) != [1, 2, 3, 4, 5] or not all(verdicts.values()):
        return bad(f"D: read verdicts for indicators {sorted(verdicts)}; the premise is five rows, 1 to 5, each with a verdict")
    last = [r for r in read_csv(BIN_CSV) if r["widgets_diff_bytes"] not in ("N/A", "")][-1]
    size = int(last["widgets_diff_bytes"])
    says_no = verdicts[2] == "**No**"
    (ok if says_no == (size <= BAR) else bad)(
        f"D: indicator 2's Met? cell is {verdicts[2]}; the last row ({last['version']}) has widgets_diff_bytes {size}, "
        f"{'at or under' if size <= BAR else 'over'} the bar of {BAR}")
    met = sorted(i for i, v in verdicts.items() if v != "**No**")
    flat = " ".join(section.split())
    if "No indicator is met" in flat:
        (ok if not met else bad)(f"D: 'No indicator is met' is on the page; {len(met)} Met? cell(s) are not **No**: {met}")
    else:
        ok("D: the page does not say 'No indicator is met'")
    if "The trigger needs two or more; it has none" in flat:
        (ok if len(met) < 2 else bad)(f"D: 'The trigger needs two or more; it has none' is on the page; {len(met)} Met? cell(s) are not **No**: {met}")
    else:
        ok("D: the page does not say 'The trigger needs two or more; it has none'")


def main():
    check_a()
    check_b()
    check_c()
    check_d()
    print()
    if problems:
        print(f"FAIL: {len(problems)} number(s) on the budget pages do not match their CSV.", file=sys.stderr)
        return 1
    print("OK: every number this checks matches the CSV.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
