#!/usr/bin/env bash
set -euo pipefail

# Coverage tranche 4, P97 (C1-X01): README.md's "Quick start" Rust block and the
# doc block of crates/snora/src/lib.rs under "The `README.md` quick start" are
# the same program, byte for byte after the `//! ` prefix is removed.
#
# Why: lib.rs says "kept byte-identical on purpose (F-23, RFC-089) so it is
# compile-checked here instead of only looking correct. If you change one,
# change the other." The doc block is compiled by `cargo test --doc`; the
# README's copy is read by adopters and compiled by nothing. Only this equality
# makes "the doctest compiles" mean "the README's program compiles".
#
# Not caught: that either block is a good example; the version in the README's
# TOML block (scripts/check-version-snippets.sh holds that).
#
# Usage: scripts/check-quick-start.sh

cd "$(git rev-parse --show-toplevel)"

readme_block=$(awk '
  /^## Quick start/ { in_section = 1; next }
  in_section && /^## / { exit }
  in_section && /^```rust$/ { in_block = 1; next }
  in_section && in_block && /^```$/ { exit }
  in_block { print }
' README.md)

lib_block=$(awk '
  /^\/\/! # The `README.md` quick start/ { in_section = 1; next }
  in_section && /^\/\/! # / { exit }
  in_section && /^\/\/! ```rust,no_run$/ { in_block = 1; next }
  in_section && in_block && /^\/\/! ```$/ { exit }
  in_block { sub(/^\/\/! ?/, ""); print }
' crates/snora/src/lib.rs)

# A reader that found nothing would compare two empty strings and pass.
if [[ $(printf '%s\n' "$readme_block" | wc -l) -lt 10 ]]; then
  echo "error: could not read README.md's Quick start Rust block (found: $(printf '%s' "$readme_block" | wc -l) lines)" >&2
  exit 1
fi
if [[ $(printf '%s\n' "$lib_block" | wc -l) -lt 10 ]]; then
  echo "error: could not read the lib.rs quick-start doc block" >&2
  exit 1
fi

if [[ "$readme_block" != "$lib_block" ]]; then
  echo "error: README.md's Quick start block and crates/snora/src/lib.rs's \"The README.md quick start\" doc block differ:" >&2
  diff <(printf '%s\n' "$readme_block") <(printf '%s\n' "$lib_block") >&2 || true
  exit 1
fi
echo "ok: README.md's Quick start Rust block is the lib.rs doc block ($(printf '%s\n' "$readme_block" | wc -l) lines)"
