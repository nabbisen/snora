# Form controls and your own controls

**iced 0.14's own form controls cannot be reached by the keyboard, and neither can its `button`.** snora has controls of its
own that can: a checkbox, a toggle, a radio group, a select, a slider and a text input, and `snora::control`, which makes a
control of any content of yours.

Each exists on both paths: `snora::{control, checkbox, toggler, radio_group, select, slider, text_input}`, styled from your
iced theme, and `snora::design::{…}`, from `Tokens`, which come first in the arguments.

## Your own content

`snora::control(content, direction)` and `snora::design::control(&tokens, content, direction)` make any content of yours a
control. Tab reaches it, Enter and Space press it, it draws the focus ring, it meets the target floor, and an open overlay
puts it out of reach, as every snora control is. They take iced `button`'s builder (`on_press`, `padding`, `style`), so a
`button` moves over by changing one name.

- **The ring is at least 4.5:1** against the page and every neutral surface snora's tokens define; on the engine path, at
  least 3:1 against the theme's background tiers except SolarizedDark's `strongest` (2.91:1). On a colored fill of your own,
  check it. It sits 2 px off the control, so it is never read against the control's own fill.
- **For a plain label,** `design::button::*` is the shorter way.
- **A control that shows or hides others** (a disclosure, a tree node) declares
  [`keeps_focus(id)`](focus.md#a-control-that-stays-declares-it).

## The five form controls

| Control | Constructor | Keys |
|---|---|---|
| Checkbox | `checkbox(is_checked, direction).label(..).on_toggle(Fn(bool) -> M)` | Enter or Space toggles |
| Toggle | `toggler(is_toggled, direction)`, the same builder | the same; the thumb is at the start edge when off |
| Radio group | `radio_group(options, selected, on_select, direction)`, a column; `.horizontal(true)` for a row | **one Tab stop**; ↑ ↓ ← → move **and select**, wrapping, past an option that cannot be chosen; ← → follow the screen. Space, Enter or a click on the option already selected publishes nothing. **The same keys in a row:** ↓ is the next option, not the one below it |
| Select | `select(options, selected, on_select, direction).opened(b).on_open_change(Fn(bool) -> M)` | Enter, Space or ↓ opens; inside, ↓ ↑ Home End move, Enter chooses, Escape closes and gives focus back |
| Slider | `slider(range, value, on_change, direction).step(..)` | ← → ↑ ↓ one step, Page Up / Page Down ten, Home End the ends; ← → follow the screen |

The shapes are iced's own, with `direction` last. Moving from iced's control is a name and a direction.

- **A focused radio group or slider keeps its keys even where they have nothing to do:** an arrow on a slider at its end
  changes nothing and does not reach your application's shortcuts. **With Shift, Ctrl, Alt or the logo key, the key is
  yours.**
- **A radio group in a row** wraps when the options do not fit, keeps their order line by line, and mirrors each line under
  right-to-left. The argument is a `bool`, so a layout that changes with the window's width can pass its own condition.
- **Every label wraps** to the room it has, and breaks inside a word only when the word cannot fit on a line of its own. A
  select's trigger grows taller, and its chevron keeps its width.
- **The select's open state is yours,** as a header menu's is. Choosing publishes `on_select` only: close it there. **A click
  outside publishes `on_open_change(false)`,** as Escape does, with nothing to wire. Where your application sets
  `on_close_menus`, that is published instead. In a dialog or a sheet, a click outside closes the list, and the dialog stays.
  Outside `render`, a select keeps Tab, Enter, Space and Escape, and nothing covers the page.
- **Slider values are `f32`.** The step is a hundredth of the range unless you set one.
- **Labels take the page's one text size:** the host's `default_text_size` on the engine path, and `Typography::label` on the
  design path. The 24 px target floor (1.5 × the text, never under 24) follows it.
- **On the engine path, a selected mark takes your theme's accent (`primary.strong`) only where it holds 3:1** against the
  page and against the row's hover and press tints. Otherwise it is black or white, whichever reads. On iced's own Light and
  Dark it is black or white.

**Do not wrap an iced `checkbox` in a snora control.** A click then publishes the checkbox's message, and Enter or Space the
control's: two messages for one action.

## When a control cannot be used

**A checkbox, a toggle or a select with no handler to publish with** (`on_toggle`, `on_open_change`) **is disabled,** as a
`snora::control` with no `on_press` and a text input with no `on_input` are. A radio group or a slider is disabled with
`.disabled(true)`, because its handler is a required argument, as in iced.

**A disabled control is drawn so that it can be read. Filled means on, empty means off, the slash means unavailable.** There
is no accent and nothing is faded: the label is at least 4.5:1, the marks at least 3:1, and the slash says "unavailable" by
shape, so color is not the only cue.

| Control | Off, or not chosen | On, or chosen |
|---|---|---|
| Checkbox | an empty box, the slash across it | the box filled, the slash cut out of the fill; no tick |
| Toggle | the knob at the start, the slash in the empty end | the track filled, the knob at the end, the slash cut out in the empty start |
| Radio option | the ring, the slash across it | the disc filled, the slash cut out of it; no dot |
| Select | the slash where the chevron was | the same (the chosen text stays) |
| Slider | the slash on the thumb | the same (the value is the thumb's place and the fill) |
| Text input, [button](../design/buttons.md#disabled-state), chip | the slash beside the label or value | the same |

Nothing moves: a control's size, its label and its wrap are the same enabled and disabled. It takes no key, no click and no
Tab stop, and the pointer over it is the "not allowed" sign.

**One option can be unavailable:** `radio_group(..).disabled_options([..])`, by value. A click on it does nothing and the
arrows skip it. A group with no option left to choose is a disabled group.

**Say why beside a disabled control, in words:** see the recipe
[An option that cannot be chosen yet](../design/recipes/unavailable-option.md).

## The text input

`snora::text_input(value, direction)` and `snora::design::text_input(&tokens, value, direction)` are **one** iced
`text_input`, with a look that shows its state: an edge that holds 3:1, a hint that holds the preset's text level, a value
that is legible when the field cannot be used, and a slash that says so by shape.

```text
snora::text_input(&query, direction)
    .hint("Search the library")
    .on_input(Message::QueryChanged)
    .on_submit(Message::Search)
```

| Method | What it does |
|---|---|
| `.on_input(Fn(String) -> M)` | the field can be used, and publishes what is typed. `.on_input_maybe(Option<..>)` is the same for a handler you may not have |
| `.hint("..")` | the text drawn while the value is empty (below) |
| `.on_submit(M)` | Enter publishes it; with none, Enter publishes nothing |
| `.id(Id)` | for `focus(id)`, as iced's |
| `.width(..)` | as iced's |
| `.secure(bool)` | the value is drawn as dots, and is not announced to a selector |

**What iced's input has and this one leaves out:** `on_paste`, `font`, `icon`, `padding`, `size`, `line_height`, `align_x`,
`style` and `class`. Use iced's `text_input` where you need them.

- **Keys.** Tab and Shift+Tab reach an enabled field once. A focused field keeps typing and every arrow key, with any
  modifier, and Enter publishes `on_submit`.
- **The look is one shape in every state, and nothing moves.** A 1 px edge in the outline color, a stronger edge when the
  pointer is over it, and the focus ring's color and width when it has focus. **At its start edge the field keeps a room for
  the slash,** 1.25 em and 2 px (about 22 px at 100 % text). It is empty while the field can be used, so enabled and disabled
  take the same width and the text starts at the same place.
- **A disabled field is inert:** no Tab stop, a click does not focus it, and nothing in it can be selected or copied. **A
  value people copy but cannot change is `text`, not a disabled field.**

**The hint is not a label.** It goes when the reader types, so what the reader must know (what the field is for, its format)
goes in a label beside the field, always shown. It is also not `select`'s `.placeholder(..)`, which stands where a chosen
option will be.

- **It is muted and leans** (italic), so that it is told from a typed value by shape and not by color alone. The muted color
  holds the preset's text level (4.5:1, or 7:1 on the AAA and high-contrast presets).
- **It is upright** with a font that has no italic face, and in any script with no italic (Arabic, Hebrew, Chinese, Japanese,
  Thai, Devanagari and the rest). There the muted color alone tells it from a value.
- **The lean has a cost for some readers.** The British Dyslexia Association's *Dyslexia Style Guide* advises against
  italics. A hint is a few words, and the other way to tell it from a value is color alone (WCAG 1.4.1). Wanting neither, use
  a field with no hint, and a label.

**Not held, and named:**

- **Editing Arabic or Hebrew may show the caret in the wrong place.** iced 0.14 places the caret and scrolls the value as for
  left-to-right text. The field's layout follows `direction`; the text inside it does not. This was read from iced's source,
  not tried on a real keyboard.
- **Text being composed** (an input method's preedit) is drawn by the system, not in the field. Whether that is right on each
  platform was not run.

## iced's own controls

Measured. For the form controls a test also reads iced's source, so an iced release that adds focus to one of them is noticed:

| iced 0.14 control | A Tab stop? | Keys it answers |
|---|---|---|
| `text_input` | **yes** | typing, and every arrow key |
| `button` | no | none |
| `checkbox`, `toggler`, `radio` | no | none |
| `pick_list` | no | none |
| `combo_box` | no (its text input is not exposed to focus) | none by Tab |
| `slider` | no | ↑ ↓, **only while the pointer is over it** |

**snora does not change how iced's own inputs look.** It hands iced colors, not styles. What falls short there, and the fix
for each, is in [Token-derived iced::Theme](../design/theme.md#what-iceds-own-styles-draw). iced's own disabled `text_input`
is still a Tab stop, and iced 0.14.2 never draws a `text_editor` as disabled.
