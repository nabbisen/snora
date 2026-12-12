#!/usr/bin/env bash
set -euo pipefail

# Coverage tranche 4, P96 (B1-045, B1-041): the snora crates each
# feature combination actually pulls in are exactly the ones `design/feature-flags.md`
# and `crates/snora/src/lib.rs`'s "Layering" doc say.
#
# `cargo check` on a matrix row proves a combination compiles; it does not prove that
# `snora-design` and `snora-style` are *absent* from a build that does not ask for them, nor
# that `design` alone does not drag `snora-widgets` in. A `[dependencies]` line added to the
# wrong crate, or a feature that names `dep:snora-widgets` from `design`, keeps every build
# green and changes what an adopter downloads and compiles.
#
# What it reads: `cargo tree -e normal --prefix none` (what a consumer ships: no dev- or
# build-dependencies), reduced to the `snora*` crate names, and compared as an exact set.
# Exact, not "does not contain": a crate that appears and is not in the list fails too, so a
# new edge is a decision made here.
#
# Not caught: an edge to a non-snora crate (the iced and leaf-independence gates are the
# neighbouring steps); that a crate the set names is used.
#
# Usage: scripts/check-dependency-edges.sh

cd "$(git rev-parse --show-toplevel)"

failures=()

# crates <cargo tree args...>: the sorted, space-joined `snora*` crate names in the tree.
crates() {
  cargo tree "$@" -e normal --prefix none | awk '$1 ~ /^snora/ { print $1 }' | sort -u | tr '\n' ' ' | sed 's/ $//'
}

# expect <label> <want> <cargo tree args...>
expect() {
  local label="$1" want="$2"
  shift 2
  local got
  got=$(crates "$@")
  if [[ "$got" == "$want" ]]; then
    printf '  OK: %s: %s\n' "$label" "$got"
  else
    failures+=("$label: want [$want], got [$got]")
    printf '  FAIL: %s\n    want: %s\n    got:  %s\n' "$label" "$want" "$got"
  fi
}

echo "== the snora crates in each build =="
expect "engine only (no-default-features, iced-default)" \
  "snora snora-core snora-interaction" \
  -p snora --no-default-features --features iced-default
expect "default (widgets): no snora-design, no snora-style" \
  "snora snora-core snora-interaction snora-widgets" \
  -p snora
expect "widgets + design: both appear" \
  "snora snora-core snora-design snora-interaction snora-style snora-widgets" \
  -p snora --features design
expect "design only: tokens and the bridge, no snora-widgets" \
  "snora snora-core snora-design snora-interaction snora-style" \
  -p snora --no-default-features --features design,iced-default
expect "snora-widgets without design: no snora-design, no snora-style" \
  "snora-core snora-interaction snora-widgets" \
  -p snora-widgets --no-default-features --features iced-default

echo
echo "== the style bridge's own edges =="
# --depth 1: its direct dependencies only. `snora-style` "depends on `iced` and `snora-design` only"
# (lib.rs, Layering): not on snora-core, not on snora-widgets, not on snora-interaction.
expect "snora-style depends on snora-design among the snora crates, and on no other" \
  "snora-design snora-style" \
  -p snora-style --depth 1

echo
if ((${#failures[@]} > 0)); then
  printf '%s\n' "${#failures[@]} failure(s):" >&2
  printf '  - %s\n' "${failures[@]}" >&2
  exit 1
fi
echo "OK: every build has exactly the snora crates the book says."
