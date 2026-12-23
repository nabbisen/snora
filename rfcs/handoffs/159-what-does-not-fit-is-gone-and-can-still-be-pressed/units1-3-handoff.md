# Developer handoff — RFC-159 Units 1 to 3: a dialog, a side bar and an inline menu scroll what does not fit

**Governing RFC.** [RFC-159](../../accepted/159-what-does-not-fit-is-gone-and-can-still-be-pressed.md), with "Amended after Unit 0".
**Scheduled.** 0.76, which is not cut without these units (ROADMAP, "Now").
**You can start now.** Send each unit when it is ready; do not wait for the next one. Unit 3 is built and reviewed, and **lands only after RFC-158's Unit 1**.
**Start from** Unit 0's prototype (`ee6191d`), and read its review result first: `.git-exclude/reviewed/rfc159-unit0/review-result.md`.

## Unit 1: the dialog

- R-1 as prototyped: one mechanism, shared with the sheet. No strip of dim above or below a dialog that scrolls.
- What fits, and a dialog that already scrolls or fills the height, keep their pixels. Keep Unit 0's comparison as a test for one of each.
- **Tests, each shown failing on today's code first:** the "Delete these files?" dialog at 200 % (each button is whole when Tab reaches it, and nothing unseen is a Tab stop); the ring whole
  at the top and at the bottom edge; Page Up, Page Down, Home and End; an outside click still closes it; the wheel over the dim does nothing.

## Unit 2: the side bar, and a menu drawn inline

- R-2 as prototyped, in every `SideBarLabels` form. It answers the page keys only while focus is inside it.
- **The active item is in view when the bar first appears, and when the active item changes,** also when a shortcut or the application changed it. At no other time: a rebuild with the
  same active item leaves a bar that the reader scrolled where it is.
- **`render_menu` drawn inline (a context menu) scrolls its items** in the same way. The header's dropdown already does, and does not change.
- Tests, each failing first: the last of 10 items at 100 %; the active item, both cases, and the scrolled bar that stays; F6 and focus after a press **on a bar that scrolls**; the wheel over
  the bar; a context menu of 40 items near the bottom of the window.

## Unit 3: the last defense, and the sweep

- R-3 as prototyped, with the bound at 1 px. Focus is let go as for a disabled control, **including `let_go`**, so that focus does not come back by id.
- **Not only `Control`:** name every snora widget that takes focus and is not one (the text input is one), and give each the same rule, or say why it cannot happen there.
- **A debug build says it once per control,** naming it by its id or its text. Show that a trial layout, in which a control is briefly 0 px, does not set it off.
- **The examples keep every Tab stop** (added 2026-12-24). In Unit 0, R-3 took 1 to 5 stops from the workbench, sheet and toast examples in a narrow window or with large text. People copy the examples, so
  their own rows wrap (`Row::wrap`), and a test draws each at 480 × 640 and 200 % with no control of no size. At 100 % in their own windows they do not change.
- R-4: the size sweep draws Unit 0's crowded scenes. Shown failing on today's code first.
- A trap for these tests: iced's `column!` and `row!` **drop** a child whose fixed size is exactly 0. Squeeze with a small size, or with a parent that has no room.

## In every unit

- Unit 0's five failing tests are ruled in the review result. Change no other expectation without asking.
- Run the drawn tests of the unit on wgpu too (one thread); Unit 0 did not.
- `scrolling_layer` and `ScrollKeys` say "Not for applications". A CHANGELOG entry under `[Unreleased]`, in the reader's words. The migration guide and the accessibility guide are the architect's.
- No new API for applications and no setting. No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`.
- **No push before the review.**

Send to `.git-exclude/review-request/rfc159-unit1/README.md`, `rfc159-unit2/README.md` and `rfc159-unit3/README.md`.
