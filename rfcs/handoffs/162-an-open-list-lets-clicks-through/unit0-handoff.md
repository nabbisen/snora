# Developer handoff — RFC-162 Unit 0: an open list owns its whole card, measured, with a prototype

**Governing RFC.** [RFC-162](../../accepted/162-an-open-list-lets-clicks-through.md), accepted by the owner 2026-12-27.
**Scheduled.** 0.78 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now.** RFC-163's unit is separate, and the two can run beside each other. Nothing lands from this unit: no push, no commit on `main`.

## 1. First, the question that may stop it: rows as wide as the card (R-1)

**Can every row be as wide as the card, with the card no wider than it is today?** In iced a child that fills makes its column fill, so the plain way gives a card as wide as the window.
- What a click chooses, the highlight and the ring are one rectangle, and it is the row.
- **The card's size and place do not change,** in every case of today's tests: a header menu, a select, both directions, a card at the window's edge, one that opens above, one that scrolls.
- **Text:** 100 % and 200 %, a label longer than the window, Japanese labels, one item, twenty items.
- **The keyboard's walk** (`place`, which the arrows also use) computes the same rows as the overlay is laid out with.
- **If it cannot be done without moving the card or a label, stop and send that.**

## 2. The card keeps its presses (R-2)

The architect tried this on 0.77.0, as a trial and not as the code to land. In `Dropdown` (`menu_anchor.rs`): `mouse_interaction` answers `Idle` where the content answers `None` and the pointer is over the card, and `update` captures a
press, a touch or a wheel turn that the content did not take there. The 660 stray clicks then did nothing, with and without `on_close_menus`, and the pointer and menu tests passed. Check what the trial did not:
- the page shows **no hover and no pointer shape** beneath the card, and a page's tooltip does not open there;
- **a wheel turn** over a card that does not scroll does not scroll the page;
- **touch;** and a press that began on a row and ends on the card's edge;
- a press **outside** the card does what it does today.

## 3. A menu in a layer of its own (R-3)

`render_menu` in `header_menu` or `context_menu` is not in an overlay, and its items hug the start edge too. Take the RFC's table for it, with and without `on_close_menus`, and prototype the same two rules there. Where no card is
drawn, a row is as wide as the widest item. If the application puts it on a surface of its own, say what the press on that surface does.

## 4. A select without `on_close_menus`: measure and report only

What a press outside the open list does today (the page, the list), and what Escape does. Say whether the select's own `on_open_change(false)` could cover the page with no message from the application, and what it would change for one
that has set `on_close_menus`. **Do not build it.** The owner has not ruled on it.

## Not to do

- No setting and no new name for applications.
- The book is not touched in this unit. List the lines that Unit 1 will change, and the tests that state today's widths.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc162-unit0/README.md`, with `evidence/`: the tables, and pictures of a select and a header menu before and after, light and dark, with the highlight on a short label.
