# Chips

Chips are compact toggle controls for filtering or categorizing content, and
`chip::tag` is their read-only relative, for information. The application owns
selection state.

## Variants

### `chip::filter`

A simple toggle chip. Shows a solid accent background with `accent_text` foreground when selected (WCAG AA ≥4.5:1 across all presets).

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:chips_filter}}
```

Pass `None` (or `Option::<Message>::None`) to render a disabled chip. **A disabled
chip is not a read-only tag.** From 0.74 it is drawn to be read and not faded: no fill when it is
unselected, and **a muted fill when it is selected** (for a chip, as for a checkbox, *filled means on*); the palette's
`border` as its edge; a `text_muted` label (the page's color on a muted fill); and **a slash beside the label**, which says
"unavailable" by shape. The chip keeps the slash's room on both sides of its label **in every state**, so it is about 40 px wider
at 100 % text than in 0.73, enabled or not, and nothing moves when it is disabled. `chip::filter` takes, **last, a `LayoutDirection`** (from 0.74, required, with no default): it says which edge the slash is at, the right under right to left. A removable chip's × keeps its size and has the
slash across it. For a label that is information, use `chip::tag`.

### `chip::tag` (0.67)

A read-only tag: a file's type, a result's status, a category. **It is not a control:**
Tab does not stop on it, a click does nothing, and it has no hover or pressed state.

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:chips_tag}}
```

- **It looks like a resting `filter` chip, never a selected one,** in the same colors
  and padding, so a row that mixes tags and filter chips lines up.
- **Its label is held at the preset's text level** (4.5:1, or 7:1 on the AAA and
  high-contrast presets) and its outline at 3:1, measured as drawn in every preset.
- **It does not grow to `Tokens::targets.min`,** as a filter chip does, because nothing
  presses it. In a touch design the tags are therefore shorter than the chips, which
  tells the reader what can be tapped.
- It takes no direction: a single label has nothing to order.

### `chip::removable`

A chip with a separate remove (×) button. The label and the × are two
independent snora controls (`design_control`, since 0.55), each a focus target. *(Corrected 2026-11-15, from the 0.63 audit: this
said `iced::widget::button`.)*

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:chips_removable}}
```

Pass `None` for either `on_toggle` or `on_remove` to disable that control
independently.

**To show words when the pointer is over the ×,** use `chip::removable_with_tooltip`, which takes
the tooltip's text too.

**A label that does not fit wraps, and the × keeps its width** (0.68). The pill grows taller
and keeps the corner radius of a one-line pill, so a wrapped chip is a rounded rectangle. Before
0.68 a long label in a narrow space took the ×'s width, and the × was not drawn. Reported by
aaai.

## Managing selection state

Chips never store selection state internally. Drive them from your app:

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:chips_loop}}
```

## Accessibility

- `chip::tag` is not a control, so none of the next three points apply to it.
- Both `filter` and `removable` are snora controls (RFC-116; iced buttons before 0.55): from 0.55, Tab reaches the chip, and a removable chip's remove button, once the application routes it with `snora::keyboard::traverse`. Enter and Space press them, and a chip keeps its focus when pressing it toggles it.
- A chip exposes no role to assistive technology: iced 0.14 has no accessibility tree.
- Selected state is communicated via solid accent background + contrast-tested `accent_text` foreground (WCAG AA ≥4.5:1 across all presets, verified by automated tests).
  If color-alone would be a barrier in your application context, add a
  checkmark glyph to the label.
- A focus ring from `Tokens::focus` shows focus, drawn above the neighbouring remove button so it is never partly hidden.
  The ring is at least 3:1 against what it sits on, in every preset ([Buttons](buttons.md#accessibility-notes)).
  It sits 2 px off the control it belongs to (0.68). A chip's label and its remove button touch, so the ring of one
  covers the edge of the other's outline. It never covers the label or the ×.
