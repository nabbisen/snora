# Developer handoff — RFC-164 Unit 1: a list that is left asks to be closed

**Governing RFC.** [RFC-164](../../accepted/164-an-open-menu-closes-only-if-the-application-remembers.md), "The final rule", F-1 to F-5, accepted by the owner 2026-12-28.
**Scheduled.** 0.78 if it is ready. It does not hold the cut (ROADMAP, "Now").
**Start when RFC-162's Unit 1 has landed,** on that `main`. Both change `menu_anchor.rs`. Send this unit for review before it lands.

## Two things the prototype does that must not be built

Measured on `09d9352c` with `.git-exclude/reviewed/rfc164-unit0/zz_toast.rs`:

| A press on a toast's × | nothing open | prototype, `on_close_menus` set | prototype, not set |
|---|---|---|---|
| header menu open | the toast's | the toast's | **the menu asks, and the toast stays** |
| select open | the toast's | the toast's | **the list asks, and the toast stays** |
| select open in a dialog | the toast's | **the list asks** | **the list asks** |

1. **The list's overlay is offered every event first, so it takes what belongs to a layer above the page.** Ask from where today's cover answers, beneath the toasts. For a select in a dialog or a sheet, that is the modal's own layer and its dim. If the overlay must be the one, it has to know what is above it: say how.
2. **The switch by environment variable, and "once" (P2, D2),** go. The message can be said twice.

## What lands

- **F-1, F-3: the select** asks with `on_open_change(false)`. **A commit of its own, first.** It has no new name.
- **F-2, for both kinds.** An ask **by Escape counts as one by a press.** After an unanswered ask the page is as live as today, for the pointer and the keyboard, and Escape still asks. It ends when that list closes.
- **F-4: `MenuAction::MenuCloseRequested(MenuId)`.** The enum stays exhaustive, and its documentation says so and why.
  - Documentation of the variant: *the reader left the open menu, by a press outside it or by Escape. The application decides: close it. It can arrive more than once. It is not sent where `on_close_menus` is set, nor for Escape where `escape.menu` is.*
  - **`render_menu` in a layer asks as well,** while it is open. If the layer cannot carry the message, stop there and say so. Do not build a second way.
- **F-5:** where the application has set a message, the same messages and the same count as today.
- **No public name besides the variant,** and no setting.

## Tests, each shown failing with its rule taken out

- **The four applications of Unit 0,** each by press, touch, Escape and title, both kinds of list and the layer menu.
- **The reader who has only the keyboard:** the application ignores the ask; after one Escape, Tab reaches the page's controls.
- **A toast over each open list,** by pointer and by keyboard: its × is pressed and the list stays open. In a dialog and in a sheet too.
- **Two Escapes in one batch, an Escape and a press in one batch:** a toggling application ends with its menu closed.
- **An application that answers later,** by a `Task`: the list closes when the answer comes, and the page is live between. Say what the reader sees.
- **In a dialog and a sheet:** a press on the dim closes the list, the next one the modal, with and without `on_close_menus`.
- **Two lists open at once:** each asks; when only one answers, the page is live.
- **Tab under the new cover,** and content of the application's own in `header_menu` and `context_menu`: as today.

## The 36 tests that went red

For each, put `on_close_menus` in the same scene on `main`:
- **red there in the same way:** the test states the old rule for a list without a message. Change it, and say so;
- **green there:** a defect of this unit. Fix the unit, not the test.

Give the table. I doubt most `a_menu_title_renamed_by_its_own_press_keeps_focus`, the sweep that no longer finds the select's card, and `pressed_ring`'s missing target.

## Text

- CHANGELOG: "Added" the variant, with its one line of code. "Changed": how a list closes, with the three losses and the gain in a dialog, as the RFC names them.
- The examples and book snippets that stop compiling get the arm. `header_menu` shows the new way, with no `on_close_menus`. The others keep theirs.
- The book and the migration guide are the architect's. Your list of lines from Unit 0 is enough.

## Not to do

- No switching from menu to menu with one press: the RFC names it as left out.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc164-unit1/README.md`, with `evidence/`.
