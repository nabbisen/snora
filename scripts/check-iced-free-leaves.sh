#!/usr/bin/env bash
set -euo pipefail

# RFC-155 S1 (Unit 0 Request C, N-7; rows C1-A02, C1-A11, C1-A17b): `snora-core` and `snora-design` are
# "independent, iced-free leaves" (`reference/architecture.md`): no crate of the iced family in their
# dependency tree, and no other snora crate either.
#
# The two CI steps that held this ("snora-design has no iced dependency (Q3)" and "snora-core has no
# iced dependency, under any feature (RFC-083)") grepped the tree for `^iced ` -- the crate named
# `iced` and no other. A dependency on `iced_core`, `iced_widget` or `iced_futures` alone passed both
# (shown by a plant, RFC-155 Unit 0 Request C, N-7), so a leaf could drag the whole iced runtime in
# through its sub-crates and every gate stayed green. This reads the same `cargo tree`, and matches
# **every** crate whose name is `iced` or starts `iced_` / `iced-`, and every `snora*` crate other than
# the leaf itself (the D-1 step beside it still names the two directions between the leaves).
#
# What it reads: the tree `cargo tree -p <crate> <args> --prefix none` prints, line by line, **its
# output, not its exit code** (a clean exit with a tree that names iced is what it exists to refuse).
# Not caught: a crate that is iced's in all but its name (iced's own dependencies under another
# name: `winit`, `wgpu`, `cosmic-text` ... are what the "no GUI dependency" sentence is about, and
# `snora-core`'s only dependency is the optional icon font, which `manifest_guard.rs` pins).
#
# Usage: scripts/check-iced-free-leaves.sh <crate> [cargo tree args, e.g. --all-features]

cd "$(git rev-parse --show-toplevel)"

crate="${1:?usage: $0 <crate> [cargo tree args]}"
shift

tree=$(cargo tree -p "$crate" "$@" --prefix none)

# The premise, so a tree that was not read cannot pass: the first line is the crate itself.
if ! printf '%s\n' "$tree" | head -n 1 | grep -q "^$crate "; then
  echo "ERROR: 'cargo tree -p $crate' did not start with $crate: the tree was not read"
  printf '%s\n' "$tree" | head -n 5
  exit 1
fi

bad=$(printf '%s\n' "$tree" | grep -E '^(iced([_-][A-Za-z0-9_-]+)?|snora[A-Za-z0-9_-]*) ' | grep -v "^$crate " | sort -u || true)
if [ -n "$bad" ]; then
  echo "ERROR: $crate is an independent, iced-free leaf (reference/architecture.md), and its dependency tree has:"
  printf '%s\n' "$bad"
  exit 1
fi
echo "pass: no iced-family crate and no other snora crate in the dependency tree of $crate $*"
