# Developer handoff — RFC-148: the last of the toast relay is removed

**Governing RFC.** [RFC-148](../../done/148-a-toast-holds-only-if-the-application-remembers-to-wire-it.md). Its relay was removed in 0.73
([removal-handoff.md](removal-handoff.md)), and what only the relay used was deprecated then, "removed in 0.76.0".
**Scheduled.** 0.76 (ROADMAP, "Now"; owner, 2026-12-23).
**You can start now.** It depends on nothing else.

## What goes, all in `snora-interaction`

| Item | With it |
|---|---|
| `Control::on_focus_change` | the `focus_change` field, `State::reported_focus`, and the block at the top of `update` that publishes |
| `ToastStack::report` | the `report` field, the `Report` type, the publishing loop, and `State::introduced`, which nothing else reads |
| `ToastReport` | its re-export in `lib.rs`, and every `#[allow(deprecated)]` that was there for it |

- **What stays:** a toast is still held while the pointer or the keyboard is on it. The stack does that itself (`hovered`, `focused`), without
  telling the application.
- **`keeps_place` stays** until 0.78. Do not remove it with these.
- **The words go too:** `lib.rs`'s sentence that names `ToastReport`, and any comment that explains code by these items. Search for them
  after the code compiles, in the crates and in the current pages of the book. Migration guides and released CHANGELOG entries are records: leave them.

## Tests

- **Remove `crates/snora/tests/deprecated_focus_reports.rs`,** whose subject goes.
- **Remove `ToastReport`'s entry** in `interaction_not_for_applications.rs` (`ALLOWED_UNUSED`). It fails by design once the item is gone.
- **Check that the holds are still guarded:** name, in your request, the existing test that fails when a toast under the pointer expires, and
  the one for keyboard focus. Show each failing with the hold taken out. If either is missing, write it: that behavior is the reason this code was near these items.
- No new test is needed for an absence. The compiler holds it.

## CHANGELOG, under `[Unreleased]`

**Removed**, naming the three items, "deprecated in 0.73", and what to do: nothing for an application; a direct user of `snora-interaction` who
needs a control's focus messages is asked to tell us. The 0.76 migration guide is mine.

## Done when

- The three names appear only in migration guides, released CHANGELOG entries, `changelog/` and `rfcs/`.
- `cargo fmt`, clippy with warnings denied, and the tests of `snora-interaction`, `snora-widgets` and `snora` pass. Builds and tests go
  through `.git-exclude/tools/heat-guard.sh`; report duration and peak.
- Nothing drawn changes. The drawn suites pass with no expectation edited.
- `scripts/check-changelog.sh` passes.

Send the review request to `.git-exclude/review-request/rfc148-removal-0-76/README.md`. Do not push before the review.
