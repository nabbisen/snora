# RFC-164 — An open menu closes only if the application remembers to say how

**Status.** Accepted 2026-12-27 (owner): "Accepted as recommended." Q-1 as suggested: Unit 0 measures, and the final rule comes back to the owner. Unit 0: `rfcs/handoffs/164-an-open-menu-closes-only-if-the-application-remembers/unit0-handoff.md`. Proposed the same day (architect).
**The final rule accepted 2026-12-28 (owner): "Accepted as recommended."** Unit 1: `rfcs/handoffs/164-an-open-menu-closes-only-if-the-application-remembers/unit1-handoff.md`.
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
> **F-5. Where the application has said what closes a menu, that is published instead:** `on_close_menus`, or `escape.menu` for Escape. Nothing changes there.

- **Two corrections by the check against the owner's principles (2026-12-28, architect),** both measured on the prototype, and both making the rule keep what it promised:
  - **F-2 said "if a press asked".** A reader who has only the keyboard asks by Escape, and would have been locked in: the page's controls stayed out of Tab's reach. Now either way of asking counts.
  - **F-1 did not say what a toast does.** In the prototype a press on a toast's × closed the list and left the toast. With `on_close_menus` that press is the toast's (Law 6), and so it is here.
- **Why a new name.** It is true, it says that the application decides, and saying it twice changes nothing. `MenuDismissed`, the prototype's name, says that the menu is gone, and it is not until the application closes it.
- **`MenuAction` stays exhaustive on purpose.** A `match` with no wildcard stops compiling, and that tells its author. The answer is one line, `MenuAction::MenuCloseRequested(_) => state.active_menu = None`. One with a wildcard compiles, and F-2 keeps its reader as free as today.
- **One way to teach.** The menus guide teaches F-4, and an application whose menus are all snora's needs no `on_close_menus`. That stays for menu content of the application's own.

**What an application without `on_close_menus` loses while a list is open.** All of it is what the guide already says of one that has it:
- a press on another menu's title closes the open one, and a second press opens the other (today one press switches);
- Enter on the menu's own title does not close it, and the title shows no ring, since the header is covered. Escape closes it;
- the page beneath takes no press and does not scroll.

**What everybody gains:** in a dialog or a sheet, a press outside an open select closes the list, and the dialog stays. Today that press closes the dialog. **This holds where `on_close_menus` is set too,** since that message does not reach under a dialog.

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
