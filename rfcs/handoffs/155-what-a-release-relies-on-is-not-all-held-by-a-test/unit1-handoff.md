# Developer handoff: RFC-155 Unit 1, the four test defects

**Governing RFC.** [RFC-155](../../accepted/155-what-a-release-relies-on-is-not-all-held-by-a-test.md), amendments A-2 to A-4.
**Unit 0's request A and its review** (`.git-exclude/review-request/rfc155-unit0-a/` and `.git-exclude/reviewed/rfc155-unit0-a/review-result.md`)
are the measurement this builds on. Where this handoff and the review differ, this handoff wins.

**Status.** Inherited from RFC-155 (accepted 2026-12-19).

**Scheduled.** During 0.74 and 0.75. **You can start now.**
- It gates no release, and the 0.74 cut does not wait for it.
- It changes tests, `scripts/ci-fonts/` and nothing in a crate's `src/`. So it lands before or after the 0.74 tag, whichever comes
  first, with no version of its own.
- It does not overlap RFC-153 Unit 1's files; neither rebases on the other except through `main`.

Work in a worktree of your own, based on `origin/main`, with its own target directory. Every build and test goes through
`.git-exclude/tools/heat-guard.sh`.

## What to build

### 1. The blank-run rule, in all three callers of `read_run` (A-2, as ruled)

The callers: `text_sweep.rs:470` (panics today), `common/sweep.rs:1144` (skips), `nontext_sweep.rs:1408` (skips).

- **A run read blank and not declared fails,** in all three, with one message naming preset, scene and run.
- **A scene that declares a `Kind::Gap` also lists the mark drawn over it:**
  - a `Glyph` run whose box overlaps the gap's box;
  - that mark's run is read non-blank.

  So a gap whose mark is gone, or drawn blank, fails. A gap's box holding ink is its design (its doc, `sweep.rs:95-108`); do not test
  the gap for blankness.
- **No "declared empty" kind is added.** Nothing needs one today.
- **One rule, one place:** a function in `common/` that all three callers use, not three copies.

**Failing first**, each shown, then restored by `cp` from a named backup with `sha256sum -c`:
- a label drawn in its own fill color (the first half);
- `SLASH` removed from the removable-chip runs;
- the slash drawn in the chip's fill (the second half).

### 2. The Japanese face in CI's font set (A-3)

- **fonts-droid-fallback**, from `pool/main`, added through `scripts/ci-fonts.sh`, with its files in `scripts/ci-fonts/files.sha256`.
  Name the package's version in the commit message.
- **Shown in both font sets** (this machine's and CI's):
  - U+0378, the reference character, stays unmapped;
  - the Japanese row's likeness to it is below the threshold under CI's set (it is 1.000 today);
  - only that row's frames move (Unit 0 found 8). List them.
- Fonts are read only through `FONTCONFIG_FILE`; nothing goes into system or user font folders.

### 3. One deadline helper (A-4, as ruled)

- **One helper in `crates/snora/tests/common/`**: your sliced deadline, which does not count a pause. Its doc says why in one paragraph,
  naming the heat guard's SIGSTOP and CI's runners as the two places time can stop.
- **Used by all four files:**
  - `bad_numbers_tokens.rs` (30 s);
  - `bad_numbers_internal.rs` (30 s);
  - `bad_numbers.rs` (60 s; its child's lines arrive on a channel, `:504`, so the same helper);
  - `system_appearance_portal.rs`: the bus start loop (`:347`, 10 s), the deadline at `:392` (10 s), the line wait at `:467` (20 s).
  The bus loop needs a polling form of the same helper, not a second helper.
- **The constants do not change.**
- **The assertion messages** say "timed out after N s of running time", not "poisons its lock".

**Failing first**, for each of the four files:
- a planted hang still fails at its constant;
- a planted 60 s pause passes.

### 4. The fourth defect (`every_color_channel_that_is_not_a_color_draws`, RFC-155 finding 4)

Unit 0 showed it is defect 3: 8 of 8 unplanted failures had a guard pause of 30 s or more inside the test. Item 3 is its fix, and needs
nothing more. **Show it:** a run of `every_color_channel_that_is_not_a_color_draws` with a pause of 30 s or more inside it, which failed
before, now passes. If it fails again with no pause inside, report it; do not fix it in this unit.

## Never touch the owner's settings

`system_appearance_portal.rs` starts a private `dbus-daemon`: an empty environment, a config of its own with no service directory, stopped
by its pid. That is allowed. **Nothing on this machine's session bus (the account's bus), dconf, portals or settings is read or written.**
Show the confinement once in the request (the bus address the test used, and that it is not `$DBUS_SESSION_BUS_ADDRESS`).

## Checks before sending

- `cargo fmt --check`; clippy on `snora`'s tests with all features and `-D warnings`.
- The changed test files on tiny-skia, and on wgpu one thread at a time under `flock`, all features.
- The sweeps under CI's fonts with the new face.
- `scripts/rendered-targets.sh check`.
- Report each run's duration, time paused and peak.

## Send

`.git-exclude/review-request/rfc155-unit1/README.md`, with `evidence/`. Land only after the review, by the 2026-11-18 authorization.
**Then Unit 2** (`unit2-handoff.md`), which may be built while this one is under review.
