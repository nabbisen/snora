# Menus

snora has two menu shapes:

- **Header menu** — drop-down attached to the header bar (File / Edit /
  View). Triggered by clicking a labeled button. Its items float below the button, over the
  page, and take no room (0.59).
- **Context menu** — floating menu, typically right-click. Renders at a
  caller-chosen point. See [overlays](overlays.md#context-menu).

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
[`MenuAction::MenuItemPressed`] event carries it without a second
lookup.

## Wiring into a header

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus.rs:menus_view}}
```

**How the open dropdown behaves (0.59, RFC-124):** it floats over the page, anchored
below its trigger, at the trigger's start edge (the end edge under RTL), and kept inside
the window. **If it does not fit below and there is more room above, it opens above
instead.** Either way it is no taller than the room on its side, and the rest scrolls. The
select's list follows the same rule.
- **It takes no room,** so opening it moves nothing.
- **A row is as wide as the card** (0.78, RFC-162), so a click beside a short label chooses that item. The row under the
  pointer is highlighted, as in a select's list, and what is highlighted is what a click chooses.
- **The card keeps every press on it.** On its edge, a press does nothing and the menu stays open.
- **A dropdown taller than the window scrolls,** and the item with keyboard focus is kept
  in view.
- **While it is open,** the page beneath it, the header included, is covered for the
  pointer and the keyboard: no click, no key, no hover, no wheel. From 0.60 the same holds
  for a context menu or a `header_menu` with its backdrop.
- **Its own title stays in the keyboard's reach** (0.78): it keeps its focus and its ring, and Enter on it
  closes the menu.
- **A click outside, on any title too, or Escape** sends `MenuCloseRequested`, and presses nothing
  (0.78, RFC-164). There is nothing to wire: [answer it](#handling-the-actions) by closing the menu.
- **If you do not close it,** the page is live again from the next view, so nobody is locked in. Escape goes on asking.

**If you set `AppLayout::on_close_menus`,** that message is published instead, for a click outside and for Escape
(or your `AppLayout::escape` message for Escape, if you set both). It is for menus in
[a layer of their own](#what-header_menu-is-for); an application whose menus are all in `app_header` does not need it.

*(Fixed in 0.59.0: with the old wiring, a click on a dropdown item closed the menu instead
of pressing the item, and from 0.55 the keyboard could not reach the items. Opening a
menu also pushed the page down. An empty `Space` in `header_menu`, which that wiring
needed, is now harmless and no longer needed.)*

## Handling the actions

`MenuAction` has three variants. If one is ever added, a `match` with no wildcard stops compiling, and so tells you:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_menus.rs:menus_update}}
```

The "click the button to toggle, click an item to close" pattern is the
most common; you are free to use a different model (e.g. hover-to-open)
since snora only emits the events.

## What `header_menu` is for

`AppLayout::header_menu` holds **menu content of your own** in its own layer above the
page, as the `starter` example does: the starter passes `app_header` an empty `items` list,
and draws its menu itself. `app_header`'s own dropdown does not use the slot.

**Set `AppLayout::on_close_menus` with it, and with `context_menu`.** A menu in those slots does not ask to be closed by
itself, `render_menu` included: without that message a click outside presses the page, and Escape
does nothing unless `AppLayout::escape` has a message for menus.

*(Corrected 2026-11-10: this section said `header_menu` took an empty `Space` because
"iced 0.14's element tree does not expose absolute positioning at the overlay layer". That
was false: `iced_core::overlay` is public, and from 0.59 the dropdown is an overlay
anchored to its trigger. The idiom it taught caused the defect fixed in 0.59 (RFC-124).)*

## The keyboard inside an open menu (0.60, RFC-123)

snora's own menus, `app_header`'s dropdown and a `render_menu` context menu, answer the keys
every desktop menu answers:

| Key | What it does |
|---|---|
| `↓` / `↑` | The next / previous item. **Wraps** from the last to the first, and back. Held, it keeps moving |
| `Home` / `End` | The first / last item |
| `↓` / `↑` with **nothing focused** | The first / last item |
| `Tab` / `Shift+Tab` | As everywhere: the next / previous control. The page beneath an open header menu is out of reach, except the menu's own title; so is the page beneath a menu with its outside-click backdrop (RFC-119) |
| `Enter`, `Space` | Presses the focused item, publishing what a click publishes. **Moving never presses** |
| `Escape` | Asks for the menu to be closed. When a header menu closes, focus is on its title |

**Where focus goes when a header menu closes** (0.69; with nothing wired, 0.78). When the menu was
opened from its title by the keyboard: **back to the title**, after Escape or after an item is
chosen, however many controls the page has by then. If the item opened a dialog, the title gets
focus when the dialog closes. A title renamed meanwhile (a count in its label) still gets it. If
another menu has taken its place, if it was renamed while the header's other titles changed too, or if
the header is gone, nothing is focused.

**The rules a reader can rely on:**
- **Opening a menu never moves focus,** however it was opened: by the pointer, by Enter on the
  trigger, or by your application for a context menu. So from a focused trigger, **Enter then
  ↓** reaches the first item. A mouse user never sees a ring they did not ask for.
- **The arrows are the menu's only while focus is on its trigger or one of its items, or
  nowhere.** A focused text field keeps its arrows, as does a page control under a menu
  without a backdrop, or a toast's ×. Then the key goes on as if no menu were open.
- **Only the plain keys.** `Shift+↓` and `Ctrl+Home` are left alone, since a text field uses
  them to select.
- **A shortcut, with a menu item focused** (the three rules above, with [the keyboard's rules
  2 and 4](keyboard.md#the-rules), put together): ↓ and ↑ are the menu's, and no shortcut takes
  them. A shortcut with a modifier, such as `Alt+↑` for the parent, does nothing while a header's menu
  is open, or a menu with its outside-click backdrop, since everything beneath is out of reach. Under a context menu
  without a backdrop the page is live, and the shortcut works as it does with no menu open. *(Stated in
  0.68; guarded by `menu_arrows.rs`.)*
- **An arrow the menu answers is captured,** so your `iced::keyboard::listen()` never receives
  it.
- **A long dropdown scrolls** to keep the focused item in view.
- **The arrows are not mirrored under RTL:** a menu is a vertical list. Home and End are first and
  last in reading order.
- **Under a dialog, an open menu answers nothing,** as it answers no click.

**Opening a context menu from the keyboard is yours:** Shift+F10 and the Menu key, at the control
that has focus. snora cannot know what opened a context menu, so it binds neither. The
`context_menu` example shows it: give each such control an id, ask iced which has focus
(`iced::widget::operation::is_focused`), and open the menu there. Then ↓ is the first item.

**What it needs:** nothing to wire. The arrows come with `snora::render` (or
`snora::design::render`), as Escape does. **A `render_menu` you draw outside `snora::render`
gets Tab, Enter and Space, but no arrows.**

**Not offered:**
- **type-ahead** (a letter jumping to the item that starts with it);
- **arrow keys in the tab bar.**

Both are in the [ROADMAP](https://github.com/nabbisen/snora/blob/main/ROADMAP.md) as wanted, built when an adopter asks.

**If you build the dropdown yourself,** passing your own element to
`AppLayout::header_menu` or `AppLayout::context_menu`, arrow-key traversal is yours to add:
track a highlighted index in your own state. `snora::control` (0.58) makes each of your
items a focus target, with the same rules as snora's.

*History.* RFC-082 recorded arrow-key traversal inside a menu as a concern separate from the
two keyboard axes snora owned: zone cycling between skeleton regions (F6,
RFC-060, which moves focus itself from 0.61, RFC-126) and Escape. Until 0.60, the arrows did nothing inside a snora menu.

*(Corrected 2026-11-09: this section said snora's prefab menus had no way to show a
highlighted item, and that keyboard traversal meant building your own dropdown. From 0.55,
the focus ring does that, and Tab reaches every item.)*
