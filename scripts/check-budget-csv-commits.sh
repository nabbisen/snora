#!/usr/bin/env bash
#
# check-budget-csv-commits.sh -- RFC-155 C1 (C2-B15): "Humans never edit the CSV directly."
#
# `docs/src/reference/binary-size-budget.md` ("Humans never edit the CSV directly") and `build-cost-budget.md` ("Do not hand-edit the
# CSV; let the script and the CI workflow manage it") say the two budget CSVs are written by the release bot and by nobody else. No
# hook or CI step refused a hand edit; this reads it back from history.
#
# Rule. Take each CSV's commits, oldest first. The human era ends at the first commit whose COMMITTER is `github-actions[bot]` (the
# 0.25.3 row; the bot's author name is the pusher's, so the committer is what tells). Every later commit that touches the CSV must
# (1) have the committer `github-actions[bot]` and (2) have the subject `docs: append (binary size|build cost) for [v]X.Y.Z [skip ci]`,
# the message the two workflows write -- or be named in `scripts/budget-csv-exemptions.txt` with a reason.
#
# The exemptions file holds one `<full sha> <reason>` per line. An entry that matches no commit of either CSV after the boundary FAILS
# (an allow-list that matches nothing is a hole, not a record), and so does a line without a reason.
#
# What it is not: a security control. A committer name is whatever git was told. It reads whether the history says what the page says.
# What it needs: the full history (the docs job checks out with `fetch-depth: 0`); a shallow clone is refused, because a check that
# sees one commit passes by seeing nothing.
#
# Usage: scripts/check-budget-csv-commits.sh [repo-root]      Exit: 0 history agrees; 1 a commit does not (or the premise fails).

set -euo pipefail

ROOT="${1:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." &>/dev/null && pwd)}"
cd "$ROOT"

BOT="github-actions[bot]"
CSVS=(
  "docs/src/reference/binary-size-budget/binary-size.csv"
  "docs/src/reference/build-cost-budget/compile-time.csv"
)
EXEMPT_FILE="scripts/budget-csv-exemptions.txt"
SUBJECT_RE='^docs: append (binary size|build cost) for v?[0-9]+\.[0-9]+\.[0-9]+ \[skip ci\]$'

if [[ "$(git rev-parse --is-shallow-repository)" != "false" ]]; then
  echo "FAIL: this is a shallow clone; the history this reads is not all there (check out with fetch-depth: 0)" >&2
  exit 1
fi

declare -A exempt_reason=()
declare -A exempt_used=()
if [[ -f "$EXEMPT_FILE" ]]; then
  while IFS= read -r line; do
    [[ -z "$line" || "$line" == \#* ]] && continue
    sha="${line%% *}"
    reason="${line#"$sha"}"
    reason="${reason# }"
    if [[ ! "$sha" =~ ^[0-9a-f]{40}$ ]]; then
      echo "FAIL: $EXEMPT_FILE: '$sha' is not a full sha" >&2
      exit 1
    fi
    if [[ -z "$reason" ]]; then
      echo "FAIL: $EXEMPT_FILE: $sha has no reason" >&2
      exit 1
    fi
    exempt_reason[$sha]="$reason"
  done < "$EXEMPT_FILE"
fi

fail=0
for csv in "${CSVS[@]}"; do
  seen_bot=0
  checked=0
  while IFS=$'\t' read -r sha committer subject; do
    [[ -z "$sha" ]] && continue
    if [[ $seen_bot -eq 0 ]]; then
      if [[ "$committer" == "$BOT" ]]; then
        seen_bot=1
      else
        continue
      fi
    fi
    checked=$((checked + 1))
    if [[ -n "${exempt_reason[$sha]+x}" ]]; then
      exempt_used[$sha]=1
      continue
    fi
    if [[ "$committer" != "$BOT" ]]; then
      echo "FAIL: $csv: ${sha:0:7} was committed by '$committer', not $BOT: \"$subject\"" >&2
      fail=1
    elif [[ ! "$subject" =~ $SUBJECT_RE ]]; then
      echo "FAIL: $csv: ${sha:0:7} (committed by the bot) has the subject \"$subject\", not 'docs: append ... for <tag> [skip ci]'" >&2
      fail=1
    fi
  done < <(git log --reverse --format='%H%x09%cn%x09%s' -- "$csv")
  if [[ $seen_bot -eq 0 ]]; then
    echo "FAIL: $csv: no commit by $BOT in its history (the boundary is not found)" >&2
    fail=1
  fi
  echo "  ok   $csv: $checked commit(s) since the bot's first" >&2
done

for sha in "${!exempt_reason[@]}"; do
  if [[ -z "${exempt_used[$sha]+x}" ]]; then
    echo "FAIL: $EXEMPT_FILE: ${sha:0:7} (${exempt_reason[$sha]}) matches no commit of either CSV after the bot's first" >&2
    fail=1
  fi
done

exit "$fail"
