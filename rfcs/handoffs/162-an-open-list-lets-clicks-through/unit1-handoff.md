# Developer handoff — RFC-162 Unit 1: an open list owns its whole card

**Governing RFC.** [RFC-162](../../accepted/162-an-open-list-lets-clicks-through.md), amended 2026-12-27 (A-1, A-2).
**Scheduled.** 0.78 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now,** from your Unit 0 prototype. The review of that unit is part of this handoff (`.git-exclude/reviewed/rfc162-unit0/review-result.md`). Send this unit for review, with its pictures, before it lands.

## What lands

1. **R-1, rows as wide as the card,** as prototyped: the select, the header menu, and a menu in a layer of its own.
   - `WholeRows` and `StartPinned` live in a **private module of `snora-widgets`**. If the radio group's options already pin their label by something that can be reused, use that and drop `StartPinned`.
   - Name `StartPinned`'s parameter for the side it means. Under RTL the right is the start edge, not the end.
2. **R-2, the card keeps its presses,** as prototyped in `Dropdown`. Nothing is built for a menu in a layer: it has no card, and R-1 closes the rest.
3. **A-1, the highlight.** A menu's item is drawn by the style a select's row has: `unstyled_row` on the engine path, `snora_style::form::row` on the design path. **One function for both kinds of list,** not a copy.
   - **The public `menu_button_style` does not change,** and a menu's title still uses it.
   - The item that has keyboard focus shows its ring, and the pointer's row its highlight. When they are two rows, both are seen. When they are one, the ring still reads against the highlight.
4. **A-2, under RTL a header menu's labels and icons stand at the start edge.**

## Tests

- **Rows:** the card and the labels where they were (LTR in every kind, RTL in the select and the layer), and every row one width. Choose kinds rather than all 144 cases if the time shows. Under RTL, a header menu's labels end at the row's right edge, less its padding.
- **What a click chooses, the highlight and the ring are one rectangle,** read from the frame.
- **The card's edge,** 1 px all round, both directions, with and without `on_close_menus`: no press reaches the page, and none closes the list.
- **Wheel, tooltip, hover and touch over the card,** each with its premise that the probe can see one. **The wheel over a layer menu too.** Name a point by what is under it before and after: "on a row" was beside the item in Unit 0's "before".
- **The arrows' walk and the overlay give the same rows.** Unit 0 only inferred it.
- **One select inside a dialog.**
- **The highlight's text and color:** in the contrast and text sweeps where the select's row is, for all presets and both paths, at rest, under the pointer and pressed.
- Show each new test failing with its rule taken out.

## Text

- CHANGELOG, "Fixed": clicks passed through an open list; under RTL the header menu's labels. "Changed": a menu's row shows a highlight.
- The book is the architect's. Send the lines, as you did.

## Not to do

- Nothing of RFC-164: `on_close_menus` works as it does today.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc162-unit1/README.md`, with `evidence/`: pictures before and after of the select, the header menu and a menu in a layer, both paths, light and dark, LTR and RTL, with the pointer on a short label and focus on another row.
