#!/usr/bin/env bash
# Recreate CI's fonts under a directory, with no root, so that a test that reads text positions or pixels can be run on the
# text layout CI will give it (0.68 coverage work, the four red `main` runs of one cause: a read that passed on this
# machine's fonts and failed on the runner's).
#
#   scripts/ci-fonts.sh <directory>     prints the path of the fontconfig file to use; then
#   FONTCONFIG_FILE=<that path> cargo test ...
#
# What it does, and checks:
#   1. downloads the font packages named in scripts/ci-fonts/packages.txt (at those versions) from archive.ubuntu.com,
#      into <directory>/debs, and unpacks them under <directory>/root (bsdtar; no dpkg and no root);
#   2. checks every file against scripts/ci-fonts/files.sha256 (the runner's own), and that there is no other font file:
#      any difference stops the script;
#   3. writes <directory>/fonts.conf from scripts/ci-fonts/fonts.conf (the runner's, as text), filling in one directory.
# The renderer's font loader honours FONTCONFIG_FILE (fontdb's `fontconfig` feature, on in iced's default features), so
# nothing else is needed: no mount, no container. It covers the text layout of the tiny-skia path only; the wgpu job reads the
# same fonts but draws on a GPU.
#
# It is a copy of what the runner has *now*. `.github/workflows/ci.yaml` pins the runner (`ubuntu-26.04`) so that the copy
# stays true, and its "Check the runner's fonts" step (scripts/check-ci-fonts-premise.sh) fails when it is not. To move to
# another image: scripts/ci-fonts/README.md.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
DATA="$HERE/ci-fonts"
REGENERATE="regenerate scripts/ci-fonts (see scripts/ci-fonts/README.md)"

if [ "$#" -ne 1 ] || [ -z "$1" ]; then
  echo "usage: scripts/ci-fonts.sh <directory>   (created if missing; printed: the FONTCONFIG_FILE to use)" >&2
  exit 2
fi
mkdir -p "$1/debs" "$1/root"
OUT=$(cd "$1" && pwd)
# The directory goes into an XML file: refuse a path that would need escaping, rather than write a broken config.
case "$OUT" in
  *[!A-Za-z0-9_./+-]*) echo "ci-fonts: '$OUT' has a character this script does not put in XML; use a plainer path" >&2; exit 2 ;;
esac
for tool in curl bsdtar sha256sum; do
  command -v "$tool" > /dev/null 2>&1 || { echo "ci-fonts: '$tool' is needed and is not on PATH" >&2; exit 2; }
done

# binary package -> the source directory of the Ubuntu pool it lives in. A package in packages.txt that is not here is not
# a font file (fontconfig-config is the config, kept as text; fonts-ubuntu-console is a console font, not under /usr/share/fonts).
pool_dir() {
  case "$1" in
    fonts-dejavu-core | fonts-dejavu-extra | fonts-dejavu-mono) echo fonts-dejavu ;;
    fonts-lato | fonts-liberation | fonts-noto-color-emoji) echo "$1" ;;
    fonts-droid-fallback) echo fonts-android ;;
    *) return 1 ;;
  esac
}

POOL=http://archive.ubuntu.com/ubuntu/pool/main/f
while read -r name version; do
  src=$(pool_dir "$name") || continue
  file="${name}_${version#*:}_all.deb" # the pool's file name leaves out an epoch ("1:2.1.5-3" -> "2.1.5-3")
  if [ ! -s "$OUT/debs/$file" ]; then
    if ! curl -fsSL --max-time 180 -o "$OUT/debs/$file" "$POOL/$src/$file"; then
      rm -f "$OUT/debs/$file"
      echo "ci-fonts: could not download $POOL/$src/$file. Either the archive is unreachable, or it has dropped that version" >&2
      echo "  (a 404 above): in that case $REGENERATE" >&2
      exit 1
    fi
  fi
  unpacked="$OUT/debs/unpack-${file%.deb}"
  rm -rf "$unpacked"
  mkdir -p "$unpacked"
  bsdtar -xf "$OUT/debs/$file" -C "$unpacked"
  bsdtar -xf "$unpacked"/data.tar.* -C "$OUT/root"
  rm -rf "$unpacked"
done < "$DATA/packages.txt"

if ! (cd "$OUT/root" && sha256sum -c --quiet "$DATA/files.sha256" > /dev/null 2>&1); then
  echo "ci-fonts: a font file differs from the runner's (sha256 above). The packages are not the ones the runner had: $REGENERATE" >&2
  (cd "$OUT/root" && sha256sum -c "$DATA/files.sha256" 2>&1 | grep -v ': OK$' | head -10) >&2 || true
  exit 1
fi
expected=$(wc -l < "$DATA/files.sha256")
found=$(cd "$OUT/root" && find usr/share/fonts -type f | wc -l)
if [ "$found" -ne "$expected" ]; then
  echo "ci-fonts: $found font files unpacked, the runner had $expected: $REGENERATE" >&2
  exit 1
fi
echo "ci-fonts: all $expected font files match the runner's sha256" >&2

# The runner's fonts.conf, with its one directory placeholder filled.
CONF="$OUT/fonts.conf"
: > "$CONF"
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    *@FONT_DIR@*) line=${line/@FONT_DIR@/"$OUT/root/usr/share/fonts"} ;;
  esac
  printf '%s\n' "$line" >> "$CONF"
done < "$DATA/fonts.conf"
echo "$CONF"
