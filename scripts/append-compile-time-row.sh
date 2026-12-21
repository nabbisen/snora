#!/usr/bin/env bash
#
# append-compile-time-row.sh — append a measurement row to the
# compile-time budget CSV.  The build-cost workflow's tag-only step is
# the only writer of that file in normal operation.
#
# Usage:
#
#     scripts/append-compile-time-row.sh <csv-row>
#
# Where <csv-row> is exactly the line produced by
# scripts/measure-compile-time.sh, e.g.
#
#     0.73.0,156223,N/A,5181,182000,N/A,N/A,rustc_1.96.0_(...),ubuntu-latest,2026-06-10T12:41:24Z,N/A
#
# It is the sibling of scripts/append-binary-size-row.sh and refuses what
# that one refuses that applies here: a row of the wrong shape, and a
# version that already has a row ("one release, one row").  A refused
# row is no row, and release-process.md makes a missing row a release
# blocker: it is said at the tag, not found on a later push.  It does not
# sort, de-duplicate, or rewrite the file.

set -euo pipefail

ROW="${1:?missing CSV row argument}"

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)"
WORKSPACE_DIR="$(cd -- "$SCRIPT_DIR/.." &>/dev/null && pwd)"
CSV_PATH="$WORKSPACE_DIR/docs/src/reference/build-cost-budget/compile-time.csv"

if [[ ! -f "$CSV_PATH" ]]; then
    echo "missing CSV at $CSV_PATH — was the file removed?" >&2
    exit 1
fi

# The row must have as many comma-separated fields as the CSV's header.
header_fields=$(head -n 1 "$CSV_PATH" | awk -F, '{print NF}')
field_count=$(awk -F, '{print NF}' <<<"$ROW")
if [[ "$field_count" -ne "$header_fields" ]]; then
    echo "row has $field_count fields, expected $header_fields: '$ROW'" >&2
    exit 1
fi

VERSION="${ROW%%,*}"
if [[ -z "$VERSION" ]]; then
    echo "row has no version: '$ROW'" >&2
    exit 1
fi
if awk -F, -v v="$VERSION" '$1 == v { found = 1 } END { exit !found }' "$CSV_PATH"; then
    echo "$CSV_PATH already has a row for version $VERSION: one release, one row. Row refused: '$ROW'" >&2
    exit 1
fi

echo "$ROW" >> "$CSV_PATH"
echo "appended to $CSV_PATH:" >&2
echo "  $ROW" >&2
