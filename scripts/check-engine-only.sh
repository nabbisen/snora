#!/usr/bin/env bash
set -euo pipefail

# RFC-155 C3 (A1-033): the engine-only line the book gives builds, on its own.
#
# `getting-started/01-install.md` tells an application that supplies all of its own parts to write
#
#     snora = { version = "0.73", default-features = false }
#
# `examples/size_probe_engine` is that line (and an `iced` line of its own, which the application supplies). Before this script it was
# built only by `binary-size.yaml`, on a push to `main` that follows a release. The pull-request gates check
# `--no-default-features --features iced-default`, which is not the bare line, and they check it under `--workspace`, where feature
# unification across the workspace's members can hide a feature the line does not enable: a `cargo check` on the whole workspace
# compiles `snora-widgets` for another member, and so cannot say whether `snora` builds without it.
#
# So: `cargo check -p snora-size-probe-engine`, and nothing else on the command line. No `--workspace`, no `--all-features`, no
# `--features`: with resolver 2, selecting one package resolves features for that package's own dependency graph only.
#
# RFC-155 C3 (A1-038): and nothing changes for an application's own iced.
#
# The same page says that `default-features = false` "also turns off `iced-default`": "An application already has its own `iced`
# dependency, which supplies them [the renderers and windowing], so nothing changes for it." What an application's iced resolves to
# is what Cargo resolves, so this asks Cargo, twice, for a throw-away application written the way the page's reader writes it:
#
#   with   : `snora = { path, default-features = false }` and an `iced` line of its own
#   without: the same `iced` line alone
#
# and compares the features iced is built with. snora may add only its own three, which are the workspace's iced line's and which the
# book names: `tokio` (snora runs the application on iced's tokio executor, `01-install.md`), `web-colors` and `crisp`
# (`feature-flags.md`: how snora draws, always on). Anything else snora's engine put on iced would be a change for the application, and
# the sentence would be false. (Cargo features only add up, so a feature of the application's own line cannot be taken away, and is
# not asked about.)
#
# The applications are scratch crates under `${TMPDIR:-/tmp}`, each its own workspace with a copy of the repository's `Cargo.lock`, so
# that both resolve the versions the repository does. Pinned to one target for the reason `check-opt-out-probe.sh` gives.
#
# Usage: scripts/check-engine-only.sh

cd "$(git rev-parse --show-toplevel)"

readonly PROBE="snora-size-probe-engine"

failures=()
note() { printf '  %s\n' "$1"; }

echo "== the engine-only line builds on its own =="
if cargo check -p "$PROBE" >/dev/null 2>&1; then
  note "OK: $PROBE checks"
else
  failures+=("$PROBE does not check: the line the install page gives for an engine-only build does not build")
  note "FAIL: $PROBE does not check — running it again for the error:"
  cargo check -p "$PROBE" 2>&1 | tail -20 || true
fi

echo
echo "== nothing changes for an application's own iced (A1-038) =="
readonly TARGET="x86_64-unknown-linux-gnu"
# snora's own three, **written out here and not read from the workspace's iced line**: a list read from the line it checks would pass
# whatever someone added to it. A fourth is a change for every application, and is added here, with the reason, or not at all.
readonly -a ALLOWED=(crisp tokio web-colors)
iced_line=$(awk '/^iced = \{/ { on = 1 } on { print } on && /\]/ { exit }' Cargo.toml)
iced_version=$(grep -oE 'version = "[^"]+"' <<<"$iced_line" | head -1 | sed -E 's/version = "([^"]+)"/\1/')
if [[ -z "$iced_version" ]]; then
  failures+=("could not read the workspace's iced version from Cargo.toml")
  note "FAIL: no iced line read"
else
  scratch=$(mktemp -d "${TMPDIR:-/tmp}/snora-engine-only.XXXXXX")
  trap 'rm -rf "$scratch"' EXIT
  # The application's own line: what an application that picks its renderer and windowing writes.
  own="iced = { version = \"$iced_version\", default-features = false, features = [\"tiny-skia\", \"thread-pool\", \"x11\", \"wayland\"] }"
  make_app() {
    mkdir -p "$scratch/$1/src"
    echo 'fn main() {}' >"$scratch/$1/src/main.rs"
    printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[workspace]\n\n[dependencies]\n%s\n' "$1" "$2" >"$scratch/$1/Cargo.toml"
    cp Cargo.lock "$scratch/$1/Cargo.lock"
  }
  iced_features() {
    cargo tree --manifest-path "$scratch/$1/Cargo.toml" --target "$TARGET" -e features -i iced 2>/dev/null \
      | grep -oE 'iced feature "[^"]+"' | sed -E 's/iced feature "([^"]+)"/\1/' | sort -u
  }
  make_app without "$own"
  make_app with "snora = { path = \"$PWD/crates/snora\", default-features = false }
$own"
  mapfile -t WITHOUT < <(iced_features without)
  mapfile -t WITH < <(iced_features with)
  if [[ ${#WITHOUT[@]} -eq 0 || ${#WITH[@]} -eq 0 ]]; then
    failures+=("iced is not in a scratch application's tree (without snora: ${#WITHOUT[@]} features, with: ${#WITH[@]})")
    note "FAIL: no iced features read"
  else
    note "the application's own iced: ${#WITHOUT[@]} features; with snora's engine: ${#WITH[@]}"
    added=$(comm -13 <(printf '%s\n' "${WITHOUT[@]}") <(printf '%s\n' "${WITH[@]}") | tr '\n' ' ')
    extra=$(comm -13 <(printf '%s\n' "${ALLOWED[@]}") <(comm -13 <(printf '%s\n' "${WITHOUT[@]}") <(printf '%s\n' "${WITH[@]}")) | tr '\n' ' ')
    unseen=$(comm -23 <(printf '%s\n' "${ALLOWED[@]}") <(comm -13 <(printf '%s\n' "${WITHOUT[@]}") <(printf '%s\n' "${WITH[@]}")) | tr '\n' ' ')
    if [[ -n "$extra" ]]; then
      failures+=("snora's engine turns on iced features the application did not ask for, beyond its own (${ALLOWED[*]}): $extra")
      note "FAIL: added beyond snora's own: $extra"
    else
      note "OK: snora adds only its own: $added"
    fi
    # The comparison must be able to see a difference: snora's own three are the difference, so a run that sees none read nothing.
    if [[ -n "$unseen" ]]; then
      failures+=("the comparison did not see snora's own features ($unseen) added: it cannot be telling the two builds apart")
      note "FAIL: did not see $unseen added"
    fi
  fi
fi

echo
if ((${#failures[@]} > 0)); then
  printf '%s\n' "${#failures[@]} failure(s):" >&2
  printf '  - %s\n' "${failures[@]}" >&2
  exit 1
fi
echo "OK: the engine-only line builds, and changes nothing of an application's own iced."
