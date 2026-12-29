# Buttons

Snora Design provides five semantic button variants via
`snora::design::button`. Each is snora's own `control` with Snora
Design token styling applied, so each is reachable from the keyboard.

## Variants

| Function | Semantic use |
|---|---|
| `button::primary` | Strongest call to action; use once per surface |
| `button::secondary` | Secondary action alongside a primary button |
| `button::ghost` | Tertiary / low-emphasis **action**: it does something where the reader is |
| `button::link` | Takes the reader **somewhere**: another view, a document, a chooser |
| `button::danger` | Irreversible actions — delete, revoke, reset |

## Basic usage

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:buttons_variants}}
```

## Link or action

> A **link** takes the reader somewhere: another view, a document, a chooser.
> An **action** does something where the reader already is: Cancel, Skip,
> Save. Use `link` for the first and `ghost` for the second.

"Choose another folder" opens a chooser, so it is a link. "Skip" acts where
the reader is, so it is a `ghost`.

**Why a link is underlined.** Older readers do not read colored text as
clickable, and color is the cue that fails first as eyesight changes (WCAG
1.4.1, Use of Color). `link` has `ghost`'s colors, and an underline in the
label's color in every state (rest, hover, pressed), **under every line** if
the label wraps.

**The underline's rule.** Let a unit *u* be 1/16 em of the label's size,
rounded to the nearest whole pixel (halves up), and never under 1 px.

> An underline is *u* thick, and its top edge is *u* below its line's box;
> snapping to the pixel grid never moves it up toward the text. Every wrapped
> line has its own. A link's lines are 4 *u* taller than plain text's, with the
> text centred in each.

At the default label size (14 px), *u* is 1 px. The extra line spacing keeps
an underline clear of the next line's accents and tall letters. It was
measured at scale 1, 1.5 and 2, in three fonts, at 12 to 32 px.
**The link is as tall as a `ghost` with the same label**, because its padding
gives the extra height back, except for a label of 40 px or more, where there is
no padding left to give and it is 3 px taller.

The gap is measured from the line's box, which is all iced reports. A font
whose descenders reach past its own line box comes closer to the underline
than the default fonts do.

**There is no disabled link, and no `link_maybe`.** A dimmed, underlined
phrase still says "you can go here", and then does nothing. When the
destination is unavailable, show plain text, or nothing.

## Disabled state

Each variant except `link` has a `*_maybe` counterpart that accepts
`Option<Message>` and, **last, a `LayoutDirection`**. Passing `None` produces a disabled button. A disabled button
is not a focus target: Tab skips it, a click does nothing, and the pointer over it is the
"not allowed" sign.

**A disabled button is drawn to be read, and not faded.** Every variant has one look:

- **no fill, the palette's `border` as its edge, a `text_muted` label, and a slash** beside the label. The label is at least
  4.5:1 against what it sits on and the edge at least 3:1.
- **A disabled control keeps the boundary it had.** `primary` and `danger` turn their fill into the edge, `secondary` keeps its
  edge, and **`ghost` keeps none**: a muted word and the slash, so a disabled ghost is never louder than an enabled one.
- **The slash is beside the words and never across them.** The button keeps room for it **on both sides of its label in every
  state**, so the label is centered, and nothing moves when the button is enabled or disabled. That room is 39 px of
  a button's width at 100 % text and 74 px at 200 %, enabled or not (2 × 1.25 of the label's size, and 4 px). The slash sits at the start edge: left to right on the left, right to left on the right: **the `direction` argument says which**, so a disabled button is mirrored by the application's own direction and not by a default.
- **A control that is only a mark** (an icon, a ×) keeps its own size and, if disabled, has the slash across the mark. Say so with
  `snora::control(.., direction).mark_alone()`; snora's own removable chip's × does. **An icon alone cannot say why it is unavailable:**
  leave it enabled and say why, or remove it.

**A button that stays enabled and says what is missing is usually better than a disabled one.** A "Save" that, pressed, names
the empty field tells the reader what to do; a disabled one only says "no". See the recipe
[Say what is missing, instead of disabling](recipes/say-whats-missing.md). snora still offers the disabled state, drawn legibly,
for what some applications need.

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:buttons_maybe}}
```

## Using the raw style bridge

If you need finer control (custom padding, width, a child element of your own), build the
button with **`snora::design::control`** and a style function:

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:buttons_control}}
```

It is keyboard-reachable, with a ring from `Tokens::focus` and the floor from
`Tokens::targets.min`. It takes the builder iced's `button` takes (`on_press`, `padding`,
`width`, `style`), so code written for that changes only its first line. **iced's own
`button` takes no keyboard input** in iced 0.14: do not use it for an action.

Without `.style(…)` it looks like `ghost`, so content of your own does not look like a
call to action unless you say so. **`.id(…)`** lets iced's `operation::focus(id)` focus it,
for a dialog's starting focus say ([Overlays](../guides/overlays.md#where-focus-starts-in-a-dialog)).
**The variants above take an id too:** `button::danger(t, "Delete", msg).id(row_key)`. They return a
`Button`, which takes only that and converts with `.into()`. To make a control of your own content, build it this
way, and draw its label at the label size, `text(label).size(t.typography.label.size)`, to draw exactly as a
variant does. The padding is already the same. On the engine path, `snora::control(content, direction)` is the same, with
iced's default look and the theme's ring. **Its disabled look is snora's, and not iced's fade:** no fill,
a 1 px edge, and a label, derived from the theme by the rule the five form controls use on the engine path; the label is at
least 4.5:1 and the edge at least 3:1 on iced's `Light` and `Dark`, at 100 % and 200 % text, and the edge on all 22 stock
themes. Enabled, hovered and pressed are iced's `button::primary`. A `.style(..)` of yours draws its own disabled look.

## Accessibility notes

- **Keyboard.** Every variant is a focus target. Enter and Space press the focused one and publish the same message a click does.
  Tab moves between them, with nothing to wire ([Keyboard map](../guides/keyboard.md)). **With Ctrl, Alt or the logo key held,
  Enter and Space are not a press** and reach your own shortcuts.
- **Hovered and pressed.** A hovered or pressed label stays at the palette's
  [`text_contrast`](tokens.md#the-palettes-text-level) level (4.5:1 or 7:1) on every neutral surface, and every state differs
  visibly from rest. Measured on the drawn pixels, for every variant, chip and preset.
- **The pressed ring.** A control that is pressed, by the pointer, a finger or a key, draws a ring inside its edge: **2 px wide, in
  the label's color, 3 px inside the control's bounds, or 1 px inside where its padding is under 4.5 px on any side.** Buttons,
  tabs, menu titles and items and a notice's buttons have the room for 3 px. Chips, the checkbox and the toggle, breadcrumb
  ancestors, `link`, the select, the side bar's items and a toast's × have 1 px. It takes no room, so nothing moves, and a
  neighbor cannot paint over it. **A control you build follows the same rule,** by its own padding.
  - **A text input, a radio group and a slider draw none.** A click on a field puts the caret in it; an option's own mark and a
    slider's handle show the change. All three show the focus ring.
  - **A device that sends a key's down and up at once may show nothing,** because a key press shows for as long as the key is down.
  - **On a control whose edge is a line in the label's color** (an outlined chip, the select, the checkbox) the pressed ring lies
    against that line and reads as one thick edge. The focus ring has the same color and is outside the control.
  - **It is least visible on the side bar and an inactive tab,** and in a side bar with names beneath it can touch the foot of the
    name while the press lasts.
- **Focus ring.** Its color is `palette.focus`, held at 4.5:1 against what it sits on in every preset, and its width and offset are
  `Tokens::focus`. **The offset is to the ring's outer edge, and the stroke is drawn inward from there.** Every preset's offset is
  its width plus 2, so a 2 px band of what the control sits on separates the ring from the control. That band keeps the ring
  visible on a primary button, whose fill is the ring's color in the light presets. The ring is drawn above neighboring controls.
- **Target size.** A button is at least
  `max(24 px, 1.5 × its label, Tokens::targets.min)` in both directions.
  `targets.min` is 24 in every preset; raise it to grow every control.
- The `danger` variant uses `palette.danger_text` on `palette.danger`; this
  pair is mandatory and tested by `cargo test -p snora-design`.
- **A disabled button can be read:** the label holds 4.5:1, the edge 3:1, and the slash says "unavailable" by shape, so color is not the only cue
  (WCAG 1.4.1). The drawn sweeps hold this for every variant on every preset at 100 % and 200 % text.

See [Semantic accessibility](../contributing/semantic-accessibility.md) for
the full policy.
