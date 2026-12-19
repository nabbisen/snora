#!/usr/bin/env bash
# Installs, on the CI runner, the font packages that `scripts/ci-fonts/packages.txt` lists and the runner image does not carry,
# at the versions it lists (RFC-155 A-3: a Japanese face, so that the script's row of `text_input` draws the script and not a
# font's missing-glyph box). Run in every rendered job, before `scripts/check-ci-fonts-premise.sh`.
#
#   scripts/install-ci-fonts.sh            installs what is missing (needs sudo and apt: the Ubuntu runner)
#   scripts/install-ci-fonts.sh --list     prints what it would install, one `name=version` per line, and installs nothing
#
# It sets nothing for the tests. `SNORA_CI_FONTS_EXTRA=1` ("this job's fonts were verified to be CI's set") is exported by
# `scripts/check-ci-fonts-premise.sh`, after it has compared the installed font packages with the list and found them equal, so
# that an installer that is changed cannot leave a job asserting nothing while saying it asserts (RFC-155 Unit 1 review, C-1).
#
# A version the archive no longer has fails the install, and so the job: the runner's fonts are then not the copy's, which is what
# `scripts/ci-fonts/README.md` says to regenerate.
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
LIST="$HERE/ci-fonts/packages.txt"

mode=install
case "${1:-}" in
  "") ;;
  --list) mode=list ;;
  *) echo "usage: scripts/install-ci-fonts.sh [--list]" >&2; exit 2 ;;
esac
command -v dpkg-query > /dev/null 2>&1 || { echo "install-ci-fonts: dpkg-query is not on this machine; this is for the Ubuntu runner" >&2; exit 2; }

missing=()
while read -r name version; do
  [ -n "$name" ] || continue
  status=$(dpkg-query -W -f '${db:Status-Status}' "$name" 2> /dev/null || true)
  [ "$status" = installed ] || missing+=("$name=$version")
done < "$LIST"

if [ "$mode" = list ]; then
  if [ "${#missing[@]}" -gt 0 ]; then printf '%s\n' "${missing[@]}"; fi
  exit 0
fi
if [ "${#missing[@]}" -gt 0 ]; then
  echo "install-ci-fonts: installing ${missing[*]}"
  sudo apt-get update -qq
  # No recommended packages: the check that follows compares the installed font packages with the list, exactly.
  sudo apt-get install -y --no-install-recommends "${missing[@]}"
fi
