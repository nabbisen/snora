# Developer handoff — RFC-165 Unit 1: the two menu slots take the message that closes them

**Governing RFC.** [RFC-165](../../accepted/165-a-context-menu-closes-only-if-the-application-remembers.md), "The revised proposal", G-1 and G-2, accepted by the owner 2026-12-29; G-3 and G-4, "Amended at Unit 1's gate", 2026-12-30.
**Scheduled.** 0.79 (ROADMAP, "Now").
**You can go on now.** Send this unit for review before it lands.

## The gate: passed, 2026-12-30

You measured it and stopped, as asked. **P1 is the rule** (RFC-165, G-3), and one more rule came out of the review (G-4). Go on.

## What lands

- **G-1.** `AppLayout::context_menu(menu, on_close)` and `AppLayout::header_menu(menu, on_close)`. The two public fields hold both parts. **No new public type,** unless you find that the field cannot be read without one: then propose it.
  - A press outside publishes `on_close`. So does Escape, or `escape.menu` where that is set, as today.
  - The page is covered while a slot is filled: pointer, keyboard, hover and wheel. It is what `on_close_menus` does today, and the same code does it.
  - **With both slots filled,** the context menu is the upper one. A press outside it publishes its message only, and `header_menu` is covered by it for the pointer **and** the keyboard.
- **G-3.** While a slot is filled, the page's cover for open lists is off, as under a dialog. **With both slots filled,** the same holds for a list open in the header's slot.
- **G-4.** Each slot's layer has a cover for the lists inside it, as the dialog's layer has: `beneath_menus(None, None)`. The review's patch shows it on the two layers, and `render_menu` in a slot behaves as before with it.
- **A defect of 0.78, in a commit of its own, first.** A header menu is open and focus is on its **trigger**. A dialog opens and closes, and focus is nowhere. On one of the menu's items it comes back. It should come back to the trigger too. G-3 would bring the same loss to the slots. If the repair needs more than the cover's own state, report it and leave it out.
- **G-2.** `on_close_menus` is `#[deprecated(since = "0.79.0")]`, the field and the setter, and its note says that it is removed in 0.82.0 and what to do instead. **Until then it does for an open list in the page what it does today** (RFC-164 F-5). It has no more to do with the two slots.
- **The engine's own code, the examples and the book's compiled snippets** use none of it when you are done, except the tests that hold the deprecated behaviour.

## Tests, each shown failing with its rule taken out

- The four readers of Unit 0 (pointer, touch, keyboard only, a toast above), for each slot, with `render_menu` and with content of the application's own.
- A dialog over each slot: the dialog's message, and the menu stays.
- Both slots filled: one message for each press and each Escape, the upper menu's first; Tab does not reach the lower one.
- `escape.menu` set: published for Escape, and `on_close` for a press.
- Focus: a page control that had it gets it back when the slot is emptied.
- G-3: a header's dropdown, and a select, open beneath each slot. The frame equals the one with that list closed; the arrows and Tab stay in the slot; when the slot is emptied the list is drawn and focus is where it was, on an item and on the trigger.
- G-4: a select open in each slot. A press on the slot's own control, on the page, and Escape each close the list only. The next Escape and the next press outside publish `on_close`. **Escape also with `escape.menu` set:** the list still goes first (not measured in the review).
- `on_close_menus` alone, with a header's dropdown and a select: unchanged.
- Opening and closing a slot keeps the page's state.

Read frames, not only `targets()`, where something is covered.

On wgpu, put them in an existing target. "Rendered tests on wgpu" is at 19 minutes since the split of 2026-12-29.

## Text

CHANGELOG: "Fixed" for the trigger's focus and for G-4; "Changed", with the one-line change that a reader makes, before and after; and "Deprecated". Rustdoc of the setters and the fields. **List the lines of the book that change:** your list in Unit 0, §8, is the base. Derive it again on `main`: the pages changed on 2026-12-30. The book and the migration guide are the architect's.

## Not to do

- No setting. No change to `escape.menu`, nor to a dialog's `on_close_modals`.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc165-unit1/README.md`, with `evidence/`.
