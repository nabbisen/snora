#!/usr/bin/env bash
set -euo pipefail

# Coverage tranche 4, P41 (B1-034, B2-023, B2-025): `design` is purely additive. Turning it on
# changes nothing an application that does not call it draws.
#
# The claim is a relation between two builds, so this compares two builds. It runs
# `tests/design_additive.rs` (one engine-path scene: a header, a side bar, a modal dialog and a
# toast, through `snora::render`, with its text, on tiny-skia) in a `widgets` build and in a
# `widgets,design` build, reads the hash each prints, and fails if the two differ. No value is
# pinned anywhere: a pinned hash would fail on a change in how tiny-skia or iced draws, with no
# regression, and would pass a `design`-only change in the build that does not have `design`.
#
# Both builds run on this machine, with this machine's fonts, so the text in the scene cannot
# differ between them.
#
# Not caught: a part of the engine path the scene does not reach (a sheet, a context menu, the
# header's menus, the footer, the tab bar, the breadcrumb); a difference that shows in no pixel
# of this scene.
#
# Usage: scripts/check-design-additive.sh

cd "$(git rev-parse --show-toplevel)"

export ICED_TEST_BACKEND=tiny-skia

# hash_in <features>: the hash the scene's frame has in a build with exactly these features.
hash_in() {
  local out
  out=$(cargo test -p snora --no-default-features --features "$1" --test design_additive -- --nocapture --test-threads=1 2>&1) || {
    printf '%s\n' "$out" >&2
    echo "error: design_additive failed to build or run with --features $1" >&2
    return 1
  }
  local line
  line=$(grep -o -m1 'design_additive_hash 0x[0-9a-f]*' <<<"$out" || true)
  if [[ -z "$line" ]]; then
    printf '%s\n' "$out" >&2
    echo "error: design_additive printed no hash with --features $1 (is it skipped, or did it run no test?)" >&2
    return 1
  fi
  awk '{print $2}' <<<"$line"
}

without=$(hash_in widgets,iced-default)
with=$(hash_in widgets,design,iced-default)
echo "widgets:        $without"
echo "widgets,design: $with"
if [[ "$without" != "$with" ]]; then
  echo "error: the engine path draws another frame with \`design\` on ($with) than with it off ($without):" >&2
  echo "       \`design\` changed something an application that does not call it draws." >&2
  exit 1
fi
echo "OK: the engine path draws the same frame with and without \`design\`."
