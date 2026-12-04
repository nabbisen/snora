#!/usr/bin/env bash
set -euo pipefail

# snora's marks font (RFC-145): the committed file is what its source makes, and one font system loads it.
#
# 1. `crates/snora-interaction/fonts/snora-marks.ttf` is byte for byte what `make-marks-font.py` writes, so the file
#    nobody can read in a diff is the one the outlines in that script describe.
# 2. The dependency tree holds exactly one `iced_graphics`. snora puts the font in `iced_graphics`' font system; with
#    two versions it would go into one system and be drawn from the other, as missing glyphs. `cargo tree -i` refuses a
#    name that two versions answer to, which is what this relies on.
#
# Usage: scripts/check-marks-font.sh

cd "$(git rev-parse --show-toplevel)"

python3 scripts/make-marks-font.py --check

tree=$(cargo tree --locked --all-features --target all --invert iced_graphics --depth 0) || {
  echo "FAIL: the tree does not hold exactly one iced_graphics (cargo's message is above)"
  exit 1
}
echo "OK: one copy: $tree"
