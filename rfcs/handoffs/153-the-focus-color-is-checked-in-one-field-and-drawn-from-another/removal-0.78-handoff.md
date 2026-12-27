# Developer handoff — what 0.75 deprecated is removed

**Governing RFCs.** [RFC-153](../../done/153-the-focus-color-is-checked-in-one-field-and-drawn-from-another.md) (P-1, P-3) and
[RFC-157](../../done/157-two-faults-in-how-a-control-keeps-its-focus.md) (Q-2). Both name 0.78.
**Scheduled.** 0.78 (ROADMAP, "Now"; owner, 2026-12-27).
**You can start now.** It depends on nothing else.

## What goes

| Item | Crate | With it |
|---|---|---|
| `FocusTokens::ring_color` | `snora-design` | the line in `presets.rs` that fills it, and every `#[allow(deprecated)]` that is there for it |
| `FocusTokens::new` | `snora-design` | its test in `focus/tests.rs` |
| `keeps_place` | `snora-interaction` | its re-export in `lib.rs`, and whatever only it uses (`Place::of`, if nothing else does) |

- **What stays:** `FocusTokens` keeps `ring_width` and `ring_offset`. **It does not become `#[non_exhaustive]`** (RFC-153, V-3).
  `Places` and `ItemPlace::keep` are the one way a bar's item keeps its place.
- **The words go too,** in rustdoc, comments and the current pages of the book (`docs/src/design/tokens.md` names `ring_color` twice). Search after the code
  compiles. Migration guides, released CHANGELOG entries and `rfcs/` are records: leave them. **`api-freeze-review.md` and the 0.78 migration guide are the architect's.**

## Tests

- **Those whose subject goes:** `the_deprecated_keeps_place_gives_the_place_the_new_way_gives` (`places.rs`), and the two in `focus/tests.rs`. Before removing the first, name the test that
  still fails when `ItemPlace::keep` gives a wrong place, and show it failing. If there is none, write it.
- **Those that name an item in passing,** edited and kept: `snora-design/src/tests.rs` (near line 995), `token_literals.rs`, `bad_numbers_tokens.rs` (the list, `NEVER_READ` and its scan), and `keeps_place`'s entry in
  `interaction_not_for_applications.rs`.
- **The frozen list of `snora-design`'s public items** (P11, `book_figures.rs`) loses exactly these two. This is the change that D-3 and D-4 were reopened for at 0.75.
- No new test is needed for an absence. The compiler holds it.

## CHANGELOG, under `[Unreleased]`

**Removed**, naming the three items, "deprecated in 0.75", and what to do: set `palette.focus`; copy a preset's `focus` and set its fields; `Places` for a direct user of `snora-interaction`.

## Done when

- The three names appear only in the records above. (`ring_color` as a local variable's name in `iced_style_bridge.rs` is not the field.)
- `cargo fmt`, clippy with warnings denied, and the tests of the changed crates pass. Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.
- Nothing drawn changes. The drawn suites pass with no expectation edited.
- `scripts/check-changelog.sh` passes.

Send the review request to `.git-exclude/review-request/removal-0-78/README.md`. Do not push before the review.
