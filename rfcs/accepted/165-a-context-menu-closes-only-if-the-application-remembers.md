# RFC-165 — A context menu closes only if the application remembers to say how

**Status.** Accepted 2026-12-28 (owner): "Accepted as recommended." Unit 0: `rfcs/handoffs/165-a-context-menu-closes-only-if-the-application-remembers/unit0-handoff.md`. Proposed the same day (architect).
**Revised 2026-12-29 (architect), after Unit 0; the revision accepted the same day (owner): "Yes to both."** See "The revised proposal". Unit 1: `rfcs/handoffs/165-a-context-menu-closes-only-if-the-application-remembers/unit1-handoff.md`.
**Built and landed on `main` 2026-12-31,** with the book. It moves to `done/` when 0.79.0 ships.

**Raised.** By [RFC-164](../done/164-an-open-menu-closes-only-if-the-application-remembers.md)'s Unit 1. That RFC's rule covers a select and a header menu. A menu that `render_menu` draws in a layer of its own was to follow it, and needs another mechanism.

**Release target.** 0.79.

---

## The finding

An application shows `render_menu(…)` in `AppLayout::context_menu` or `header_menu`. Measured in RFC-164's Unit 0:

| Set by the application | Escape | A press outside |
|---|---|---|
| nothing | nothing | presses the page, and the menu stays |
| `escape.menu` | closes | presses the page, and the menu stays |
| `on_close_menus` | closes | closes, and presses nothing |

**Nobody is locked in,** since the page stays live. But a reader with only the keyboard cannot leave the menu by Escape, and nothing says so to the author.

## Proposal

> **snora's own menu in a layer asks to be closed as a header menu does:** `MenuCloseRequested`, by RFC-164's F-1, F-2 and F-5, where the application has set no message.

Here `escape.menu` alone keeps its work for Escape, since it closes this menu today.

**Content of the application's own in those slots does not change.** snora has no message for it.

## What Unit 0 found (2026-12-29)

`.git-exclude/review-request/rfc165-unit0/`. **The cover of RFC-164 cannot answer for a menu in a layer,** and Unit 0 stopped there, as it was told to:

- **On the menu's own layer,** the cover takes the menu's own items: a press on an item does nothing.
- **On the page,** the cover cannot see a menu that is in another layer.

It names three ways on:

| Way | What it is | Why it is not proposed |
|---|---|---|
| P | The layer asks, and the page stays live | A press on the page asks, while Tab and Enter reach the same control and press it. That is the difference between pointer and keyboard that RFC-119 and RFC-125 took away |
| Q | The layer tells the page's cover | State hidden between two layers, right only if iced calls them in a certain order |
| R | Leave it | The trap stays |

**P and Q also miss half of the trap.** They work for `render_menu` only. An application's own content in those slots would still close only if the application remembers.

## The revised proposal

**What differs from RFC-164.** A header's dropdown and a select are open somewhere in the page, and the engine has to find them. **A menu in a layer is handed to the engine by a call.** That call can ask for what is missing.

> **G-1. The two slots take the message that closes them:** `context_menu(menu, on_close)` and `header_menu(menu, on_close)`. A press outside the menu publishes it, and so does Escape, as with `on_close_menus` today.
> **G-2. `on_close_menus` is deprecated in the same release,** and removed in the third minor after it. Every open list then has a message of its own.

- **It cannot be forgotten:** without the message the code does not compile. It holds for `render_menu` and for the application's own content alike.
- **It is what the engine does today** where `on_close_menus` is set. Unit 0 measured that for a pointer, a touch and a keyboard: the menu closes, nothing beneath is pressed, a toast's × stays its own, a dialog above it comes first, and focus goes back to the page's control. No new cover, no new widget, no hidden state.
- **One way, not two.** RFC-164 named a cost: where `on_close_menus` is set it is published, and where it is not, the list's own message is. G-2 ends that.

**What it costs:**
- **Every application that uses one of the two slots changes that call,** by one argument. The compiler points at it.
- **A page that is live under its context menu on purpose is not offered any more.** With the menu open, the page takes no press, no Tab and no wheel.
- **A slot that is filled while its menu is closed covers the page.** The rustdoc says to leave it unset then, and today that is harmless without `on_close_menus`. The author sees it at the first click.
- **An application that is given the message and ignores it keeps its reader in the menu,** as with `on_close_menus` today. RFC-164's F-2 is for an application that was never told. This one has written the message in the same call.

**Two menus open together,** one in each slot: the message of the upper one, the context menu, is published first, and the lower one is covered by it (Law 1). Today one message closes both.

**`escape.menu` does not change here.**

**Not weighed as equal: a dialog without `on_close_modals`.** A dialog that must be answered is a real need, so that message stays optional.

## Amended at Unit 1's gate (2026-12-30, architect)

Unit 1 measured a list open in the page together with a filled slot, before building. **The page's list is drawn over the slot's menu, and takes the presses that fall on it.** So Law 1 did not hold, and G-1 alone would not make it hold. Two rules carry out what G-1 says; neither is a new way of doing something:

> **G-3. A filled slot covers the page as a dialog does.** A list that is open beneath it (in the page, or in the header's slot under a context menu) is not drawn, takes no key and asks nothing. It is still open for the application, and is drawn again when the slot is emptied. No message says so, as with a dialog.
> **G-4. A list of the application's own inside a slot closes as one inside a dialog does** (RFC-164): with the list open, a press anywhere outside it closes the list and nothing else, and the next press is the slot's.

**Why G-4.** Measured on 0.78: with a select open in a slot, a press on another control of the slot presses that control, and the list stays open.

## Units

*Unit 0 is done. Unit 1 builds G-1 and G-2, and measures first the one thing Unit 0 could not: a header's dropdown and a context menu open together.*


- **Unit 0, measurement and prototype.** Which layer answers the press; how the menu tells it that it has a message; whether the cover of RFC-164 can be the one that answers. **If it takes a second way beside that cover, stop and report.** Also: a context menu open over a dialog, and two layer menus.
- **Unit 1,** by what Unit 0 finds.

## Question for the owner

- **Q-1.** Is this scheduled for 0.79, measured first? *Suggested: yes.* *(Accepted 2026-12-28.)*
- **Q-2.** Is the revised proposal, G-1 and G-2, accepted for 0.79? *Suggested: yes.* *(Accepted 2026-12-29.)*
