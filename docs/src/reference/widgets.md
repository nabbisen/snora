# Built-in widgets

snora ships a small set of prefab `iced::Element` builders for the
common chrome — header, sidebar, footer, menu, tab bar, breadcrumb,
icon. They are all
plain functions, available under `snora::widget` (re-exported from
the [`snora-widgets`](https://docs.rs/snora-widgets) crate when
the `widgets` feature is enabled, which is the default), and they
are entirely **optional**: any `iced::Element` works in an
`AppLayout` slot.

**Not on this page:** the controls for *your own* content and form input live
at the crate root, not in `snora::widget`. (The prefab chrome on this page is
reachable by the keyboard too.) They are `snora::control`, which makes
your own content a control, and the form controls,
`snora::{checkbox, toggler, radio_group, select, slider, text_input}`. Each has a
`snora::design::` twin. See [Form controls and your own controls](../guides/form-controls.md).
The design path also has [buttons](../design/buttons.md), [cards](../design/cards.md),
[chips](../design/chips.md), [notices](../design/notices.md) and
[progress](../design/progress.md), each on its own page.

## When to use the prefabs

Use them to get a working app on screen quickly, or when your
chrome is indistinguishable from generic desktop UI. Skip them the
moment you want to customize beyond what the helper exposes — write
your own iced row and put it in the slot. Snora's value is the
skeleton + overlay machinery, not the styling of these specific
widgets.

If you want to skip the widget compilation entirely:

```toml
snora = { version = "0.79", default-features = false }
```

In that configuration `snora::widget`, `snora::direction`, and
`snora::style` do not exist; you supply your own elements for
every `AppLayout` slot.

## Inventory

### `app_header`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_app_header}}
```

Bold title on the start edge, drop-down menus next to it, optional
controls anchored to the end edge. Direction-aware. **What does not fit on
one line continues on the next.**

### `app_side_bar`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_app_side_bar}}
```

The navigation rail. **Each item shows its name,
beneath its icon by default.** The rail is as wide as its longest name,
capped at 240 px, and a name wraps rather than clipping. The active item
gets a highlight, and its name and icon always clear 4.5:1 against it: the
theme's own color where that reaches AA, otherwise black or white,
whichever contrasts more. **A name never comes closer than half the rail's gap
to its highlight's edge** (8 px unstyled, 6 px at the design path's default
spacing), so the longest name does not press against it.

**A rail with more items than fit scrolls.** It shows the active item when it first appears
and when the active item changes, and at no other time. Page Up, Page Down, Home and End scroll it while
focus is on one of its items.

The application chooses the form with `app_side_bar_with(side_bar,
direction, labels)`:

| `SideBarLabels::` | Item | Rail width |
|---|---|---|
| `Beneath` (default) | icon, with the name centred beneath it | 64 px, wider only for a name that needs it |
| `Beside` | icon, then the name, mirrored under RTL | icon + longest name + the inset after it |
| `Tooltip` | icon only; the name in a tooltip under the pointer | 64 px |

**`Tooltip` names items only under a resting pointer.** A touch user, or
anyone who cannot hold the pointer still, gets no names. **Every form is
reachable from the keyboard:** each item is a focus
target, and
Enter and Space press it. A focused item in the `Tooltip` form still shows no
name, because iced opens tooltips only under the pointer.
`design::widget::app_side_bar_with` is the token-styled equivalent.

**A rail drawn on its own needs room on its end side.** iced moves a tooltip that has no room
on its side into the window, over the item it names, where the tooltip then takes the pointer.
In snora's frame the rail is at the start edge and its tooltips open toward the body, so there is
always room. A rail you place yourself at the window's end edge does not have it.

### `app_footer`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_app_footer}}
```

Thin chrome-styled container. Its content sits at the start edge of `direction`. For start and end parts inside it, pass a `row_dir` row.

### `render_menu`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_render_menu}}
```

`app_header` draws its menus through the same builder, and passes its own direction. You normally do not call this
directly — `app_header` consumes a `Vec<Menu>` and renders all of
them. Direct calls are for non-header menus.

### `context_menu`

Gives a control its context menu: a right-click on it, and Shift+F10 or the Menu key with focus in it, ask for the menu
(`MenuAction::MenuPressed(id)`), and the application answers by giving `menu`, `Some(items)` while it is open. A press outside
and Escape ask to close it (`MenuCloseRequested(id)`); an item publishes `MenuItemPressed` with that `id`. The rustdoc of
`snora::widget::context_menu` has the messages and the limits.

### `icon_element` / `icon_element_sized`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_icons}}
```

Resolve an `Icon` to an iced element at 1 em of the host's text (16 px at
iced's default `default_text_size`) or a specified size. Honors all
enabled icon backends.

### `app_tab_bar`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_app_tab_bar}}
```

Horizontal tab strip for peer-level navigation. The active tab gets
a colored underline; inactive tabs are flat text. Direction-aware:
the entire tab order mirrors under `Rtl`.

### `app_breadcrumb`

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_app_breadcrumb}}
```

Hierarchical position indicator. Ancestors render as clickable
text; the leaf (current page, marked with `Crumb::leaf(...)`) is
plain text. The separator glyph flips with direction (`›` / `‹`).

## Direction helpers

In `snora::direction`:

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_widgets.rs:widgets_row_dir}}
```

The smallest tool for writing your own direction-aware widgets — see
[Direction and ABDD](../guides/direction.md).

## Style hooks

In `snora::style`:

- `chrome_container_style(theme)` — the bordered chrome look used by
  `app_header` and `app_footer`.
- `menu_button_style(theme, status)` — text-only button styling for
  a header menu's title. An open menu's rows are drawn as a select's are.
- `sidebar_active_color(theme)` — the highlight color used for the
  active sidebar item.

These are exposed so that custom widgets can match the prefab look
when desired.
