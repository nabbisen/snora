# Developer handoff — `snora::keyboard::traverse` is removed

**Governing RFC.** [RFC-161](../../done/161-the-keyboard-works-only-if-the-application-wires-tab.md). Deprecated in 0.77; its note names 0.80.
**Scheduled.** 0.80 (ROADMAP, "Next"; owner, 2027-01-01).
**You can start now.** It depends on nothing else.

## What goes

`snora::keyboard::traverse`, its `traverse_tests` module, and every `#[allow(deprecated)]` that is there for it.

- **What stays:** `answer_tab`, `focus_zone`, and the operation `sequential_focus` in `snora-interaction`.
- **The words go too,** in rustdoc, comments and the current pages of the book: `tab_keys.rs`, `sequence.rs`, `focus_traversal.rs`, `common/tab_router.rs`, `common/field.rs`. Search after the code compiles. Migration guides, released
  CHANGELOG entries and `rfcs/` are records: leave them. The 0.80 migration guide is the architect's.

## Tests

- **Those whose subject goes:** `traverse_tests`, and the test in `keyboard.rs` of the redraw after a focus task. **Before you remove each, name the test that still fails** when `render`'s own Tab breaks the same rule
  (plain Tab only, no `Ctrl+Tab`; not when a widget took the key; the redraw), and show it failing. If there is none, write it.
- **Those that use it in passing** (`tab_answered.rs`, near line 812): edited and kept, if what they compare still means something. Say which.
- No new test is needed for an absence. The compiler holds it.

## CHANGELOG, under `[Unreleased]`

**Removed**, naming the item, "deprecated in 0.77", and what to do: delete the call if `render` is the whole window; wrap the whole view in `snora::keyboard::answer_tab` if it holds more.

## Done when

- The name appears only in the records above.
- `cargo fmt`, clippy with warnings denied, and the tests of the changed crates pass. Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.
- Nothing drawn changes. The drawn suites pass with no expectation edited.
- `scripts/check-changelog.sh` passes.

Send the review request to `.git-exclude/review-request/removal-0-80/README.md`. Do not push before the review.
