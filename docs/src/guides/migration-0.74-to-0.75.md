# Migration 0.74 → 0.75

> **No code change, unless you set `FocusTokens::ring_color` or call `FocusTokens::new`** (§1). **A press shows on every control:**
> a ring inside its edge, by pointer, finger or key (§2). **A control that is disabled lets go of focus,** so one more Enter after
> a *Save* that disables itself presses nothing (§3).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| `Tokens` with a `focus.ring_color` of your own, or `FocusTokens::new` | Your `ring_color` is no longer drawn; both are deprecated (§1) | Set `palette.focus` instead |
| `Palette::check` on a palette of your own | The focus color is held at 4.5:1; it was 3:1 (§1) | Choose a focus color of 4.5:1 or more |
| Screenshot tests of a **pressed** control | A ring inside its edge (§2) | Regenerate them |
| A control that disables itself when it is pressed, and relied on focus moving to the next one | Nothing is focused; Tab carries on from it (§3) | Move focus yourself, as §3 shows |
| `snora-interaction` directly | `keeps_place` is deprecated (§4) | See §4 |
| Anything else | Nothing at rest looks different | Nothing |

## 1. The focus ring's color is `palette.focus`

The color was held in two fields. The ring was drawn from `focus.ring_color`, and `Palette::check` measured `palette.focus`, so a
color could be approved and not drawn, or drawn and not checked. **Now there is one: `palette.focus` is drawn, and `check` holds it
at 4.5:1** (RFC-153).

```rust,ignore
// Before
tokens.focus.ring_color = my_color;
// After
tokens.palette.focus = my_color;
```

- **If `check` now reports `focus`,** that color was under 4.5:1 and was never drawn: snora drew black or white in its place.
- **No preset and no stock theme changes.**
- **`FocusTokens::ring_color` and `FocusTokens::new` are removed in 0.78.** In place of `new`, copy a preset's group and set its
  fields: `let mut focus = Tokens::light().focus;`. A struct literal of `FocusTokens` must still name `ring_color` until then, and
  the compiler warns at it.

## 2. A press shows on every control

A pressed control draws a ring inside its edge, 2 px wide and in its label's color, for as long as it is pressed (RFC-151). Before,
a press showed little or nothing on many controls, and a press by a key showed nothing on any.

- **Where:** 3 px inside the edge, or 1 px inside where the control's padding is under 4.5 px on any side.
- **Nothing moves,** and nothing is different at rest.
- **A control of your own made with `snora::control`** draws it too, by its `padding`. There is nothing to add.
- **A text input, a radio group and a slider draw none.**

**Re-check:** screenshot tests that include a pressed control. See [Buttons](../design/buttons.md) for its limits.

## 3. A control that is disabled lets go of focus

> **A control that is disabled lets go of focus. Nothing is focused, and the next Tab carries on from that control. Enabling it
> again does not give focus back.**

**Before, it was a hazard:** *Save* that disables itself while it saves left focus on the next control, *Cancel* or *Delete*, and one
more Enter pressed that. Now one more Enter presses nothing. The rule holds whoever disabled the control, and for `snora::text_input`
too (RFC-157).

**If you relied on focus moving on,** move it yourself, from the `update` that disables the control. Give the control to focus an id
with `.id(Id::new("cancel"))`, and return:

```rust,ignore
iced::widget::operation::focus("cancel")
```

**It also fixes a fault:** a control disabled while it had focus could show its focus ring again when enabled, beside the control
that had focus by then. **If you worked around it, you can take the workaround out.**

## 4. If you depend on `snora-interaction`

It is for snora's own crates. If you use it all the same: **`keeps_place` is deprecated and removed in 0.78.** Call
`Places::new(&names)` once for a bar, and `ItemPlace::keep(control)` for each item, in order.

## Fixed: long bars

**The side bar, the tab bar and the header's menu titles no longer slow down with the square of their item count,** the known fault
the 0.74 guide named (RFC-157). Ten times the items now takes about ten times as long.
