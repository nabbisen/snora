#!/usr/bin/env bash
#
# append-binary-size-row.sh — append a measurement row to the
# binary-size budget CSV.  This is the only writer of that file
# in normal operation.
#
# Usage:
#
#     scripts/append-binary-size-row.sh <csv-row>
#
# Where <csv-row> is exactly the line produced by
# scripts/measure-binary-size.sh, e.g.
#
#     0.25.0,14000000,15800000,1800000,15900000,100000,rustc_1.96.0_(...),ubuntu-latest,2026-06-20
#
# This script is intentionally minimal: it does not sort or rewrite
# the file.  Append-only is the entire behaviour.  Visualization, drift
# detection, and history pruning are the consumer's concern, not the
# CSV's.  It refuses three things before it writes: a row of the wrong
# shape, a version that already has a row ("one release, one row"), and
# a row whose engine-only build is not below the one with the widgets (a
# probe that never calls the widget layer measures a widgets_diff_bytes
# of 0; RFC-041/043).
# A refused row is no row, and release-process.md makes a missing row a
# release blocker: fix the probe and run the workflow again.

set -euo pipefail

ROW="${1:?missing CSV row argument}"

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)"
WORKSPACE_DIR="$(cd -- "$SCRIPT_DIR/.." &>/dev/null && pwd)"
CSV_PATH="$WORKSPACE_DIR/docs/src/reference/binary-size-budget/binary-size.csv"

if [[ ! -f "$CSV_PATH" ]]; then
    echo "missing CSV at $CSV_PATH — was the file removed?" >&2
    exit 1
fi

# Sanity-check: the row must have exactly nine comma-separated fields,
# matching the CSV header:
#   version,engine_bytes,widgets_bytes,widgets_diff_bytes,design_bytes,design_diff_bytes,rustc,runner_os,date
# Reject obvious mistakes (empty input, wrong column count) before they pollute the file.
field_count=$(awk -F, '{print NF}' <<<"$ROW")
if [[ "$field_count" -ne 9 ]]; then
    echo "row has $field_count fields, expected 9: '$ROW'" >&2
    exit 1
fi

# The rule of binary-size.csv's own test (crates/snora/tests/project_checks.rs (module budget_pipeline), A2-101): engine_bytes is below widgets_bytes, so
# widgets_diff_bytes (their difference) is above 0.  The same comparison, in the one place a row is made.
engine=$(awk -F, '{print $2}' <<<"$ROW")
widgets=$(awk -F, '{print $3}' <<<"$ROW")
if ! [[ "$engine" =~ ^[0-9]+$ && "$widgets" =~ ^[0-9]+$ ]]; then
    echo "engine_bytes '$engine' and widgets_bytes '$widgets' must be whole numbers: '$ROW'" >&2
    exit 1
fi
if (( 10#$engine >= 10#$widgets )); then
    echo "engine_bytes $engine is not below widgets_bytes $widgets (widgets_diff_bytes would be 0 or less): the probe did not measure the widget layer. Row refused: '$ROW'" >&2
    exit 1
fi

# One release, one row: a version that already has a row is refused, at the tag, naming the version.
VERSION="${ROW%%,*}"
if awk -F, -v v="$VERSION" '$1 == v { found = 1 } END { exit !found }' "$CSV_PATH"; then
    echo "$CSV_PATH already has a row for version $VERSION: one release, one row. Row refused: '$ROW'" >&2
    exit 1
fi

echo "$ROW" >> "$CSV_PATH"
echo "appended to $CSV_PATH:" >&2
echo "  $ROW" >&2
