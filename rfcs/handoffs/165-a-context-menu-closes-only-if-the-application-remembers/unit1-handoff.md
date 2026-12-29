# Developer handoff — RFC-165 Unit 1: the two menu slots take the message that closes them

**Governing RFC.** [RFC-165](../../accepted/165-a-context-menu-closes-only-if-the-application-remembers.md), "The revised proposal", G-1 and G-2, accepted by the owner 2026-12-29.
**Scheduled.** 0.79 (ROADMAP, "Now").
**You can start now. Land nothing before 0.78.0 is on crates.io.** Send this unit for review before it lands.

## Measure first, on today's `main`

**A header's dropdown (`app_header`) open in the page, and then a context menu, together.** Unit 0 measured them with nothing set. Measure with the context menu's layer covering the page, as `on_close_menus` makes it today: which of the two takes the arrows, Escape, a press on the page, and a press on an item of either.
The rule to meet is Law 1's: **the upper one is the context menu, and it goes first.** If the dropdown's overlay is drawn or answers above it, stop there and report before you build.

## What lands

- **G-1.** `AppLayout::context_menu(menu, on_close)` and `AppLayout::header_menu(menu, on_close)`. The two public fields hold both parts. **No new public type,** unless you find that the field cannot be read without one: then propose it.
  - A press outside publishes `on_close`. So does Escape, or `escape.menu` where that is set, as today.
  - The page is covered while a slot is filled: pointer, keyboard, hover and wheel. It is what `on_close_menus` does today, and the same code does it.
  - **With both slots filled,** the context menu is the upper one. A press outside it publishes its message only, and `header_menu` is covered by it for the pointer **and** the keyboard.
- **G-2.** `on_close_menus` is `#[deprecated(since = "0.79.0")]`, the field and the setter, and its note says that it is removed in 0.82.0 and what to do instead. **Until then it does for an open list in the page what it does today** (RFC-164 F-5). It has no more to do with the two slots.
- **The engine's own code, the examples and the book's compiled snippets** use none of it when you are done, except the tests that hold the deprecated behaviour.

## Tests, each shown failing with its rule taken out

- The four readers of Unit 0 (pointer, touch, keyboard only, a toast above), for each slot, with `render_menu` and with content of the application's own.
- A dialog over each slot: the dialog's message, and the menu stays.
- Both slots filled: one message for each press and each Escape, the upper menu's first; Tab does not reach the lower one.
- `escape.menu` set: published for Escape, and `on_close` for a press.
- Focus: a page control that had it gets it back when the slot is emptied.
- `on_close_menus` alone, with a header's dropdown and a select: unchanged.
- Opening and closing a slot keeps the page's state.

Read frames, not only `targets()`, where something is covered.

## Text

CHANGELOG: "Changed", with the one-line change that a reader makes, before and after; and "Deprecated". Rustdoc of the setters and the fields. **List the lines of the book that change:** your list in Unit 0, §8, is the base. The book and the migration guide are the architect's.

## Not to do

- No setting. No change to `escape.menu`, nor to a dialog's `on_close_modals`.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc165-unit1/README.md`, with `evidence/`.
