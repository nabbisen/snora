# High contrast

Snora Design ships two high-contrast presets that exceed WCAG AA for all
mandatory text pairs — `high_contrast_light` and `high_contrast_dark`.

## When to offer high contrast

Offer a high-contrast toggle when your application targets users who rely on
strong visual separation: users with low vision, users who work in bright
environments, or users who explicitly request higher contrast from OS settings.

Snora Design does not detect OS contrast preferences by itself. Preference
detection is the application's responsibility; with the opt-in
`system-appearance` feature, snora tells the application what the system said
(one value: the color scheme and "more contrast", each with "no preference"),
and the application decides what to draw: `SystemAppearance::resolve` turns
"more contrast" into `ContrastLevel::High`. See
[Following the system's appearance](../guides/system-appearance.md).

## What the presets guarantee

Every built-in high-contrast palette passes all of the following pairs at
`>= 7:1` for primary text and `>= 4.5:1` for all mandatory status pairs:

| Pair | Light HC | Dark HC |
|---|---|---|
| `text_primary` on `background` | 21:1 | 21:1 |
| `text_secondary` on `background` | 17:1 | 17:1 |
| `accent_text` on `accent` | 10:1 | 12:1 |
| `danger_text` on `danger` | 9:1 | 10:1 |
| `focus` on `background` | 10:1 | 21:1 |

These ratios are verified by the automated contrast test suite
(`cargo test -p snora-design`) and must not regress.

## Characteristic differences from light/dark

- **Borders are solid black / solid white.** The `border` role is `#000000`
  (light HC) or `#FFFFFF` (dark HC): 21:1 against the page and `surface`, and
  19.80:1 against `high_contrast_dark`'s `surface_raised`.
- **Surfaces nearly collapse to a single background.** `background` and
  `surface` are the same color; `surface_raised` is too in
  `high_contrast_light`, and is `#0a0a0a` in `high_contrast_dark`.
  Separation comes from borders, not shading. **An element of your own with neither has
  none:** give it a border in the `border` role, as snora gives a progress bar's track.
- **Focus ring is thicker.** `FocusTokens.ring_width` is `3.0` in the
  high-contrast presets versus `2.0` in light/dark.

## Customizing within high contrast

If you replace palette roles in a high-contrast preset, run the contrast
verification in your own tests:

```rust,ignore
{{#include ../../../examples/book_snippets/src/high_contrast.rs:high_contrast_custom_verification}}
```

## Visual fit checklist (high contrast)

When testing under a high-contrast preset in the workbench:

- All card borders must be clearly visible.
- All swatch backgrounds must be visually distinct.
- Button text must meet 7:1 at rest, hovered and pressed (snora tests this on
  the drawn pixels).
- A disabled control must still be readable: a button's, a chip's or a form control's label, its edge or mark at 3:1, and a slash.
  **A disabled `text_input` of iced's, used directly, is the exception:** its value reads 1.02 to 1.35:1 ([theme](theme.md)).
- The focus ring must be visible when tabbing through controls. It is 3 px
  wide here and sits 2 px off the control (its outer edge 5 px out), so it never
  covers the control or a `button::link`'s underline.
