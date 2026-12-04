#!/usr/bin/env bash
set -euo pipefail

# Every example that shows toasts wires the attention message too: a file under examples/ that calls `.toasts(` also
# calls `.on_toast_attention(`. Without it no toast is held, so one can expire while it is read, or before it was shown,
# and nothing fails to compile. `starter`, `rtl` and `workbench` shipped that way, and `starter` is what an adopter
# copies.
#
# A source check: it asks whether the call is written, not whether `Holds::attend` is reached from it. Retire this script
# if RFC-148 makes forgetting the wiring impossible.
#
# Usage: scripts/check-example-toast-wiring.sh

cd "$(git rev-parse --show-toplevel)"

calls() { grep -v '^[[:space:]]*//' "$1" | grep -qF "$2"; }

checked=0
missing=()
while IFS= read -r file; do
  if calls "$file" '.toasts('; then
    checked=$((checked + 1))
    calls "$file" '.on_toast_attention(' || missing+=("$file")
  fi
done < <(find examples -name '*.rs' -not -path '*/target/*' | sort)

# No example showing toasts at all means this looked in the wrong place, not that all is well.
if [ "$checked" -eq 0 ]; then
  echo "FAIL: no file under examples/ calls .toasts( -- this check has nothing to read"
  exit 1
fi

if [ "${#missing[@]}" -ne 0 ]; then
  echo "FAIL: calls .toasts( and not .on_toast_attention( :"
  printf '  %s\n' "${missing[@]}"
  exit 1
fi

echo "OK: all $checked example files that show toasts wire on_toast_attention"
