# Overlays

snora has four overlay slots. They differ in how modal they are and how the reader dismisses them. A menu of `app_header` and
a `select`'s list are not among them: each opens from its own control and closes by itself ([Menus](menus.md),
[Form controls](form-controls.md)).

| Surface | Modal? | Default dismiss | Layer |
|---|---|---|---|
| `Dialog` | yes | what its `Closes` says, or a button you provide | above a sheet, with a dim of its own |
| `Sheet` | yes | what its `Closes` says, or a button you provide | above modal dim |
| `context_menu` slot | no (light overlay) | click anywhere outside | below modal dim |
| `header_menu` slot | no (light overlay) | click anywhere outside | below modal dim |

## Closing an overlay

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_overlays.rs:overlays_close}}
```

**Each overlay says how it closes in the call that shows it,** so it cannot be left out. A menu takes the message: a press outside (a
click or a tap) and Escape publish it. A dialog and a sheet take one of three:

| `Closes::` | A press outside | Escape | For |
|---|---|---|---|
| `OutsideOrEscape(message)` | publishes it | publishes it | most dialogs and sheets |
| `EscapeOnly(message)` | nothing | publishes it | a question that a stray click must not answer |
| `FromInside` | nothing | nothing | a dialog that must be answered, or that is open while something is saved. **Put a control in it that closes it** |

**With a dialog over a sheet, the dialog answers alone,** or nothing does where it is `FromInside`. The sheet's turn comes when you have
closed the dialog. You may change a dialog's `Closes` while it is open: it keeps its focus and scroll position.

**A wheel closes nothing:** a scroll that strays off a dialog's card does
nothing, and the page beneath a dialog or an open menu shows no hover and does not scroll. With each of
the three the dim is drawn and the page stays out of reach.

## Where focus starts in a dialog

When a dialog opens, the page's focus is set aside and nothing in the dialog is focused, so the
first Tab reaches its first control. To start somewhere else, for example on "Cancel" in a
destructive confirmation, give that control an id and focus it from the update that opens
the dialog:

<!-- not compiled: a fragment spanning two functions of an application (its `view` and an arm of its `update`), which is not one block -->
```rust,ignore
const CANCEL: &str = "confirm-cancel";

// view
snora::design::control(&t, text("Cancel").size(t.typography.label.size), direction)
    .id(CANCEL)
    .on_press(Message::Cancel)
    .style(move |_, status| style::button::secondary(&tok, status))

// update
Message::AskToDelete => {
    self.confirm = true;
    return iced::widget::operation::focus(CANCEL);
}
```

- **The task runs on the new view,** so it can name a control in the dialog that the same
  update opens. A task that runs before the dialog is in the view finds nothing.
- **The control shows its ring,** and Enter or Space presses it, as if Tab had reached it.
- **An id must be unique in the window,** as for `text_input`: `focus(id)` focuses every
  control that has it.
- **An id that no reachable control has,** including one under the dialog, focuses nothing and
  **leaves nothing focused.** `is_focused(id)` then gives no answer at all, so do not wait on it.
- **The `design::button` variants take an id too** (`button::primary(..).id(..)`). The control above draws exactly as the
  variant does, because its label is drawn at the label size, `t.typography.label.size`.

## Dialog

snora paints the dim and centers your content. **On the engine path (`snora::render`) that is all it does:** no card, no
border, no fill. Put the content on a container with the theme's background: a control or text placed directly on the dim may
not be legible, and its focus ring may fall under 3:1.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_overlays.rs:overlays_dialog}}
```

**On the design path (`snora::design::render`) snora draws a card:** a fill, a border and a radius from your preset, with no
other change to how you build your `AppLayout`. The card pads its content, so its fill and its border show around a container
of yours; do not paint a second card inside it. See [Token-derived engine surfaces](../design/engine-surfaces.md).

**If you paint your own card on the engine path,** its fill separates it from the dim. Where there is no dim, a card that
separates only by a shadow can vanish: the high-contrast presets draw none. Give it a border.

**A dialog that does not fit scrolls,** on both paths. It is never taller than the window, and Tab brings each
control into view. Page Up, Page Down, Home and End scroll it when nothing in it uses those keys.

**Let snora do the scrolling where the dialog holds a long text.** A `scrollable` of your own around the text keeps the buttons in
view, but **the keyboard cannot scroll it,** so a reader without a pointer reaches "Agree" and cannot read the rest
([why](accessibility.md#what-snora-does-not-provide)).

## Sheet

A modal panel anchored to one of the four window edges, occupying a
configurable size along the perpendicular axis.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_overlays.rs:overlays_sheet}}
```

### Edges

| Variant | Where it slides from |
|---|---|
| `SheetEdge::Bottom` *(default)* | bottom of the window |
| `SheetEdge::Top` | top of the window |
| `SheetEdge::Start` | logical start (LTR=left, RTL=right) |
| `SheetEdge::End` | logical end (LTR=right, RTL=left) |

`Start` and `End` mirror automatically under
[`LayoutDirection::Rtl`](direction.md), like every other axis-aligned
piece of snora vocabulary.

A sheet has a surface of its own on both paths, with a 1 px border. The engine rounds only the *inside-facing* corners — the corners that
sit against the application content, not against the window edge. So
a bottom-anchored sheet rounds its top corners; a start-anchored sheet
under LTR rounds its right corners; etc.

### Size

The size is interpreted along the axis perpendicular to the edge: it
is a *height* for top/bottom edges and a *width* for start/end edges.

| Variant | Declared size |
|---|---|
| `SheetSize::OneThird` *(default)* | 33 % of the relevant axis |
| `SheetSize::Half` | 50 % |
| `SheetSize::TwoThirds` | 67 % |
| `SheetSize::Ratio(f32)` | clamped to `0.0..=1.0` |
| `SheetSize::Pixels(f32)` | pixels, whatever the window's size |

Pixel sizes ignore window resize and are usually wrong; prefer ratio variants unless you have a hard pixel budget.

**This is the size at 16 px body text, and the least the sheet has.** With larger text it grows in proportion, up to the window
less one target. A top or bottom sheet also grows to its content. What still does not fit scrolls
([Text size](../design/text-and-target-size.md#what-larger-text-does-to-snoras-layout)).

## Context menu

A floating menu (right-click style). Give it the message that closes it: a click outside and Escape publish it. While the menu is
open the page beneath is covered.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_overlays.rs:overlays_context_menu}}
```

iced 0.14 does not surface the click coordinate alongside a button
press, so `Point`-based positioning of a context menu currently
requires either a `mouse_area` subscription or the iced advanced
widget API. The
[`examples/context_menu`](https://github.com/nabbisen/snora/tree/main/examples/context_menu)
demo uses fixed positions for clarity; treat it as a starting point
rather than a complete recipe.

## Header menu

The `header_menu` slot holds menu content of your own, under the header, and takes the message that closes it. The drop-down menus of `app_header` (File / Edit /
View …) do not use it. See [Menus](menus.md).

## Z-order recap

From bottom of the stack to top:

```text
0. skeleton           header / body+sidebar / footer
1. menu backdrop      transparent click sink (if header_menu is filled)
2. header_menu        menu content of your own, under the header
3. menu backdrop      transparent click sink (if context_menu is filled)
4. context_menu       floating context menu
5. modal dim          44 % dim click sink (if a modal is present)
6. sheet              edge-anchored panel
7. dialog's dim       the same dim, over the sheet (if both are present)
8. dialog             centered; token-styled card via design::render
9. toasts             always on top so they survive over modals
```

An open menu of `app_header` or list of a `select` is not a layer of this stack. It floats over the layer its control is in,
and covers the page while it is open. Under a filled slot, a dialog or a sheet it is not drawn, until that goes.

**A dialog covers a sheet as it covers the page,** so a question about what is in the sheet can be seen and answered, and the sheet is as
the reader left it when the dialog goes. If a dialog's button opens a sheet, close the dialog first.

Toasts are deliberately on top of modals: a long-running export finishing while a dialog is open should not be invisible.

## Accessibility responsibilities

With a dialog or sheet open, Tab and Enter reach only the overlay and the toasts. When it closes, focus returns to the control
that had it ([Where focus goes](focus.md)). There are no screen-reader semantics. Before shipping a dialog or sheet, check:

```text
[ ] A visible close/cancel button exists inside the overlay content.
[ ] `Closes` fits it: EscapeOnly where a stray click must not answer.
[ ] With FromInside, the visible button above is the only way out, for
    pointer and keyboard alike, and it is never disabled for good.
[ ] Destructive actions have explicit labels; they are not triggered
    by backdrop click alone.
[ ] If initial keyboard focus inside the dialog matters, give the control
    an id and return iced's operation::focus(id) from the update that
    opens the dialog. Without this, the first Tab reaches the dialog's
    first control.
```
