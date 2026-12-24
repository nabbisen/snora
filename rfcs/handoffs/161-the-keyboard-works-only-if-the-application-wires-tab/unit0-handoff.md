# Developer handoff — RFC-161 Unit 0: snora answers Tab, measured, with a prototype

**Governing RFC.** [RFC-161](../../accepted/161-the-keyboard-works-only-if-the-application-wires-tab.md), accepted by the owner 2026-12-24.
**Scheduled.** 0.77 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now,** beside RFC-160's Unit 0. That one comes first if you cannot do both. Nothing lands from this unit: no push, no commit on `main`.

## 1. First, the question that may stop it

**Can a widget at the root of `render` move focus through an open menu's items and a select's open list?** Both are in iced's overlay. iced's `UserInterface::operate` walks the root and then the overlay; a widget that operates on its
own content walks only the content. Show it on a header menu, a context menu, and a select's list, open, with Tab and Shift+Tab, against what `traverse` does today.
- **If it cannot be made the same, stop and send that.** Do not build a second focus order.

## 2. Prototype (R-1)

`render` and `design::render` answer plain Tab and Shift+Tab, only when nothing else took the key, with `sequential_focus`, the operation that `traverse` runs.

- **The same stops in the same order as `traverse`:** run the keyboard tests (`focus_traversal`, `modal_keyboard`, `menu_arrows`, `f6_zones`, `focus_after_removal`, `into_view` and the others that press Tab) by key alone, with
  no `traverse`. Name every difference.
- **It is drawn at once:** the ring and the scroll into view come with the press, with no other event after it (RFC-147).
- **Ctrl, Alt or the logo key with Tab** is not taken: `Ctrl+Tab` is still the shortcut router's, and reaches the application when no route has it.
- **A held Tab** moves as it does today.

## 3. Applications that exist (R-2)

- **Each example as it is, with its own routing left in:** focus moves once per press. Test through a real subscription filter, or show from iced's source that `keyboard::listen()` cannot see a key that was taken; say which you did.
- **An application on `iced::event::listen_with`** that ignores the status: confirm that focus moves twice, so that the guide can say it.
- **A `text_editor` with a key binding for Tab keeps the key.** One without lets focus move on. iced's `text_input` and snora's: Tab moves on and types nothing.
- **A second `render` inside the first,** if an application can do that: focus moves once.

## 4. Read from the source, and marked as read

- **Text being composed** (Japanese input): what iced and winit send for Tab while a word is being composed. No real window.
- **Two windows:** `traverse`'s task runs over every window's tree. Does a press today move or drop focus in the other window too, and does the prototype act in its own only?

## Not to do

- No new API and no setting. `traverse` stays, and is not deprecated (R-3). F6 does not change.
- The book, the tutorial and the examples are not touched in this unit. List the lines that Unit 1 will change.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc161-unit0/README.md`, with `evidence/`.
