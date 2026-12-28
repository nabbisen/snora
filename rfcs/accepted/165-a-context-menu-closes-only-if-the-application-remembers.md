# RFC-165 — A context menu closes only if the application remembers to say how

**Status.** Accepted 2026-12-28 (owner): "Accepted as recommended." Unit 0: `rfcs/handoffs/165-a-context-menu-closes-only-if-the-application-remembers/unit0-handoff.md`. Proposed the same day (architect).

**Raised.** By [RFC-164](164-an-open-menu-closes-only-if-the-application-remembers.md)'s Unit 1. That RFC's rule covers a select and a header menu. A menu that `render_menu` draws in a layer of its own was to follow it, and needs another mechanism.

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

## Units

- **Unit 0, measurement and prototype.** Which layer answers the press; how the menu tells it that it has a message; whether the cover of RFC-164 can be the one that answers. **If it takes a second way beside that cover, stop and report.** Also: a context menu open over a dialog, and two layer menus.
- **Unit 1,** by what Unit 0 finds.

## Question for the owner

- **Q-1.** Is this scheduled for 0.79, measured first? *Suggested: yes.*
