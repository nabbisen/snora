#!/usr/bin/env bash
set -euo pipefail

# 0.65 (RFC-134 Unit 1 review, Q-1 and its addendum). The rendered tests of `snora` run in separate jobs, so that the
# three sweeps (the longest part of a job) do not sit on the critical path with everything else. With all features, on each
# renderer, and once without `lucide-icons`:
#
#   tiny-skia, all features   rendered-tiny-skia             the library's unit tests and every target not named below
#                             rendered-sweeps-tiny-skia      the sweeps, and the slow target
#                             rendered-size-sweep-tiny-skia  the size sweep
#   wgpu, all features        rendered-wgpu                  the library's unit tests, every target not named below, and
#                                                            the size sweep (0.71: one job until then, and too long)
#                             rendered-sweeps-wgpu           the sweeps, and the slow target
#   tiny-skia, no lucide      rendered-tiny-skia-no-lucide   the library's unit tests, every target but the sweeps, and the
#                                                            doc-tests, as the feature set
#
# **The size sweep is a third half** (0.71, RFC-144 step 2): `size_sweep` draws every scene at the five text sizes on both paths (about
# 280 s on tiny-skia on CI's runner), and has a job of its own on tiny-skia (`rendered-size-sweep-tiny-skia`), beside the others, so that it
# adds no wall-clock time to any of them. On wgpu it runs with the rest, at two of the five sizes.
#
# **The slow target is a fourth part** (0.75): `every_control` was a third of the tests' time in "Rendered tests on wgpu" (311 of 980 s), which
# passed 25 minutes twice in ten runs on `main` (25:37 and 25:01, 2026-12-22; the owner's rule is in ci.yaml). It runs in the sweeps' job on
# each renderer, which had the room, so no job is added. **`pressed_ring` joined it after 0.78.0**
# (124 to 186 s, the longest of what was left): the job passed 25 minutes twice in ten runs again (25:48 and 27:30, 2026-12-29). **They are not sweeps:** without `lucide-icons` they still run, with `rest`.
#
# **The sweeps are not run without `lucide-icons`** (RFC-139 round 3). Since RFC-139 the marks snora draws are the same
# glyphs in every build (from snora's own font since RFC-145), the non-text table the sweeps record is identical row for
# row with and without the feature, and `lucide_marks_in_the_starting_state.rs` (in `rest`, so it runs in both) guards that they cannot diverge again. Before,
# the two combinations drew different marks and each had its sweeps.
#
# **Each integration-test target runs in exactly one job of the all-features set on each renderer, and every one but the
# sweeps in the no-lucide job, by construction:** this script is the one place the sweeps are named, and it prints cargo's
# flags for each half.
#
#   scripts/rendered-targets.sh rest all-features|no-lucide, sweeps all-features, slow all-features, or size all-features
#                  --test a --test b ...   (`rest`: every target no other part names; add `--lib` and `--doc` yourself)
#   scripts/rendered-targets.sh check
#                  exits non-zero unless the four parts partition `crates/snora/tests/*.rs`, every sweep named here exists,
#                  and ci.yaml's jobs on each renderer (by their `ICED_TEST_BACKEND`) run the library's tests and each half
#                  exactly once with all features, taking their targets from here; and the no-lucide job runs `rest` once
#
# The feature set is a name and not a flag: the targets are the same files under either, and what the argument does is
# make ci.yaml say which combination each job is, so that `check` can count them.
#
# **The direction of a mistake is the safe one.** A new sweep that is not named here runs in `rest` (slower, never
# skipped); a name that is not a test file fails `check`. A developer's `cargo test -p snora --all-features` still runs
# everything: nothing is marked `#[ignore]`.

cd "$(git rev-parse --show-toplevel)"

# The sweeps: read the drawn pixels of every scene in every preset, on every surface, in every state. Measured at 0.65
# on tiny-skia: nontext_sweep 281 s, text_sweep 83 s, form_unstyled_drawn 53 s.
SWEEPS=(nontext_sweep text_sweep form_unstyled_drawn)

# The size sweep: its own job (see above).
SIZE=(size_sweep)

# The slow targets: beside the sweeps with all features, with `rest` without `lucide-icons` (see above).
SLOW=(every_control pressed_ring)

targets() { # every integration-test target of snora: tests/*.rs, which cargo discovers by itself
  local f
  for f in crates/snora/tests/*.rs; do basename "$f" .rs; done
}

is_size() {
  local s
  for s in "${SIZE[@]}"; do [ "$s" = "$1" ] && return 0; done
  return 1
}

is_slow() {
  local s
  for s in "${SLOW[@]}"; do [ "$s" = "$1" ] && return 0; done
  return 1
}

feature_set_ok() { [ "$1" = all-features ] || [ "$1" = no-lucide ]; }

is_sweep() {
  local s
  for s in "${SWEEPS[@]}"; do [ "$s" = "$1" ] && return 0; done
  return 1
}

flags() { # rest | sweeps | slow | size
  local t out=()
  feature_set_ok "${2:-}" || { echo "usage: scripts/rendered-targets.sh rest all-features|no-lucide, sweeps all-features, slow all-features, or size all-features" >&2; exit 2; }
  [ "$1" = size ] && [ "$2" = no-lucide ] && { echo "rendered-targets.sh: the size sweep does not run in the no-lucide combination" >&2; exit 2; }
  [ "$1" = slow ] && [ "$2" = no-lucide ] && { echo "rendered-targets.sh: the slow target runs with \`rest\` in the no-lucide combination" >&2; exit 2; }
  # The sweeps are not run without `lucide-icons` (RFC-139 round 3): there is no such half to print.
  [ "$1" = sweeps ] && [ "$2" = no-lucide ] && { echo "rendered-targets.sh: the sweeps do not run in the no-lucide combination (RFC-139 round 3)" >&2; exit 2; }
  for t in $(targets); do
    if is_sweep "$t"; then
      [ "$1" = sweeps ] && out+=(--test "$t")
    elif is_size "$t"; then
      [ "$1" = size ] && out+=(--test "$t")
    elif is_slow "$t" && [ "$2" = all-features ]; then
      [ "$1" = slow ] && out+=(--test "$t")
    else
      [ "$1" = rest ] && out+=(--test "$t")
    fi
  done
  echo "${out[@]}"
}

# The lines, comments dropped, of every job of ci.yaml that draws on the renderer given: a job is what stands under a
# two-space key of `jobs:`, and it draws on a renderer when it sets `ICED_TEST_BACKEND` to it.
jobs_drawing_on() { # ci.yaml renderer
  awk -v want="ICED_TEST_BACKEND: $2" '
    function flush() { if (drawn) printf "%s", job; job = ""; drawn = 0 }
    /^jobs:[[:space:]]*$/ { jobs = 1; next }
    !jobs { next }
    /^  [A-Za-z0-9_-]+:[[:space:]]*$/ { flush(); next }
    /^[[:space:]]*#/ { next }
    { job = job $0 "\n"; if (index($0, want)) drawn = 1 }
    END { flush() }
  ' "$1"
}

check() {
  local ok=0 s t n=0 rest sweeps size slow in_slow
  for s in "${SWEEPS[@]}"; do
    if [ ! -f "crates/snora/tests/$s.rs" ]; then
      echo "rendered-targets.sh: the sweep \`$s\` is not a test file (crates/snora/tests/$s.rs): remove it from SWEEPS" >&2
      ok=1
    fi
  done
  for s in "${SIZE[@]}"; do
    if [ ! -f "crates/snora/tests/$s.rs" ]; then
      echo "rendered-targets.sh: the size target \`$s\` is not a test file (crates/snora/tests/$s.rs): remove it from SIZE" >&2
      ok=1
    fi
  done
  for s in "${SLOW[@]}"; do
    if [ ! -f "crates/snora/tests/$s.rs" ]; then
      echo "rendered-targets.sh: the slow target \`$s\` is not a test file (crates/snora/tests/$s.rs): remove it from SLOW" >&2
      ok=1
    fi
    # Without `lucide-icons` it has no part of its own, so `rest` must hold it, or nothing there runs it.
    case " $(flags rest no-lucide) " in
      *" $s "*) ;;
      *) echo "rendered-targets.sh: the slow target \`$s\` is not in the no-lucide combination's \`rest\`" >&2; ok=1 ;;
    esac
  done
  rest=$(flags rest all-features | tr ' ' '\n' | grep -v '^--test$' || true)
  sweeps=$(flags sweeps all-features | tr ' ' '\n' | grep -v '^--test$' || true)
  size=$(flags size all-features | tr ' ' '\n' | grep -v '^--test$' || true)
  slow=$(flags slow all-features | tr ' ' '\n' | grep -v '^--test$' || true)
  for t in $(targets); do
    n=$((n + 1))
    in_rest=$(printf '%s\n' "$rest" | grep -cx "$t" || true)
    in_sweeps=$(printf '%s\n' "$sweeps" | grep -cx "$t" || true)
    in_size=$(printf '%s\n' "$size" | grep -cx "$t" || true)
    in_slow=$(printf '%s\n' "$slow" | grep -cx "$t" || true)
    if [ $((in_rest + in_sweeps + in_size + in_slow)) -ne 1 ]; then
      echo "rendered-targets.sh: the target \`$t\` is in $((in_rest + in_sweeps + in_size + in_slow)) lists, not one" >&2
      ok=1
    fi
  done
  [ "$n" -gt 30 ] || { echo "rendered-targets.sh: only $n test targets found: the glob stopped reading" >&2; ok=1; }
  # Each renderer's jobs, with all features: the library's tests once, each half once, and nothing that runs every target
  # at once. The halves partition the targets (above), so each target then runs exactly once on each renderer.
  local ci=.github/workflows/ci.yaml renderer half lines count runs
  for renderer in tiny-skia wgpu; do
    lines=$(jobs_drawing_on "$ci" "$renderer")
    for half in rest sweeps size slow; do
      count=$(printf '%s\n' "$lines" | grep -c "scripts/rendered-targets.sh $half all-features" || true)
      [ "$count" -eq 1 ] \
        || { echo "rendered-targets.sh: ci.yaml's $renderer jobs must run \`scripts/rendered-targets.sh $half all-features\` exactly once, not $count times" >&2; ok=1; }
    done
    runs=$(printf '%s\n' "$lines" | grep 'cargo test -p snora --all-features' || true)
    count=$(printf '%s\n' "$runs" | grep -c -- ' --lib ' || true)
    [ "$count" -eq 1 ] \
      || { echo "rendered-targets.sh: ci.yaml's $renderer jobs must run snora's library tests (\`--lib\`) exactly once, not $count times" >&2; ok=1; }
    # A run that names no targets, or `--tests`, is every target again, whatever the other jobs run.
    count=$(printf '%s\n' "$runs" | grep . | grep -cE -- '--tests( |$)' || true)
    count=$((count + $(printf '%s\n' "$runs" | grep . | grep -vc '\[@\]' || true)))
    [ "$count" -eq 0 ] \
      || { echo "rendered-targets.sh: ci.yaml's $renderer jobs run snora's tests without taking their targets from this script (\`--tests\`, or no \`\"\${targets[@]}\"\`)" >&2; ok=1; }
  done
  # No job outside those two renderers' runs a half with all features (it would draw it a second time, on the default).
  for half in rest sweeps size slow; do
    count=$(grep -v '^[[:space:]]*#' "$ci" | grep -c "scripts/rendered-targets.sh $half all-features" || true)
    [ "$count" -eq 2 ] \
      || { echo "rendered-targets.sh: ci.yaml must run \`scripts/rendered-targets.sh $half all-features\` twice, once per renderer, not $count times" >&2; ok=1; }
  done
  [ "$(grep -v '^[[:space:]]*#' "$ci" | grep -c "scripts/rendered-targets.sh rest no-lucide")" -eq 1 ] \
    || { echo "rendered-targets.sh: ci.yaml must run \`scripts/rendered-targets.sh rest no-lucide\` exactly once" >&2; ok=1; }
  [ "$(grep -c "scripts/rendered-targets.sh sweeps no-lucide" "$ci")" -eq 0 ] \
    || { echo "rendered-targets.sh: ci.yaml runs the sweeps without lucide-icons, which RFC-139 round 3 dropped" >&2; ok=1; }
  # The no-lucide combination also runs the doc-tests (a plain `cargo test` did; `--lib --test ..` do not).
  [ "$(grep -c -- '--features widgets,design,iced-default --doc' "$ci")" -eq 1 ] \
    || { echo "rendered-targets.sh: ci.yaml must run the doc-tests of the no-lucide combination exactly once" >&2; ok=1; }
  [ "$ok" -eq 0 ] && echo "rendered-targets.sh: $n test targets, ${#SWEEPS[@]} of them sweeps and ${#SIZE[@]} the size sweep and ${#SLOW[@]} slow ones; with all features each is in exactly one job on each renderer, without lucide-icons every one but the sweeps is in the one job"
  return "$ok"
}

case "${1:-}" in
  rest | sweeps | size | slow) flags "$1" "${2:-}" ;;
  check) check ;;
  *) echo "usage: scripts/rendered-targets.sh rest all-features|no-lucide, sweeps all-features, slow all-features, size all-features, or check" >&2; exit 2 ;;
esac
