# Vocabulary cheatsheet

Every public enum in snora-core, with one-line semantics. Use this as
a quick scan when you forget a variant name.

## Direction and edges

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_direction}}
```

`LayoutDirection` is the framework-wide reading direction. `Edge`
expresses logical position on the horizontal axis; resolve to physical
left/right via `Edge::is_left_under(direction)`.

## Toasts

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_toast}}
```

`ToastIntent` maps to theme colors (intent → palette pair). Helpers:

- `ToastLifetime::reading_time(title, message)` — what `Toast::new` gives every
  intent except `Error`: 2 s + 1 s per 6 characters, rounded up, at least 6 s
  (RFC-113). `Error` gets `Persistent`.
- `ToastLifetime::DEFAULT` — **removed in 0.57.0** (deprecated since 0.54.0); use
  `ToastLifetime::reading_time`, which `Toast::new` uses.
- `ToastAttention::{PointerEntered, PointerLeft, FocusGained, FocusLost}` —
  **deprecated in 0.70** (RFC-148), with `AppLayout::on_toast_attention` and
  `snora::toast::Holds`: the stack holds a toast itself. It was: the reader's attention coming to or leaving a toast, by pointer or keyboard,
  as `AppLayout::on_toast_attention` reports it (0.56, RFC-120).
  `snora::toast::Holds::attend` took it until 0.69 and does nothing since. `#[non_exhaustive]`.
- `ToastHover::{Entered, Left}` — **removed in 0.59.0** (deprecated since 0.56.0), with
  `AppLayout::on_toast_hover` and `Holds::hover`. Their successors are deprecated in turn
  (the entry above): the stack holds a toast itself.
- `ToastLifetime::seconds(n)` / `ToastLifetime::millis(ms)`.
- `ToastPosition::is_top()` / `is_bottom()` — partition helpers.

`ToastPosition` invariant: the **newest toast is always closest to the
anchor edge**. Applications push new toasts to the back of their queue
in chronological order; the engine honors the invariant automatically.
Top anchors render newest at the top; bottom anchors render newest at
the bottom. When they do not all fit, the newest that fit whole are shown (0.69).

`ToastIntent::Warning` takes iced's own warning pair (`extended_palette().warning`),
as every other intent takes its pair from the theme (RFC-104).

*(Corrected 2026-11-28, from the 0.67 audit: this said iced has no warning pair and
snora used a private fallback colour. iced 0.14 has one, and snora uses it.)*

## Sheets

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_sheet}}
```

`SheetSize` is interpreted along the axis perpendicular to the edge —
height for top/bottom, width for start/end.

Helpers:

- `SheetSize::DEFAULT`, `as_ratio()`, `as_pixels()`.
- `SheetEdge::is_vertical()` / `is_horizontal()` — partition helpers.

## Icons

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_icon}}
```

## Menu actions

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_menu_action}}
```

`MenuId` and `MenuItemId` are application-defined. snora is generic
over both.

## Tabs

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_tab}}
```

`TabId` is application-defined (typically a small enum). The
widget renders the entry whose `id == active` with an underline.

## Breadcrumbs

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_crumb}}
```

Helpers:

- `Crumb::ancestor(id, label)` — clickable ancestor.
- `Crumb::leaf(id, label)` — current (last) entry, plain text.

## Zone navigation

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:vocab_cycle}}
```

**`Cycle`** is the direction F6 moves in: `Forward` / `Backward`, in the logical order Header →
SideBar → Body → Footer, wrapping. It does not mirror under RTL: the sidebar is the start-edge
rail after the header in either direction. `snora::keyboard::cycle_zones(key, modifiers)` turns
F6 and Shift+F6 into one, and `snora::keyboard::focus_zone(cycle)` moves focus (RFC-126). See
[Accessibility](../guides/accessibility.md).

**Removed in 0.64.0** (deprecated in 0.61.0): `FocusZone`, `ZonePresence` and
`focus::next_zone`. They let an application hold the current zone and the slots it filled, so
that `next_zone` could decide where F6 goes. From 0.61, snora reads both from the tree when the
key is pressed, so there is nothing left for the application to hold.

## Keyboard shortcuts

The vocabulary of [`Shortcuts`](../guides/keyboard.md#the-keys), the router built in `view`
from the same data the application hands its widgets (RFC-116 R-2):

- **`Platform::{Other, MacOs}`**: whose bindings apply. `Ctrl` is the command key on `Other`
  (Windows, Linux and the rest), `Cmd` on `MacOs`. `Platform::current()` is the one the build
  targets. `#[non_exhaustive]`.
- **`Digits::{Tabs, SideBar}`**: what the digits `1…9` choose, the *n*th tab or the *n*th side
  bar item. `#[non_exhaustive]`.
- **`ShortcutAction::{NextTab, PreviousTab, Parent, Digit(u8)}`**: what a route does, before
  the platform turns it into keys. `#[non_exhaustive]`.
- **`TargetRole::{SideBarItem, Tab, Crumb}`**: which kind of control a route's target is.
  `#[non_exhaustive]`.

`snora::keyboard` re-exports all of them, with `ShortcutRoute`, the type `Shortcuts::routes()`
returns. `TargetRole` and `ShortcutRoute` were added to it in 0.67; before that, code that named
them depended on `snora-core`.

*(Added 2026-11-28, from the 0.67 audit: the page says it lists every public enum in
`snora-core`, and these four were missing. The check that it stays so is 0.67's.)*

`Tab` and `Crumb` are **not** zones: they are content an application places *inside* a zone.
The [0.38 → 0.39 migration guide](../guides/migration-0.38-to-0.39.md) says why the vocabulary
arrived (RFC-060).

## Defaults at a glance

```text
LayoutDirection::default()  → Ltr
ToastPosition::default()    → TopEnd
Toast::new(Error, …)        → Persistent
Toast::new(other, …)        → reading_time(title, message), ≥ 6 s
SheetEdge::default()        → Bottom
SheetSize::DEFAULT          → OneThird
```
