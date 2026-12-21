#!/usr/bin/env bash
#
# check-budget-rows.sh -- RFC-155 C2 (D2-19; C2-B01, C2-B02, C2-B14): "One release, one row."
#
# `docs/src/reference/binary-size-budget.md` ("CI appends one row on every release tag ... One release, one row") and
# `build-cost-budget.md` say each release tag gets exactly one row in each of the two budget CSVs, written by the release bot after
# the tag is pushed. A workflow that does not fire reports nothing (the pages say so); a tag with no row is how that shows.
#
# One rule, two callers:
#
#   scripts/check-budget-rows.sh <tag> [repo-root]
#       Both CSVs have exactly one row for <tag>. The release checklist runs this after the two workflows have finished
#       (docs/src/contributing/release-process.md names the step).
#
#   scripts/check-budget-rows.sh --all-but-newest [repo-root]
#       Every release tag from FIRST_TAG on, except the newest, has exactly one row in both CSVs. The newest is exempt because the
#       bot's commit comes minutes after the tag, so the `docs` job cannot be red in that gap; a missing row is caught by the next
#       release at the latest. Run by the `docs` job (`fetch-depth: 0`).
#
# Both callers also check, on both CSVs (the same function): every row's version is `X.Y.Z` with no `v`, and is a tag that exists
# (a row for a scratch tag, such as 9.9.9, fails); the versions are unique and ascending (so the last row is the newest).
#
# Release tags are the tags of the shape X.Y.Z (the project's tags have no `v`; the workflows trigger on both shapes, and a `v` tag would
# be a row the pages say is not written). Tags before FIRST_TAG have no row (the CSVs start there; the older rows 0.17.0, 0.19.0 and
# 0.19.1 are a first attempt, still tags, still checked to be tags).
#
# And it checks the cause of a missing row before the row: each tag it checks is matched by a pattern of `on.push.tags` in both
# workflows (`.github/workflows/binary-size.yaml`, `build-cost.yaml`), read as GitHub reads a filter (`*` is any run of characters
# but `/`, `**` any run, `+` one or more of the character before it, `[...]` a class, every other character itself). RFC-041's
# defect was a filter, `v*.*.*`, that matched none of the project's tags, so the workflows never fired on any of 38 releases.
# A `!` pattern is not understood and fails.
#
# What it needs: the full history and the tags (the `docs` job's checkout has both); a shallow clone is refused, because a check that
# sees few tags passes by seeing nothing. What it is not: a check that the numbers are right (`project_checks.rs` (module `budget_pipeline`) holds the CSVs' own
# arithmetic) or that the workflow ran for a tag it does not know about.
#
# Exit: 0 every row is there; 1 a row is missing, duplicated, malformed or unmatched (or the premise fails); 2 usage.

set -euo pipefail

FIRST_TAG="0.25.3"
TAG_RE='^[0-9]+\.[0-9]+\.[0-9]+$'
CSVS=(
  "docs/src/reference/binary-size-budget/binary-size.csv"
  "docs/src/reference/build-cost-budget/compile-time.csv"
)

MODE="${1:-}"
if [[ -z "$MODE" ]]; then
  echo "usage: scripts/check-budget-rows.sh <tag> | --all-but-newest [repo-root]" >&2
  exit 2
fi
ROOT="${2:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." &>/dev/null && pwd)}"
cd "$ROOT"

if [[ "$(git rev-parse --is-shallow-repository)" != "false" ]]; then
  echo "FAIL: this is a shallow clone; the tags this reads are not all there (check out with fetch-depth: 0)" >&2
  exit 1
fi

# The release tags, oldest first.
mapfile -t TAGS < <(git tag --list | grep -E "$TAG_RE" | sort -V || true)
declare -A is_tag=()
for t in "${TAGS[@]}"; do is_tag[$t]=1; done

# Release tags from FIRST_TAG on.
MEASURED=()
for t in "${TAGS[@]}"; do
  if [[ "$(printf '%s\n%s\n' "$FIRST_TAG" "$t" | sort -V | head -n 1)" == "$FIRST_TAG" ]]; then
    MEASURED+=("$t")
  fi
done
if [[ ${#MEASURED[@]} -eq 0 ]]; then
  echo "FAIL: no release tag from $FIRST_TAG on is in this clone (a tag-less checkout would pass by seeing nothing)" >&2
  exit 1
fi

fail=0

WORKFLOWS=(
  ".github/workflows/binary-size.yaml"
  ".github/workflows/build-cost.yaml"
)

# The patterns of `on.push.tags` of a workflow, one per line.
tag_filters() {
  awk '
    /^on:/ { on = 1; next }
    on && /^[^ #]/ { on = 0 }
    on && /^  push:/ { push = 1; next }
    on && push && /^  [^ #]/ { push = 0 }
    on && push && /^    tags:/ { t = 1; next }
    on && push && t && /^    [^ #-]/ { t = 0 }
    on && push && t && /^      - / { sub(/^      - */, ""); gsub(/[\047"]/, ""); print }
  ' "$1"
}

# A GitHub tag filter as an anchored regular expression.
filter_regex() {
  local p="$1"
  p="${p//./\\.}"
  p="${p//\*\*/$'\001'}"
  p="${p//\*/[^/]*}"
  p="${p//$'\001'/.*}"
  printf '^%s$' "$p"
}

# Each of the given tags is matched by a pattern of `on.push.tags` in every workflow.
filters_match() {
  local wf pat tag hit
  for wf in "${WORKFLOWS[@]}"; do
    local pats=()
    mapfile -t pats < <(tag_filters "$wf")
    if [[ ${#pats[@]} -eq 0 ]]; then
      echo "FAIL: no pattern of on.push.tags was read from $wf (a workflow with no tag filter never runs on a tag)" >&2
      fail=1
      continue
    fi
    for pat in "${pats[@]}"; do
      if [[ "$pat" == '!'* ]]; then
        echo "FAIL: $wf: the tag pattern '$pat' is a negation, which this check does not understand" >&2
        fail=1
      fi
    done
    for tag in "$@"; do
      hit=0
      for pat in "${pats[@]}"; do
        if [[ "$tag" =~ $(filter_regex "$pat") ]]; then hit=1; fi
      done
      if [[ $hit -eq 0 ]]; then
        echo "FAIL: $wf: on.push.tags (${pats[*]}) matches no pattern for the tag $tag, so the workflow does not run on it (RFC-041: \`v*.*.*\` matched none of the project's tags)" >&2
        fail=1
      fi
    done
  done
}

# A row exists for each of the given tags, exactly once, in each CSV.
rows_exist() {
  local csv tag n
  for csv in "${CSVS[@]}"; do
    for tag in "$@"; do
      n=$(awk -F, -v v="$tag" 'NR > 1 && $1 == v { c++ } END { print c + 0 }' "$csv")
      if [[ "$n" -eq 0 ]]; then
        echo "FAIL: $csv has no row for $tag (the release workflow did not fire, has not finished, or its commit-back failed: see on.push.tags and the run's log)" >&2
        fail=1
      elif [[ "$n" -gt 1 ]]; then
        echo "FAIL: $csv has $n rows for $tag (one release, one row)" >&2
        fail=1
      fi
    done
  done
}

# Each CSV's rows are well-formed as to their version: X.Y.Z, a tag that exists, unique, ascending.
rows_are_sound() {
  local csv v
  for csv in "${CSVS[@]}"; do
    local versions=()
    mapfile -t versions < <(awk -F, 'NR > 1 { print $1 }' "$csv")
    for v in "${versions[@]}"; do
      if [[ ! "$v" =~ $TAG_RE ]]; then
        echo "FAIL: $csv: the version '$v' is not X.Y.Z (the CSV has no v prefix)" >&2
        fail=1
      elif [[ -z "${is_tag[$v]+x}" ]]; then
        echo "FAIL: $csv: a row for $v, which is not a tag (a scratch tag's row is a row for a release that was not made)" >&2
        fail=1
      fi
    done
    local dup
    dup=$(printf '%s\n' "${versions[@]}" | sort -V | uniq -d | tr '\n' ' ')
    if [[ -n "$dup" ]]; then
      echo "FAIL: $csv: more than one row for: $dup" >&2
      fail=1
    fi
    if [[ "$(printf '%s\n' "${versions[@]}" | sort -V | tr '\n' ' ')" != "$(printf '%s\n' "${versions[@]}" | tr '\n' ' ')" ]]; then
      echo "FAIL: $csv: the rows are not in ascending version order (the last row is not the newest)" >&2
      fail=1
    fi
  done
}

case "$MODE" in
  --all-but-newest)
    newest="${MEASURED[${#MEASURED[@]} - 1]}"
    wanted=("${MEASURED[@]:0:${#MEASURED[@]} - 1}")
    if [[ ${#wanted[@]} -eq 0 ]]; then
      echo "FAIL: only one release tag ($newest) from $FIRST_TAG on is in this clone; nothing is left to check once the newest is exempt" >&2
      exit 1
    fi
    filters_match "${MEASURED[@]}"
    rows_exist "${wanted[@]}"
    rows_are_sound
    echo "  checked ${#wanted[@]} tags, $FIRST_TAG to ${wanted[${#wanted[@]} - 1]} (the newest, $newest, is exempt), in ${#CSVS[@]} CSVs" >&2
    ;;
  -*)
    echo "usage: scripts/check-budget-rows.sh <tag> | --all-but-newest [repo-root]" >&2
    exit 2
    ;;
  *)
    if [[ ! "$MODE" =~ $TAG_RE ]]; then
      echo "FAIL: '$MODE' is not a release tag of the shape X.Y.Z" >&2
      exit 1
    fi
    if [[ -z "${is_tag[$MODE]+x}" ]]; then
      echo "FAIL: '$MODE' is not a tag of this repository" >&2
      exit 1
    fi
    if [[ "$(printf '%s\n%s\n' "$FIRST_TAG" "$MODE" | sort -V | head -n 1)" != "$FIRST_TAG" ]]; then
      echo "FAIL: $MODE is before $FIRST_TAG, the first tag with a row; there is nothing to check" >&2
      exit 1
    fi
    filters_match "$MODE"
    rows_exist "$MODE"
    rows_are_sound
    echo "  checked $MODE in ${#CSVS[@]} CSVs" >&2
    ;;
esac

exit "$fail"
