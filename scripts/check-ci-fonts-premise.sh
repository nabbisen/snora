#!/usr/bin/env bash
# Fails unless the installed `fonts-*` packages and `fontconfig-config` of the machine it runs on are exactly those
# `scripts/ci-fonts/packages.txt` lists, at those versions.
#
# That list is the premise of `scripts/ci-fonts.sh` (and of the gates' step 46, which runs the rendered tests under it): the
# copy of the runner's fonts is only a copy while the runner still has them. `ci.yaml` pins the runner image
# (`ubuntu-26.04`) so that it does; this is the step that says so when it does not (0.68; the architect's ruling, 2026-12-03).
# It compares the package list rather than the text widths: the list is the cause, needs no build, and names the package that
# moved.
#
# **When the comparison passes it exports `SNORA_CI_FONTS_EXTRA=1` into `$GITHUB_ENV`** (if that is set; on a runner it is). The
# variable means "this job's fonts were verified to be CI's set": `text_input.rs` asserts its Japanese row only where it is set. It is
# set here and nowhere else, so it can only be set in a job whose installed font packages equal `packages.txt` (RFC-155 Unit 1
# review, C-1). A job that fails the comparison exits before it, and the later steps never see the variable.
#
#   scripts/check-ci-fonts-premise.sh        (on the runner: reads `dpkg-query`)
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
WANT="$HERE/ci-fonts/packages.txt"

if [ "$#" -ne 0 ]; then
  echo "usage: scripts/check-ci-fonts-premise.sh   (no arguments)" >&2
  exit 2
fi
command -v dpkg-query > /dev/null 2>&1 || { echo "check-ci-fonts-premise: dpkg-query is not on this machine; this step is for the Ubuntu runner" >&2; exit 2; }
# `fonts-*` is every font package; fontconfig-config is where the runner's fonts.conf comes from. Only **installed** packages
# count, and the filtering is done here, not with a dpkg-query pattern: asked with a pattern, dpkg-query also lists packages it
# merely knows of (another package recommends or suggests them), with no version.
have=$(dpkg-query -W -f '${db:Status-Status} ${Package} ${Version}\n' |
  awk '$1 == "installed" && ($2 ~ /^fonts-/ || $2 == "fontconfig-config") { print $2, $3 }' | LC_ALL=C sort)
want=$(LC_ALL=C sort "$WANT")

if [ "$have" = "$want" ]; then
  echo "check-ci-fonts-premise: the fonts on this machine are the ones scripts/ci-fonts copied ($(echo "$want" | wc -l) packages)"
  if [ -n "${GITHUB_ENV:-}" ]; then
    echo "SNORA_CI_FONTS_EXTRA=1" >> "$GITHUB_ENV"
  fi
  exit 0
fi

echo "check-ci-fonts-premise: the runner's fonts changed; regenerate scripts/ci-fonts (see scripts/ci-fonts.sh and scripts/ci-fonts/README.md)." >&2
echo "  '<' is what scripts/ci-fonts/packages.txt says, '>' is what this machine has:" >&2
diff <(echo "$want") <(echo "$have") | grep '^[<>]' | sed 's/^/  /' >&2 || true
exit 1
