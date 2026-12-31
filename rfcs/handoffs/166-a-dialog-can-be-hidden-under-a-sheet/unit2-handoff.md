# Developer handoff — RFC-166 Unit 2: a dialog and a sheet say in their call how they close

**Governing RFC.** [RFC-166](../../accepted/166-a-dialog-can-be-hidden-under-a-sheet.md), R-3 and R-4, accepted by the owner 2026-12-31.
**Scheduled.** 0.79 (ROADMAP, "Now"). **0.79 waits for it.**
**You can start now:** Unit 1 is on `main` since 2027-01-01. Send this unit for review before it lands.

## What lands

- **R-3.** `AppLayout::dialog(dialog, closes)` and `AppLayout::sheet(sheet, closes)`, with `Closes<Message>` as the RFC writes it: `OutsideOrEscape(Message)`, `EscapeOnly(Message)`, `FromInside`. The two public fields hold both parts, as the menu slots' fields do.
  - `Closes` has no `Default`, and there is no second setter without it: **the choice is always written.**
  - **The upper one answers alone.** Where it does nothing, nothing happens: Escape and a press outside a `FromInside` dialog do not reach the sheet beneath, whatever the sheet says.
  - A list open inside the dialog or the sheet closes first, as today.
- **R-4.** `AppLayout::on_close_modals`, `AppLayout::escape` and `Escape` are removed: field, setter, type and re-exports. **Not deprecated.**
  - `on_close_menus` stays, deprecated, and does for a list in the page what it does today, for a press and for Escape.
  - With `escape.menu` gone, Escape in a menu slot publishes the slot's message, and Escape on a list in the page publishes `on_close_menus` or the list's own message.
- **The examples and the book's compiled snippets** move to it in the same commit, so that every commit compiles. Each example uses the name that is right for what it asks, not the first one in the list. **At least one shows a question asked over a sheet,** with the
  sheet still there after "Keep editing".
- **The workbench's own words** give layer numbers that were wrong already (`examples/workbench/src/main.rs`, "layer 4" to "layer 7"). Say the order in words, with no numbers.

## Tests, each shown failing with its rule taken out

- The three names, for a dialog and for a sheet: a press outside, Escape, and a control inside. One message each, or none.
- **Both open: all nine pairs of names.** Only the upper one's message is published, and never the lower one's.
- Escape twice, where the application answers the first: the dialog's message, then the sheet's.
- A press outside where nothing answers is still kept from the page: pointer and wheel.
- A toast above, and a select open inside, with each name.
- `Closes` changed while the overlay is open (a dialog that must be answered while it saves): focus and scroll stay.
- The tests that held `escape` and `on_close_modals`: list each, and say whether it moved, or went, and what holds its claim now.

## Text

CHANGELOG, "Changed" and "Removed", with the edit that a reader makes, before and after. Rustdoc on `Closes`, saying **when to choose each name.** List the lines of the book that change; the book and the migration guide are the architect's.

## Not to do

- No setting, and no conversion from a bare message into `Closes`: it would bring the forgotten line back.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc166-unit2/README.md`, with `evidence/`.
