# Token-derived `iced::Theme`

`snora::design::theme(&Tokens) -> iced::Theme` derives a complete iced theme from your tokens, so that iced's own widgets
(`text_input`, `pick_list`, `scrollable` and the rest) and the window's background follow the same palette as snora's.

```rust,ignore
{{#include ../../../examples/book_snippets/src/theme.rs:theme_basic_usage}}
```

Snora never calls this function on the application's behalf: it returns a value, and the application owns it.

## What is held

- **Every color pair of the theme meets WCAG AA** (4.5:1) against its own paired text, in all eight presets, and AAA (7:1) in the
  two high-contrast presets wherever the tokens do.
- **`base`, `weak` and `strong` of every semantic set differ from each other,** so an iced button shows its hover and its press.
- **`background.strong`, which iced draws borders in, holds 1.5:1 against the page.** That is a separator's level, not a control
  boundary's 3:1: see [what iced's own styles draw](#what-iceds-own-styles-draw).

`crates/snora-style/src/theme/tests.rs` checks them.

## How the theme is built

iced's `Theme::custom` corrects the text of every pair until it passes a rule of its own, which would replace colors that
`snora-design` has tested. `theme()` uses `Theme::custom_with_fn` instead, and builds every pair itself. The code is
`crates/snora-style/src/theme.rs`.

iced has more tiers than the palette has roles. **A `base` tier is its token exactly. The other tiers are the base color made
lighter or darker by a fixed amount:**

- **In a semantic set** (`primary`, `secondary`, `success`, `warning`, `danger`) `weak` and `strong` move away from the set's own
  text, so that the text on them stays readable. A color already at an extreme cannot move further, and moves the other way:
  `high_contrast_dark`'s `secondary` set reads 21.00:1 at `base`, 20.91:1 at `weak` and 19.67:1 at `strong`.
- **In the background set** the tiers move away from the background itself, because a border is seen against the page beside it
  and not against text. `strong` moves as far as 1.5:1 needs; only `high_contrast_dark`'s pure black needs more than the fixed
  amount.

### The base palette

| iced slot | Token role |
|---|---|
| `background` | `background` |
| `text` | `text_primary` |
| `primary` | `accent` |
| `success` | `success` |
| `warning` | `warning` |
| `danger` | `danger` |

### The extended palette

This is what iced's widgets read.

| iced set | `base` | Text |
|---|---|---|
| `background` (eight tiers) | `background` | `text_primary` |
| `primary` | `accent` | `accent_text` |
| `secondary` | `surface` | `text_primary` |
| `success` | `success` | `success_text` |
| `warning` | `warning` | `warning_text` |
| `danger` | `danger` | `danger_text` |

`secondary` is neutral, as in iced's own themes, and not a second accent.

### What is not represented

`text_secondary`, `text_muted`, `border`, `focus`, `surface_raised`, `info` and `info_text` have no slot in the theme. Read them
from `tokens.palette`.

### `is_dark`

The theme's `is_dark` comes from the background's luminance, by iced's own function. It holds for your own palette as for the
presets.

## What iced's own styles draw

What is held above is about **pairs**: a tier and the text paired with it. What a stock widget draws is whatever
its own style function reads, and `theme()` cannot change which tier that is. They were drawn, in every preset
(`crates/snora/tests/theme_stock_contrast.rs`), and this is what they read:

- **Held, at the preset's level (4.5:1, or 7:1 for the AAA and high-contrast presets):** `text::base`,
  `text::primary`, `text::success`, `text::warning` and `text::danger`, and the text of every stock button, `pick_list`
  and `text_input` value (the pairs above).
- **Not held, and named:**
  - **`text::secondary`: 1.00 to 1.10:1** (1.00:1, so invisible, in the two high-contrast presets, where `surface` is the page). It reads `secondary.base.color`, which is also the fill of every
    `secondary` control (`button::secondary`, a progress track). `theme()` keeps that the neutral chrome fill
    (`surface`), so the text drawn in it is nearly the page. For secondary text, color it from the
    token: `text(..).color(to_iced_color(tokens.palette.text_secondary))` (`snora::design::style::color::to_iced_color`).
  - **A `text_input`'s placeholder: 1.00 to 1.10:1,** the same color as `text::secondary` (iced draws it in
    `secondary.base.color`), and so invisible in the two high-contrast presets. **A placeholder is not a label:** put what
    the reader must know in a label beside the input. **For a readable placeholder,** give the input a style whose
    `placeholder` is `text_muted`, a color the palette declares against the page (the input's fill) and holds at the
    preset's level:

    ```text
    text_input("Search", &value).style(move |theme, status| text_input::Style {
        placeholder: to_iced_color(tokens.palette.text_muted),
        ..text_input::default(theme, status)
    })
    ```
  - **A `text_input`'s edge: 1.54 to 1.65:1,** in every preset, the high-contrast ones included. That is under the 3:1
    a control's boundary needs (WCAG 1.4.11). iced draws the edge in `strong` (above: built to clear 1.5:1), not in the
    palette's `border`, which is checked at 3:1 and holds 3.38 to 21:1. The input's fill is the page, so the edge is all
    that shows where the input is. **For iced's `text_input` used directly,** draw the resting edge in `border`, and the
    placeholder as above:

    ```text
    text_input("Search", &value).style(move |theme, status| {
        let mut style = text_input::default(theme, status);
        if matches!(status, text_input::Status::Active) {
            style.border.color = to_iced_color(tokens.palette.border);
        }
        style.placeholder = to_iced_color(tokens.palette.text_muted);
        style
    })
    ```

    Hover and focus already draw the edge stronger (`background.base.text`, `primary.strong`), and are left as they are.
  - **A disabled input's value: 1.02 to 1.35:1.** It is exempt from contrast (WCAG 1.4.3 exempts inactive components) and
    is not measured. snora's own text input is not exempt.
  - **iced's other inputs fall short in the same ways:** a `combo_box` holds an iced `text_input` (the hint, the edge and
    the disabled value, as above), a `text_editor` draws its hint and edge the same way, and **iced 0.14.2 never draws a
    `text_editor` as disabled** (it looks the same whether it can be edited or not). A `pick_list`'s hint reads 1.02 to
    1.35:1 against its fill.
  - **snora's own controls fall short in none of these,** enabled or disabled: use them where you can
    ([Form controls](../guides/form-controls.md), [Buttons](buttons.md#disabled-state), [Chips](chips.md)). snora's theme cannot
    fix iced's: it hands iced colors, not styles, and the colors that would fix these break other widgets.
- **Nothing is stronger than the body text, under Soft.** `Soft` keeps `text_primary` at most 13:1 against the page, and
  a mark iced draws in a derived tier must not be stronger than that: a derived tier that the shift would take further
  from the page than `text_primary` is mixed back toward its base until it is not. In the other presets no tier
  reaches that line; in `soft_dark` three `strong` tiers (`primary`, `success`, `warning`) are held, and iced's
  radio dot, which reads `primary.strong`, draws at the body text's contrast instead of 13.17:1.
