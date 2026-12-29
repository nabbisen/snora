# Token-derived engine surfaces

`snora::design::render(layout, &tokens)` is `snora::render` with the engine's own surfaces drawn from your tokens: the dialog's
card, the dim behind a dialog or a sheet, and the toasts.

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:engine_render}}
```

**You choose the path by the function you call.** snora never calls this one for you, and both share one z-stack: the layers,
their order, their conditions and their backdrops are written once. Only the dim's color, the dialog's card and the toasts'
sizes and colors differ.

It is a function and not a field of `AppLayout` because `AppLayout` lives in `snora-core`, which depends on nothing by default.
A `Tokens` field would bring `snora-design` into every build that does not use it.

## The dialog card

| Property | Token role |
|---|---|
| Fill | `surface_raised` |
| Border color | `border` |
| Border width | `1.0` |
| Radius | `radius.lg` |
| Padding | `spacing.lg` |

**The card is defined by its border and its fill, and draws no shadow.** In `light`, `light_aaa` and `high_contrast_light` the
raised surface is the same color as the page, and a shadow carries almost nothing in the high-contrast presets. A border works in
every preset.

**What the card is told apart by.** A dialog's card always sits on the dim, so three pairs matter. The tables on this page give
four presets. `light_aaa` and `dark_aaa` keep their parents' background, surfaces and border, so `light`'s and `dark`'s rows hold
for them. The soft pair has surfaces of its own; the tests cover all eight presets.

| Preset | Border against the page | Border against the card's own fill |
|---|---|---|
| `light` | 3.38:1 | 3.38:1 |
| `dark` | 3.81:1 | 3.17:1 |
| `high_contrast_light` | 21.0:1 | 21.0:1 |
| `high_contrast_dark` | 21.0:1 | 19.80:1 |

Both hold 3:1, the least a boundary needs (WCAG 1.4.11).

**Against the dim it is the fill, and not the border, that separates the card.** What is under the dim is your page, and it can be
any color. Swept over every grey:

| Preset | `border ǀ dim` min | at content | `border ǀ dim` max | `dim ǀ fill` range |
|---|---|---|---|---|
| `light` | 1.00:1 | 0.98 | 6.21:1 | 3.24 – 21.00:1 |
| `dark` | 1.00:1 | 0.00 | 4.93:1 | 3.16 – 15.61:1 |
| `high_contrast_light` | 1.00:1 | 0.00 | 6.48:1 | 3.24 – 21.00:1 |
| `high_contrast_dark` | 1.00:1 | 1.00 | 4.94:1 | 4.01 – 19.80:1 |

In every preset some content makes the border vanish into the dim, and in none does the fill fall under 3.16:1. A card needs one
of the two (`dialog_card_distinguishable_from_modal_dim_all_presets`), and the fill is the one that always holds.

The card's text, `text_primary` on `surface_raised`, holds the preset's text level.

## The modal dim

**The dim takes the pole opposite the page:** black over a light page, white over a dark one, at 44 %
(`snora::design::surfaces::DIM_ALPHA`). A black dim over a dark page would hardly show. The engine path does the same from the
theme's background.

| Preset | Dim | Against the page |
|---|---|---|
| `light` | black | 3.2424:1 |
| `dark` | white | 4.3798:1 |
| `high_contrast_light` | black | 3.2424:1 |
| `high_contrast_dark` | white | 4.2529:1 |

All hold 3:1. That is why the dim is 44 %: at 42 % the light presets would clear it by much less.

## The sheet

**The sheet takes its colors from the `iced::Theme`, on both paths,** and not from the tokens: its fill is the theme's background
and its border the theme's `background.weak`. So pass [`snora::design::theme(&tokens)`](theme.md) as your application's theme. The
figures below hold for that theme only.

| Preset | `border ǀ dim` min | `dim ǀ fill` min | own border ǀ own fill |
|---|---|---|---|
| `light` | 2.41:1 | 3.24:1 | 1.35:1 |
| `dark` | 2.95:1 | 3.80:1 | 1.29:1 |
| `high_contrast_light` | 2.41:1 | 3.24:1 | 1.35:1 |
| `high_contrast_dark` | 4.17:1 | 4.25:1 | 1.02:1 |

The sheet's fill separates it from the dim. **Its border is faint against its own fill,** and is not what tells the sheet apart.

## The toasts

A toast's title is drawn at the `title` role and its message at `body`, in the tokens' colors. See
[Toasts](../getting-started/04-toasts.md).
