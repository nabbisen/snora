#!/usr/bin/env bash
set -euo pipefail

# Brings the probe's own Cargo.lock up to the versions of the snora crates it reaches by path, and **refuses if anything else in
# the lock would move**. Run by `.github/workflows/system-appearance-probe.yaml` before `cargo build --locked`.
#
# Why this exists (RFC-156 Unit 0, step A): the lock names each path crate with its version (`name = "snora"`, `version = "0.73.0"`).
# A release raises those versions, and from then on `cargo build --locked` stops with "cannot update the lock file": **the probe
# committed for 0.71 failed `--locked` at 0.73** (its lock still said 0.71.0). Nothing in a release bumps this lock, because the probe
# is in no workspace. So the workflow refreshes exactly the path crates' own lines, and the build after it is still `--locked`:
# every external crate stays at the version this lock pinned, and a change to any of those is a refusal here, not a surprise.
#
# Usage: scripts/system-appearance-probe/relock.sh      (offline: CARGO_NET_OFFLINE=true)

here="$(cd "$(dirname "$0")" && pwd)"
manifest="$here/Cargo.toml"
lock="$here/Cargo.lock"
before="$(mktemp)"
trap 'rm -f "$before"' EXIT
cp "$lock" "$before"
cargo update --workspace --manifest-path "$manifest"
changes="$(diff "$before" "$lock" | grep -E '^[<>]' || true)"
other="$(printf '%s\n' "$changes" | grep -v -E '^[<>] version = "[0-9][0-9A-Za-z.+-]*"$' | grep -v '^$' || true)"
if [ -n "$other" ]; then
  echo "REFUSED: refreshing the path crates' versions would change more than version lines of Cargo.lock:" >&2
  printf '%s\n' "$other" >&2
  exit 1
fi
if [ -z "$changes" ]; then
  echo "Cargo.lock: already at the path crates' versions"
else
  echo "Cargo.lock: the path crates' version lines refreshed, and nothing else moved:"
  printf '%s\n' "$changes"
fi
