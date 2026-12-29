# RFC-164 — An open menu closes only if the application remembers to say how

**Status.** Done — shipped v0.78.0. Accepted 2026-12-27 (owner): "Accepted as recommended." Q-1 as suggested: Unit 0 measures, and the final rule comes back to the owner. Unit 0: `rfcs/handoffs/164-an-open-menu-closes-only-if-the-application-remembers/unit0-handoff.md`. Proposed the same day (architect).
**The final rule accepted 2026-12-28 (owner): "Accepted as recommended."** Unit 1: `rfcs/handoffs/164-an-open-menu-closes-only-if-the-application-remembers/unit1-handoff.md`.
**Landed 2026-12-29** (`2a32b862` to `0d418f48`), with the book.
**Amended 2026-12-27 (architect),** by the check against the owner's principles: see A-1.

**Raised.** By RFC-162's Unit 0, which measured what a press outside an open list does.

**Release target.** 0.78 if it is ready, after RFC-162, which changes the same files. **It does not hold the cut.**

---

## The finding

**An open menu or list closes by a press outside it, or by Escape, when the application has set `on_close_menus`. If it has not, most of that is missing, and nothing says so.** Measured on 0.77.0:

| Open, and the reader | select, not set | header menu, not set | either, set |
|---|---|---|---|
| presses a control on the page | the control is pressed, and the list stays open | the control is pressed, and the menu stays open | the list closes, and nothing is pressed |
| presses Escape | it closes | **nothing happens** | it closes |
| presses the title or the trigger | it closes | it is told that the title was pressed | it closes |

- **A keyboard reader cannot leave a header menu by Escape,** which is how menus close everywhere.
- **It is the trap that RFC-148 and RFC-161 took away** for toasts and for Tab: something basic that works only if the application remembers to wire it.
- **The select's own page has to explain it:** "with two selects, map that message to 'close whichever is open'".

## Proposal

> **An open list closes by a press outside it and by Escape, with nothing to wire.**

**R-1. The list says so with the message it already has.** No application needs a new one.
- **A select** publishes `on_open_change(false)`, as it does today for Escape and for its trigger.
- **A header menu** publishes `MenuPressed` with the open menu's id, which is what a press on its title publishes. Every application that lets a title close its menu already answers it.

**R-2. The press goes no further, and the page is covered while the list is open,** exactly as with `on_close_menus` today: no click, no key, no hover, no wheel.

**R-3. `on_close_menus` works as it does today where it is set,** and is what is published then. It stays the way to close a menu that the application draws in `header_menu` or `context_menu`, for which snora has no message of its own.

**A-1. Which message a header menu publishes is open again.** R-1 says `MenuPressed`. The check found two things against it:
- **It would not be true.** Its documentation says "the menu header was pressed", and an application would hear it when nobody pressed the header.
- **It is not safe to send twice.** Applications answer it by toggling, as snora's own guide shows. Measured on 0.77.0, with `MenuPressed` as the close message: two Escapes that arrive before the application has rebuilt publish it twice, and the menu
  is **open** again. A select's `on_open_change(false)` has neither fault: it says what is meant, and saying it twice changes nothing.

Unit 0 compares the ways, and the owner rules. **The aim does not change:** an open list closes by a press outside it and by Escape, with nothing to wire.

## The final rule (accepted by the owner, 2026-12-28)

**It replaces R-1 to R-3.**

**What Unit 0 found** (`.git-exclude/review-request/rfc164-unit0/`): the select can do this with the message it has. A header menu with `MenuPressed` cannot: an application whose title only opens, or that ignores the message, keeps its menu open, and with the page now
covered **its reader is locked in**. So R-1 and R-2 as written are not safe.

> **F-1. A list that is left asks its application to close it.** A press outside it and Escape both ask, once each time, and go no further. **What stands above the page is not "outside":** a toast takes its own press, and the list stays open.
> **F-2. If the list asked, by a press or by Escape, and is still open in the next view, the page is no longer covered,** until that list has closed. Escape goes on asking. So nobody is locked in.
> **F-3. A select asks with `on_open_change(false)`,** as it does today for Escape.
> **F-4. A menu asks with a new `MenuAction::MenuCloseRequested(menu_id)`,** in the header and in a menu of snora's own in a layer (`render_menu`).
> **F-5. Where `on_close_menus` is set, nothing changes:** it is published for a press, and for Escape too, or `escape.menu` if that is set as well. *(Corrected 2026-12-28, below.)*

- **Two corrections by the check against the owner's principles (2026-12-28, architect),** both measured on the prototype, and both making the rule keep what it promised:
  - **F-2 said "if a press asked".** A reader who has only the keyboard asks by Escape, and would have been locked in: the page's controls stayed out of Tab's reach. Now either way of asking counts.
  - **F-1 did not say what a toast does.** In the prototype a press on a toast's × closed the list and left the toast. With `on_close_menus` that press is the toast's (Law 6), and so it is here.
- **Why a new name.** It is true, it says that the application decides, and saying it twice changes nothing. `MenuDismissed`, the prototype's name, says that the menu is gone, and it is not until the application closes it.
- **`MenuAction` stays exhaustive on purpose.** A `match` with no wildcard stops compiling, and that tells its author. The answer is one line, `MenuAction::MenuCloseRequested(_) => state.active_menu = None`. One with a wildcard compiles, and F-2 keeps its reader as free as today.
- **One way to teach.** The menus guide teaches F-4, and an application whose menus are all snora's needs no `on_close_menus`. That stays for menu content of the application's own.

**What an application without `on_close_menus` loses while a list is open.** All of it is what the guide already says of one that has it:
- a press on another menu's title closes the open one, and a second press opens the other (today one press switches);
- *(taken back by F-6: Enter on the menu's own title, and its ring);*
- the page beneath takes no press and does not scroll.

**What everybody gains:** in a dialog or a sheet, a press outside an open select closes the list, and the dialog stays. Today that press closes the dialog. **This holds where `on_close_menus` is set too,** since that message does not reach under a dialog.

**F-5 corrected (2026-12-28, architect, in Unit 1's review).** It said that `escape.menu` alone also silences the list. That is not how it is today, and it would have locked a reader in:
- **Today** `escape.menu` without `on_close_menus` closes a menu in a layer of its own, and does nothing for a header menu or a select. A select asks with its own message for Escape.
- **Measured on Unit 1:** an application that sets it for its context menu hears that message for its select too, and closes no select by it. The list has not asked, so the page stays covered, and a reader with only the keyboard is locked in.
- **So a list asks with its own message for Escape unless `on_close_menus` is set.** One condition for both ways of leaving.

### Added after Unit 1 (accepted by the owner, 2026-12-28: "Accepted as recommended.")

Unit 2: `rfcs/handoffs/164-an-open-menu-closes-only-if-the-application-remembers/unit2-handoff.md`.

> **F-6. The title or trigger of the open list stays in the keyboard's reach.** It keeps its focus and its ring, and Enter on it closes the list. Everything else beneath stays covered. **This holds with `on_close_menus` too.**

- **Why.** Measured with a select and nothing wired: today, opening it by Enter leaves focus and its ring on the select, and Enter closes it again. With F-1 the cover takes both: **nothing in the window is focused and no ring is drawn** until an arrow is pressed. The losses above name this for a menu's title only.
  Most selects have no `on_close_menus`, so it would be the default.
- **It gives back what the losses take from the keyboard,** and it mends the same gap where `on_close_menus` is set, which has been so since 0.59.
- **It is built where the cover hides focus targets.** The trigger of an open list is already marked in the tree, for the arrows. **Tried by the architect the same day** (`.git-exclude/reviewed/rfc164-unit1/f6-trial.patch`), with a select and a header menu, with and without `on_close_menus`, and in a dialog: focus and ring stay, Enter closes, the arrows and Tab go on from there, and focus comes back to the trigger after an item or Escape.
- **F6 still does nothing under an open list.** The trial let it move focus, and that is to be prevented.
- **What it costs.** The trigger is one more stop for Tab while its list is open. When the application opens a list by itself, the first Tab goes to the trigger, and the first item comes next. ↓ still goes to the first item.
- **F-1 to F-5 do not land before it,** so that `main` never has the loss.

> **F-7. A menu in a layer of its own (`render_menu`) does not ask yet.** F-4 said that it does.

- **Why.** Unit 1 found that it needs a mechanism of its own: it is drawn in place, not as an overlay, and the cover does not look for it.
- **Nobody is locked in:** the page stays live under it, as today. What stays is the trap: with neither message set, Escape does nothing.
- **It has its own RFC,** [RFC-165](../accepted/165-a-context-menu-closes-only-if-the-application-remembers.md), for 0.79.

**Not in this RFC:** one press that switches from an open menu to another, with the header left in reach. It would change what `on_close_menus` does as well. *Reopened by:* a consumer that asks, or a reader who is reported to lose a press there.

## What was weighed and not chosen

- **A warning in a debug build.** It leaves the trap in place. RFC-148 and RFC-161 refused the same.
- **Making `on_close_menus` required.** An application with no menu would have to give a message that is never sent.
- **The list's own message always, also where `on_close_menus` is set.** One rule fewer, but an application that closes several things on `CloseMenus` would stop hearing it, and nothing would tell it.

## Units

*Unit 0 is done. Unit 1 builds F-1 to F-5.*

- **Unit 0, measurement and prototype. Any of the first three may change the proposal:**
  1. **An application whose title only opens** (`open = Some(id)`, with no toggle). `MenuPressed` closes nothing there, and the page would now be covered. Can the reader always get out? If not, stop and report.
  2. **An application that leaves the page live on purpose,** a menu opened by hovering for one (the menus guide allows it). What does it lose?
  3. How the engine learns that the open list has a message of its own. The overlay cannot see whether `on_close_menus` is set. No public name.
  4. Two lists open at once; a list in a dialog; the title of another menu pressed while one is open.
  5. **The header menu's message (A-1).** `MenuPressed`, sent at most once until the application has rebuilt; a new `MenuAction` that says what it means; or a better way, if there is one.
  6. A context menu made by `render_menu`: does it have such a message too?
- **Unit 1:** R-1 to R-3, with the book.

## Checked against the owner's principles

- **Accessible by default:** Escape closes every menu that snora draws, in every application.
- **Safe:** a press meant to close a list never presses something else.
- **No opt-in trap:** the last thing to remember for a menu goes away.
- **Less is more:** no setting. Whether a new name is needed for the header menu is A-1's question.
- **No two ways to do one thing: a cost, named.** Where `on_close_menus` is set, it is published; where it is not, the list's own message is. The reader sees one behaviour either way.
- **Correspondence:** the migration guide is enough, unless Unit 0 finds an application that loses something.

## Question for the owner

- **Q-1.** Is this measured and prototyped (Unit 0), with the rule above as its aim? *Suggested: yes. The final rule comes back to you with what Unit 0 finds.*
