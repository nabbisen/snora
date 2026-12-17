# Developer handoff: RFC-153 Unit 1, one focus color

**Governing RFC.** [RFC-153](../../accepted/153-the-focus-color-is-checked-in-one-field-and-drawn-from-another.md):
"Proposal" (P-1 to P-3), "The 1.0 register", "Tests", "For the 0.75 migration guide", and the owner's ruling with its
verification (V-1 to V-4).

**Status.** Inherited from RFC-153 (accepted 2026-12-18).

**Scheduled.** 0.75.

**You can start now, in your own worktree. Land only after the 0.74 tag is pushed.** Every deprecation here says
`since = "0.75.0"`, so nothing of it may be in 0.74. The architect says in the review result when the tag is out.

## What to build

1. **The ring is drawn from `palette.focus`.** Every reader of `focus.ring_color` that draws:
   - `snora-widgets` `style.rs` (`ControlGeometry::from_tokens`), which reaches every design control and the text
     input's focused edge;
   - `snora` `control.rs` (`snora::design::control`);
   - and any other reader the compiler lists once the field is deprecated (below). **Find them with the compiler, not
     by search:** `cargo check --workspace --all-targets --all-features --keep-going` with the deprecation in place
     lists every use. Doc tests are not in `check`: run `cargo test --doc` on the changed crates as well.
2. **`FocusTokens::ring_color` is deprecated:** `#[deprecated(since = "0.75.0", note = "Not drawn from 0.75: the ring
   is `palette.focus`. Removed in 0.78.")]`.
   - **The presets keep filling it with `palette.focus`** (`presets.rs:28`) until 0.78 (V-1). A read of it on a preset
     returns the color drawn.
   - snora's own code that must still touch it (the presets, its tests) says `#[allow(deprecated)]` at that place, with
     one line on why.
3. **`FocusTokens::new` is deprecated** in the same commit: `since = "0.75.0"`, note "Copy a preset's `focus` and set
   its fields; the color is `palette.focus`. Removed in 0.78."
   - `presets.rs` builds `FocusTokens` without it.
   - Its doc example becomes the copy and set.
4. **`Palette::check` holds the focus color at 4.5:1:** `FOCUS_FLOOR` 3.0 becomes 4.5.
   - `ThresholdClass::Focus`'s doc says 4.5:1, and why: the floor snora draws the ring to (RFC-114), so what the check
     approves is what is drawn.
   - The draw rule (`readable_text`) does not change.
5. **The docs:**
   - `palette.focus`: "The focus ring's color: drawn, and checked at 4.5:1."
   - `FocusTokens`: the ring's geometry, width and offset. Its "present-day audience" paragraph reads
     `palette.focus` for the color.
   - `Tokens`' page (`tokens.rs:31`): the sentence "`Palette::check` does not cover `focus.ring_color`" goes.
   - The book:
     - `design/tokens.md:57-58` says the focus color is held at 4.5:1;
     - `design/tokens.md:67`: `focus.ring_color` leaves "It does not cover";
     - `contributing/semantic-accessibility.md:138` names `palette.focus` for the color;
     - `examples/book_snippets/src/listings.rs:449`.
   - Each says "from 0.75".
6. **The 1.0 register, in the same commit as step 1:** `docs/src/contributing/api-freeze-review.md`.
   - D-3 and D-4 go to open (⬜), "Reopened at 0.75 (RFC-153)", with the three forbidden changes named: `ring_color` no
     longer drawn, `ThresholdClass::Focus` at 4.5:1, and the 0.78 removal.
   - Also "re-earned at 0.80 at the earliest".
   - **The one count statement at the top** reads "Design gates: two of eight met (D-7, D-8)".
   - This is the covenant's reopening obligation. It goes in the commit that makes the change, not after it.

## Not in this unit

- **The removal at 0.78.** It is a separate change in that minor.
- **`TargetTokens::new` and `Elevation::new`.** Their trigger has not fired.
- **`#[non_exhaustive]` on `FocusTokens`** (V-3: not added).
- **The draw rule's threshold,** and the unstyled path. The latter has no tokens; its ring prefers the theme's text.
- **The migration guide and the CHANGELOG's release section.** They are the architect's at the cut. Write the
  `[Unreleased]` bullets (Deprecated, Changed).

## Tests (each shown able to fail)

Show each failing first: plant the defect or run the test on `main` as it is, keep named backups, restore with `cp`, and
end with `sha256sum -c`. **Never `git checkout` or `git restore` to undo a plant.**

- **T-1, the ring is the color set:** set `palette.focus` to a color unlike the preset's, holding 4.5:1 on
  `background`, and focus a design button. **The ring's pixels are that color**, read by behavior (focus it by Tab), not
  by tree position. It fails on `main` today: the ring is the preset's.
- **T-2, the check and the drawing agree:**
  - a focus color at about 4.0:1 against `background`: `check` reports `focus`, and the drawn ring is not that color;
  - one at about 4.6:1: `check` passes it, and the ring is that color.
  - It fails today on the first half: `check` passes 4.0:1.
  - **Premise inside the test:** the two colors' measured ratios are printed and asserted to sit on the sides of 4.5
    they are meant to.
- **T-3, the text input's focused edge is `palette.focus`,** read as T-1 reads the ring.
- **T-4:** `crates/snora/tests/bad_numbers_tokens.rs`, `NEVER_READ` (line 162), names `palette.focus`. Show it failing
  once step 1 is in, then remove the entry.
- **Still passing, unchanged:** the ring-pinning tests (`every_ring_color_is_what_it_was_before_the_rule_moved` in
  `style.rs`, `every_toast_ring_color_is_what_it_was_before_the_rule_moved` in `toast.rs`), `frozen_surface.rs`, P11's
  `FROZEN` list (a deprecated item stays listed until 0.78), and `Palette::check`'s preset tests. Every preset is at
  5.33:1 or more on its three surfaces (the RFC's table).
- **Readers:** run every test that reads a page or a signature you change, with all features. List them mechanically
  (the lesson of the RFC-152 batch): the source-reading guards (`public_signature_guard`, `frozen_surface`,
  `interaction_not_for_applications`, `book_figures`) and the page readers.
- **CI's fonts and CI's Rustdoc before landing:** the changed drawn tests under `scripts/ci-fonts.sh` /
  `FONTCONFIG_FILE`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`. These are what
  turned `main` red at the last two landings. A new `#[deprecated]` item read in a doc link warns there.

## The owner's machine rules (2026-12-16, `.git-exclude/rules/`)

- **Locally, run only:** `cargo fmt --all --check`, clippy on the changed crates, and the changed crates' tests, plus the
  readers above. CI runs the full matrix after landing.
- **Anything that builds, tests, renders, or works on pictures goes through `.git-exclude/tools/heat-guard.sh
  <command>`.** The guard waits for load and heat, runs at `nice -n 19 ionice -c 3` with 16 jobs, and pauses at 85 °C
  until under 70 °C. **Report each heavy run's duration and peak temperature.**
- **One target directory per working copy.** Remove any extra one you made.
- **No real windows.** Anything drawn comes from the headless renderer.
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **Review request:** `.git-exclude/review-request/rfc153-unit1/README.md`. It lists:
  - every reader the compiler listed and what each now reads;
  - each test's failing-first output;
  - the heavy runs' durations and peaks;
  - the register's two rows and its count statement, as written.
- **Commits:** local, with the noreply identity. Each commit builds on its own.
- **Land on `main` once approved and once the 0.74 tag is out** (the owner's push authority, 2026-11-18). Then watch
  CI by the full SHA. If it goes red, fix forward and record the red run in the review request.
