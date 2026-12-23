# Buttons

Snora Design provides five semantic button variants via
`snora::design::button`. Each is snora's own `control` (RFC-116) with Snora
Design token styling applied, so each is reachable from the keyboard.

## Variants

| Function | Semantic use |
|---|---|
| `button::primary` | Strongest call to action; use once per surface |
| `button::secondary` | Secondary action alongside a primary button |
| `button::ghost` | Tertiary / low-emphasis **action**: it does something where the reader is |
| `button::link` | Takes the reader **somewhere**: another view, a document, a chooser (0.55, RFC-117) |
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
measured at scale 1, 1.5 and 2, in three fonts, at 12 to 32 px (RFC-117).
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
`Option<Message>` and, **last, a `LayoutDirection` (from 0.74, required, with no default)**. Passing `None` produces a disabled button. A disabled button
is not a focus target: Tab skips it, a click does nothing, and the pointer over it is the
"not allowed" sign.

**From 0.74 a disabled button is drawn to be read, and is no longer faded.** Every variant has one look:

- **no fill, the palette's `border` as its edge, a `text_muted` label, and a slash** beside the label. The label is at least
  4.5:1 against what it sits on and the edge at least 3:1.
- **A disabled control keeps the boundary it had.** `primary` and `danger` turn their fill into the edge, `secondary` keeps its
  edge, and **`ghost` keeps none**: a muted word and the slash, so a disabled ghost is never louder than an enabled one.
- **The slash is beside the words and never across them.** The button keeps room for it **on both sides of its label in every
  state**, so the label is centered, and nothing moves when the button is enabled or disabled. That room makes every button
  with words **44 px wider at 100 % text (84 px at 200 %) in every state**, enabled too: screenshots and tight layouts
  change. The slash sits at the start edge: left to right on the left, right to left on the right: **the `direction` argument says which**, so a disabled button is mirrored by the application's own direction and not by a default.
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
button with **`snora::design::control`** (0.58, RFC-122) and a style function:

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:buttons_control}}
```

It is keyboard-reachable, with a ring from `Tokens::focus` and the floor from
`Tokens::targets.min`. It takes the builder iced's `button` takes (`on_press`, `padding`,
`width`, `style`), so code written for that changes only its first line. **iced's own
`button` takes no keyboard input** in iced 0.14: do not use it for an action.

Without `.style(…)` it looks like `ghost`, so content of your own does not look like a
call to action unless you say so. **`.id(…)`** (0.61) lets iced's `operation::focus(id)` focus it,
for a dialog's starting focus say ([Overlays](../guides/overlays.md#where-focus-starts-in-a-dialog-061-rfc-127)).
**The variants above take an id too** (0.70): `button::danger(t, "Delete", msg).id(row_key)`. They return a
`Button`, which takes only that and converts with `.into()`. To make a control of your own content, build it this
way, and draw its label at the label size, `text(label).size(t.typography.label.size)`, to draw exactly as a
variant does. The padding is already the same. On the engine path, `snora::control(content, direction)` is the same, with
iced's default look and the theme's ring. **From 0.74 its disabled look is snora's, and not iced's fade** (RFC-151): no fill,
a 1 px edge, and a label, derived from the theme by the rule the five form controls use on the engine path; the label is at
least 4.5:1 and the edge at least 3:1 on iced's `Light` and `Dark`, at 100 % and 200 % text, and the edge on all 22 stock
themes. Enabled, hovered and pressed are iced's `button::primary`. A `.style(..)` of yours draws its own disabled look.

## Accessibility notes

- **Keyboard (0.55, RFC-116).** Every variant is a focus target. Enter and Space
  press the focused one and publish the same message a click does. **Tab moves
  between them once your application routes the key**, in one line of `update`:
  `snora::keyboard::traverse(key, modifiers)`. See
  [Accessibility](../guides/accessibility.md). *(Corrected 2026-11-04: before
  0.55 they were iced buttons, which take no keyboard input; this page once said
  they inherited Enter and Space.)* **With Ctrl, Alt or the logo key held, Enter
  and Space are not a press** and reach your own shortcuts (0.62, RFC-130).
- **Hovered and pressed (0.62, RFC-129).** A hovered or pressed label stays at the
  palette's [`text_contrast`](tokens.md#the-palettes-text-level-062) level (4.5:1 or
  7:1) on every neutral surface, and every state differs visibly from rest. A state
  keeps the shift it has always made where that holds, and takes another where it
  does not. `secondary`'s border is drawn in its label's color, so it moves with
  it. Measured on the drawn pixels, for every variant, chip and preset.
- **The pressed ring (from 0.75, RFC-151).** A control that is pressed, by the pointer, a finger or a key, draws a ring inside its
  edge: **2 px wide, in the label's color, 3 px inside the control's bounds, or 1 px inside where its padding is under 4.5 px on any
  side** (the smallest of the four decides). The buttons, tabs, menu titles and items, and the notice's buttons have the room for 3 px; chips, the
  checkbox and the toggle, breadcrumb ancestors, `link`, the select, the side bar's items and the toast's × have 1 px (on both paths).
  **The select's items hold words, as a menu item does, and have 3 px on the engine path.**
  The place follows from the control's padding and never from its words: "Save" and "Ågjy" have the same. A press now shows on every
  control, whatever its fill does (a pressed toast ×, a select, a side bar item and a chip showed little or nothing before, and on
  `light_aaa` and `dark_aaa` a pressed `primary` or `danger` was the color of a hovered one). It is drawn after the content, in a layer of its own as the focus ring
  is, so a neighbour cannot paint over it, and it takes no room: nothing moves. The corner is the style's own radius less the inset (a corner of 1 px or less is drawn square or 1 px, whichever is nearer). **A
  control you build from `Control` follows the same rule**: it reads the control's `padding`
  (see `Control::padding`).
  - **A text input, a radio group and a slider draw no pressed ring (from 0.75).** A click on a field puts the caret in it and presses
    nothing, and its focus edge shows where the keyboard is. A radio group's options choose on a click and the group itself presses
    nothing; the option's own mark shows the choice. A slider is a focus stop that publishes nothing when its bar is pressed; its handle shows
    the drag. All three still show the focus ring.
  - **Two limits (from 0.75).** A key press shows as long as the key is down: **a device that sends a key's down and up at once may show
    nothing.** And **on a control whose edge is a line in the label's color** (an outlined chip, the select, the checkbox), **the inner
    ring and the focus ring are the same color** and are told apart by place alone: the focus ring is outside the control, the pressed ring inside.
  - **What it costs (from 0.75).** On an outlined chip, select or checkbox the pressed ring sits against the control's own border and
    **reads as one thick edge.** While the press lasts the ring meets two things: a `link`'s underline and, at
    100 % text, the foot of the name in a side bar with names beneath (a "g" or a "y"; the word stays readable). The active tab's underline lies against the ring's outer edge. After the heaviest blur a 2 px ring is
    weak, and **lost on the side bar and the inactive tab**: on those two the press is the least visible of the kinds. **Recorded, with a trigger:** a report that the name in a
    side bar with names beneath cannot be read while pressed, or a change to that bar's layout for another reason, and the place of its name is looked at again.
- **Focus ring.** It is drawn from `Tokens::focus` (width, offset) and `palette.focus` (color), and
  clears 3:1 against what it sits on in every preset. **The offset is to the ring's
  outer edge, and the stroke is drawn inward from there.** Every preset's offset is
  its width plus 2 (4 out for a 2 px ring, 5 out for the high-contrast presets' 3 px
  ring), so **a 2 px band of what the control sits on separates the ring from the
  control**: the ring has one neighbour, and its color is chosen against that one.
  *(Corrected in 0.62: `ring_offset`'s rustdoc called it a gap.)* The band is what keeps the ring
  visible on a primary button, whose fill is the ring's color in the light presets. Where the token's color
  would not, it is black or white instead. It is drawn above neighbouring
  controls, so a neighbour cannot hide part of it.
- **Target size (RFC-115).** A button is at least
  `max(24 px, 1.5 × its label, Tokens::targets.min)` in both directions.
  `targets.min` is 24 in every preset; raise it to grow every control.
- The `danger` variant uses `palette.danger_text` on `palette.danger`; this
  pair is mandatory and tested by `cargo test -p snora-design`.
- **A disabled button is read, from 0.74** (before, it was faded under 4.5:1 and relied on WCAG 1.4.3's exception for inactive
  components): the label holds 4.5:1, the edge 3:1, and the slash says "unavailable" by shape, so color is not the only cue
  (WCAG 1.4.1). The drawn sweeps hold this for every variant on every preset at 100 % and 200 % text.

See [Semantic accessibility](../contributing/semantic-accessibility.md) for
the full policy.
