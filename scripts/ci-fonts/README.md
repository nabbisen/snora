# scripts/ci-fonts/

CI's fonts, as text: what [`scripts/ci-fonts.sh`](../ci-fonts.sh) copies and what
[`scripts/check-ci-fonts-premise.sh`](../check-ci-fonts-premise.sh) checks the runner still has. **No font is committed**; the
script downloads the packages and checks every file against `files.sha256`.

| File | What it is |
|---|---|
| `packages.txt` | `name version` for each font-related package of the runner image: every installed `fonts-*` and `fontconfig-config`, sorted. The script downloads the seven that put files under `/usr/share/fonts`; the check compares all of them. **One is not the image's own:** `fonts-droid-fallback` (a Japanese face, RFC-155 A-3) is installed on the runner by [`install-ci-fonts.sh`](../install-ci-fonts.sh), because without a face for the script the Japanese row of `text_input.rs` passes on a font's missing-glyph box. |
| `files.sha256` | `sha256sum` of each of the 54 files under the runner's `/usr/share/fonts`, paths relative to `/`. |
| `fonts.conf` | The runner's own `/etc/fonts/fonts.conf`, with one directory placeholder; its header says what was changed. |

They describe the image named in `ci.yaml`'s `runs-on:` (today `ubuntu-26.04`; read from image `20261129.15.1`). The label is
a release, not `ubuntu-latest`, so that the fonts stay these until a commit says otherwise.

## Using it

Before pushing a test that reads text positions or pixels, run it under CI's fonts:

```sh
FONTCONFIG_FILE=$(scripts/ci-fonts.sh target/ci-fonts) \
  cargo test -p snora --all-features --test <your test> -- --test-threads=1
```

The first run downloads about 17 MB; later runs reuse it and only check the hashes. It needs `curl`, `bsdtar` and
`sha256sum`. This is the text layout of the tiny-skia path (`ICED_TEST_BACKEND=tiny-skia`, the default); the wgpu job reads the
same fonts but draws on a GPU.

## `SNORA_CI_FONTS_EXTRA`: "this job's fonts were verified to be CI's set"

`text_input.rs` asserts its Japanese row (that the hint is drawn by a face and not as the missing-glyph box) only where
`SNORA_CI_FONTS_EXTRA` is set; the other scripts it asserts everywhere. On CI, `scripts/check-ci-fonts-premise.sh` exports it into
`$GITHUB_ENV` **only after** the installed font packages equal `packages.txt`; nothing else sets it, so an installer that is changed
cannot leave a job asserting nothing while saying it asserts. **Locally**, running under the copy is the same claim, and you make it
yourself:

```sh
SNORA_CI_FONTS_EXTRA=1 FONTCONFIG_FILE=$(scripts/ci-fonts.sh target/ci-fonts) \
  cargo test -p snora --all-features --test text_input -- --test-threads=1
```

Without it (a plain `cargo test`, or a machine with no Japanese face) the Japanese row only checks that the hint draws *something*.

## When the premise check fails

`ci.yaml`'s "Check the runner's fonts" step fails with "the runner's fonts changed" and the packages that differ. The runner's
fonts are no longer what this directory copied, so a green run under `scripts/ci-fonts.sh` no longer says what CI will do.
Either move back to a runner that has these fonts, or regenerate this directory from the runner you want:

1. Choose the image: change every `runs-on:` in `.github/workflows/ci.yaml` to the new label (a release label, never `latest`).
2. On a runner of that image (a throwaway workflow; say so before pushing a branch), after `scripts/install-ci-fonts.sh` (so that the extra face is in the lists, as it is in every rendered job), print the three things:
   ```sh
   dpkg-query -W -f '${db:Status-Status} ${Package} ${Version}\n' |                           # -> packages.txt
     awk '$1 == "installed" && ($2 ~ /^fonts-/ || $2 == "fontconfig-config") { print $2, $3 }' | LC_ALL=C sort
   (cd / && find usr/share/fonts -type f -exec sha256sum {} +) | LC_ALL=C sort -k2           # -> files.sha256
   cat /etc/fonts/fonts.conf                                                                  # -> fonts.conf
   ```
3. Replace the three files. In `fonts.conf` apply the two edits its header lists (one `<dir>@FONT_DIR@</dir>` for the four
   `<dir>` lines; no `<cachedir>`), and keep the header, with the new package version and image.
4. If the new image has a font package that puts files under `/usr/share/fonts` and `pool_dir` in `scripts/ci-fonts.sh` does not
   know it, add it there (until then the script's hash check fails on the missing files).
5. Run `scripts/ci-fonts.sh` on a new directory. It must print `all N font files match the runner's sha256`.
6. Check that the text layout agrees with the runner's before trusting the copy: print the laid-out width of a few strings at
   several sizes through the test rig (`Rig::text_runs`), once on the runner and once under `FONTCONFIG_FILE`. The 0.68
   measurement used six strings at four sizes, and the 24 lines were identical.

The archive can also drop an old package version (a `404` in `scripts/ci-fonts.sh`, which says so). The remedy is the same.
