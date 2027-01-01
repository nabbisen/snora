# Menus

snora has two menu shapes:

- **Header menu** — drop-down attached to the header bar (File / Edit /
  View). Opened by a labeled button. Its items float below the button, over the
  page, and take no room.
- **Context menu** — the menu of one control, such as a row of a list. Opened by a
  right-click on it, and by Shift+F10 or the Menu key. [Below](#a-controls-context-menu).

Both share the `Menu` / `MenuItem` / `MenuAction` vocabulary from
`snora-core`.

## Application-defined ids

You define two enums for menu identities:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus_items.rs:menus_ids}}
```

snora is generic over both. It does not impose any string-based naming
or numeric tagging — your enum is the source of truth.

## Building menus

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus_items.rs:menus_menus}}
```

`MenuItem::menu_id` repeats the parent menu id so that the
`MenuAction::MenuItemPressed` event carries it without a second
lookup.

## Wiring into a header

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus.rs:menus_view}}
```

**How the open dropdown behaves:** it floats over the page, anchored
below its trigger, at the trigger's start edge (the end edge under RTL), and kept inside
the window. **If it does not fit below and there is more room above, it opens above
instead.** Either way it is no taller than the room on its side, and the rest scrolls. The
select's list follows the same rule.

- **It takes no room,** so opening it moves nothing.
- **A row is as wide as the card,** so a click beside a short label chooses that item. The row under the
  pointer is highlighted, as in a select's list, and what is highlighted is what a click chooses.
- **The card keeps every press on it.** On its edge, a press does nothing and the menu stays open.
- **A dropdown taller than the window scrolls,** and the item with keyboard focus is kept
  in view.
- **While it is open,** the page beneath it, the header included, is covered for the
  pointer and the keyboard: no click, no key, no hover, no wheel. The same holds
  for an element in the `context_menu` or `header_menu` slot.
- **Its own title stays in the keyboard's reach:** it keeps its focus and its ring, and Enter on it
  closes the menu.
- **A click outside, on any title too, or Escape** sends `MenuCloseRequested`, and presses nothing.
  There is nothing to wire: [answer it](#handling-the-actions) by closing the menu.
- **If you do not close it,** the page is live again from the next view, so nobody is locked in. Escape goes on asking.

**`AppLayout::on_close_menus` is deprecated,** and removed in 0.82.0. Until then, where you set it, it is published instead, for a
click outside and for Escape. Answer `MenuCloseRequested` and delete it.

## Handling the actions

`MenuAction` has three variants. If one is ever added, a `match` with no wildcard stops compiling, and so tells you:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus.rs:menus_update}}
```

The "click the button to toggle, click an item to close" pattern is the
most common; you are free to use a different model (e.g. hover-to-open)
since snora only emits the events.

## A control's context menu

Wrap the control, and say whether its menu is open, as you do for a select's list:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus.rs:menus_context}}
```

- **A right-click on the control, and Shift+F10 or the Menu key with focus in it,** send `MenuPressed(id)`. There is no key to
  listen for. Answer by giving the items.
- **snora places the menu:** beside the press, or beside the control for a key, whole and in the window, by the rule of a header's menu.
- **It closes as a header's menu does:** a click outside or Escape sends `MenuCloseRequested(id)`. Focus is then on the control it
  was on.
- **While it is open, the control is beneath it,** with the rest of the page: Enter does not press it. ↓ is the first item.
- **An item sends `MenuItemPressed` with the `id` you gave here.** `MenuItem::menu_id` is not read.
- **A right-click asks only where a key can.** Where nothing in the content takes focus (plain text, a disabled control), it asks for
  nothing.

**Give a "…" button too,** which sends the same `MenuPressed(id)`. A finger has no right-click, and iced reports no long press. On macOS,
Control+click is a left click here; a two-finger click is a right one.

**With another menu or list open, the first right-click closes it and the second opens yours,** as with a left click.

With design tokens, call `snora::design::widget::context_menu`. The
[`context_menu` example](https://github.com/nabbisen/snora/tree/main/examples/context_menu) has a whole list.

## What `header_menu` is for

`AppLayout::header_menu` holds **menu content of your own** in its own layer above the
page, as the `starter` example does: the starter passes `app_header` an empty `items` list,
and draws its menu itself. `app_header`'s own dropdown does not use the slot.

**The slot takes the message that closes it,** and so does `AppLayout::context_menu`, the slot for
[a floating panel of your own](overlays.md#context-menu):

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_overlays.rs:overlays_context_menu}}
```

- **A click outside, and Escape,** publish that message. Close the menu when it comes.
- **While the slot is filled, the page is covered,** as it is under a dialog, but not dimmed. A dropdown or a select that is open in the page is not drawn,
  and is drawn again when the slot is emptied.
- **Fill the slot only while the menu is open.** An element in it covers the page even if it draws nothing, and hides an open
  dropdown of `app_header`.
- **A select open inside the slot closes first.** The next click outside, or Escape, is the slot's.
- **With both slots filled, `context_menu` is the upper one,** and is closed first.

## The keyboard inside an open menu

snora's own menus (`app_header`'s dropdown, a control's context menu, and a `render_menu` in a slot) answer the
keys every desktop menu answers:

| Key | What it does |
|---|---|
| `↓` / `↑` | The next / previous item. **Wraps** from the last to the first, and back. Held, it keeps moving |
| `Home` / `End` | The first / last item |
| `↓` / `↑` with **nothing focused** | The first / last item |
| `Tab` / `Shift+Tab` | As everywhere: the next / previous control. The page beneath an open header menu is out of reach, except the menu's own title; so is the page beneath a menu slot |
| `Enter`, `Space` | Presses the focused item, publishing what a click publishes. **Moving never presses** |
| `Escape` | Asks for the menu to be closed. When a header menu closes, focus is on its title |

**Where focus goes when a header menu closes.** When the menu was
opened from its title by the keyboard: **back to the title**, after Escape or after an item is
chosen, however many controls the page has by then. If the item opened a dialog, the title gets
focus when the dialog closes. A title renamed meanwhile (a count in its label) still gets it. If
another menu has taken its place, if it was renamed while the header's other titles changed too, or if
the header is gone, nothing is focused.

**The rules a reader can rely on:**
- **Opening a menu never moves focus,** however it was opened: by the pointer, by Enter on the
  trigger, or by Shift+F10 for a context menu. So from a focused trigger, **Enter then
  ↓** reaches the first item. A mouse user never sees a ring they did not ask for.
- **The arrows are the menu's only while focus is on its trigger or one of its items, or
  nowhere.** A focused text field keeps its arrows, as does a toast's ×. Then the key goes on as if no menu were open.
- **Only the plain keys.** `Shift+↓` and `Ctrl+Home` are left alone, since a text field uses
  them to select.
- **A shortcut, with a menu item focused** (the rules above and [the keyboard's rules
  2 and 4](keyboard.md#the-rules), put together): ↓ and ↑ are the menu's, and no shortcut takes
  them. A shortcut with a modifier, such as `Alt+↑` for the parent, does nothing while a menu
  is open, since everything beneath is out of reach.
- **An arrow the menu answers is captured,** so your `iced::keyboard::listen()` never receives
  it.
- **A long dropdown scrolls** to keep the focused item in view.
- **The arrows are not mirrored under RTL:** a menu is a vertical list. Home and End are first and
  last in reading order.
- **Under a dialog, an open menu answers nothing,** as it answers no click.

**What it needs:** nothing to wire. The arrows come with `snora::render` (or
`snora::design::render`), as Escape does. **A `render_menu` you draw outside `snora::render`
gets Tab, Enter and Space, but no arrows.**

**Not offered:**
- **type-ahead** (a letter jumping to the item that starts with it);
- **arrow keys in the tab bar.**

Both are in the [ROADMAP](https://github.com/nabbisen/snora/blob/main/ROADMAP.md) as wanted, built when an adopter asks.

**If you build the dropdown yourself,** passing your own element to
`AppLayout::header_menu` or `AppLayout::context_menu`, arrow-key traversal is yours to add:
track a highlighted index in your own state. `snora::control` makes each of your
items a focus target, with the same rules as snora's.
