#!/usr/bin/env bash
set -euo pipefail

# Coverage tranche 4, P96 (B1-045, B1-041): the snora crates each
# feature combination actually pulls in are exactly the ones `reference/feature-flags.md`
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
# neighbouring steps), **except mundy and zbus, which the last section reads for `system-appearance`
# (RFC-144 step 3)**; that a crate the set names is used.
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
# `system-appearance` needs `design` (an `Appearance` is what it resolves to) and nothing else: not `snora-widgets`.
expect "system-appearance alone: design comes with it, snora-widgets does not" \
  "snora snora-core snora-design snora-interaction snora-style" \
  -p snora --no-default-features --features system-appearance,iced-default
expect "widgets + system-appearance: both appear" \
  "snora snora-core snora-design snora-interaction snora-style snora-widgets" \
  -p snora --features system-appearance

echo
echo "== the style bridge's own edges =="
# --depth 1: its direct dependencies only. `snora-style` "depends on `iced` and `snora-design` only"
# (lib.rs, Layering): not on snora-core, not on snora-widgets, not on snora-interaction.
expect "snora-style depends on snora-design among the snora crates, and on no other" \
  "snora-design snora-style" \
  -p snora-style --depth 1

echo
echo "== mundy and zbus: what an application has with and without \`system-appearance\` (RFC-144 step 3) =="
# Pinned to the platform whose tree carries zbus, as `check-opt-out-probe.sh` is: "absent" on an unspecified target is a weaker
# claim than it looks. **Reads the output, not the exit code** (`cargo tree -i` exits 0 when it has nothing to print).
readonly TARGET="x86_64-unknown-linux-gnu"

# names <cargo tree args...>: every crate name in the normal tree of one build, sorted and unique.
names() { cargo tree "$@" --target "$TARGET" -e normal --prefix none | awk '{ print $1 }' | sort -u; }

# check <label> <ok: 0|1> <detail>
check() {
  if [[ "$2" == 1 ]]; then
    printf '  OK: %s\n' "$1"
  else
    failures+=("$1: $3")
    printf '  FAIL: %s\n    %s\n' "$1" "$3"
  fi
}

without=$(names -p snora --no-default-features --features design)
with=$(names -p snora --no-default-features --features system-appearance)
for crate in mundy zbus; do
  if grep -qx "$crate" <<<"$without"; then
    check "without the feature (and without iced's defaults), $crate is absent" 0 "$crate is in the tree of -p snora --no-default-features --features design"
  else
    check "without the feature (and without iced's defaults), $crate is absent" 1 ""
  fi
  if grep -qx "$crate" <<<"$with"; then
    check "with the feature, $crate is present on $TARGET" 1 ""
  else
    check "with the feature, $crate is present on $TARGET" 0 "$crate is not in the tree of -p snora --no-default-features --features system-appearance"
  fi
done
# The feature is what asks for mundy: `snora` is among its dependents (not iced_winit alone, which is off here).
dependents=$(cargo tree -p snora --no-default-features --features system-appearance --target "$TARGET" -e normal -i mundy --depth 1 --prefix none | awk '{ print $1 }' | sort -u | tr '\n' ' ' | sed 's/ $//')
if [[ "$dependents" == "mundy snora" ]]; then
  check "with the feature and no iced defaults, mundy's only dependent is snora" 1 ""
else
  check "with the feature and no iced defaults, mundy's only dependent is snora" 0 "dependents are [$dependents]"
fi
# Only the features the two preferences need (`async-io` is the runtime iced's own reader asks of it). A `_` name is mundy's own
# internal feature, named by the public ones.
public_features=$(cargo tree -p snora --no-default-features --features system-appearance --target "$TARGET" -e features -i mundy --prefix none \
  | grep -o '^mundy feature "[^"_][^"]*"' | sed 's/^mundy feature //' | sort -u | tr '\n' ' ' | sed 's/ $//')
want='"async-io" "color-scheme" "contrast"'
if [[ "$public_features" == "$want" ]]; then
  check "mundy is asked for exactly $want" 1 ""
else
  check "mundy is asked for exactly $want" 0 "got [$public_features]"
fi
# With iced's defaults on (the default build), the feature adds no third-party crate: every one is already there for
# `linux-theme-detection`. Compared as the set of crates outside snora's own.
third_party() { cargo tree "$@" --target "$TARGET" -e normal --prefix none | awk '$1 !~ /^snora/ { print $1 " " $2 }' | sort -u; }
if diff <(third_party -p snora --features design) <(third_party -p snora --features system-appearance) >/dev/null; then
  check "with iced's defaults on, the feature adds no third-party crate" 1 ""
else
  check "with iced's defaults on, the feature adds no third-party crate" 0 "the third-party sets of --features design and --features system-appearance differ"
fi

echo
if ((${#failures[@]} > 0)); then
  printf '%s\n' "${#failures[@]} failure(s):" >&2
  printf '  - %s\n' "${failures[@]}" >&2
  exit 1
fi
echo "OK: every build has exactly the snora crates the book says."
