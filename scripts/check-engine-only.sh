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
if ((${#failures[@]} > 0)); then
  printf '%s\n' "${#failures[@]} failure(s):" >&2
  printf '  - %s\n' "${failures[@]}" >&2
  exit 1
fi
echo "OK: the engine-only line builds."
