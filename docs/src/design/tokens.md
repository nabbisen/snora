# Design tokens

A `Tokens` struct is the top-level bundle of design decisions. It groups
spacing, typography, radius, focus, and a semantic color palette into one
value an application stores and passes to helpers.

## Structure

```rust,ignore
{{#include ../../../examples/book_snippets/src/listings.rs:tokens_structure}}
```

`Tokens` and `Palette` are `#[non_exhaustive]` — new fields can be added in
future minor releases without breaking downstream code. So is
`TargetTokens`. The other token sub-types (`Spacing`, `Radius`,
`Typography`, `FocusTokens`) are constructible by struct literal and are not
marked `#[non_exhaustive]`.
(**From 0.75, a literal of `FocusTokens` must still name the deprecated `ring_color` until 0.78**, and says so as a warning:
build one by copying a preset's `focus` and setting its fields, `let mut focus = Tokens::light().focus;`. The ring's color is
`palette.focus`.)

This entire surface is under a contractual additive-only covenant — see
[Stability](stability.md) for what is and is not frozen.

## The palette's text level (0.62)

`Palette::text_contrast` is the contrast level the palette's text is held to:
`TextContrast::Aa` (4.5:1) or `TextContrast::Aaa` (7:1), WCAG 1.4.3 and 1.4.6
(RFC-129).

| Preset | `text_contrast` |
|---|---|
| `light`, `dark`, `soft_light`, `soft_dark` | `Aa` |
| `light_aaa`, `dark_aaa`, `high_contrast_light`, `high_contrast_dark` | `Aaa` |

- **It is the level snora holds every hovered and pressed label to.** A state's shift is
  chosen so that the label stays at that level on every neutral surface.
- **It is not a certificate of the resting colors.** Change `accent` on `light_aaa` and the
  field still says `Aaa`: snora's states aim at 7:1, and the resting accent is what you
  chose. Lowering it is your explicit act: `palette.text_contrast = TextContrast::Aa`.
- **It lives on the palette,** so `tokens.palette = Tokens::light_aaa().palette` brings the
  level with the colors.
- **There is no `Default`.** A palette starts from a preset, which sets the level of its own
  colors.

## Picking a preset

```rust,ignore
{{#include ../../../examples/book_snippets/src/tokens.rs:tokens_picking_a_preset}}
```

## Customizing

Fields are `pub` — mutate what you need after cloning a preset:

```rust,ignore
{{#include ../../../examples/book_snippets/src/tokens.rs:tokens_customizing}}
```

**When you change a color, check the palette.** `Palette::check()` (0.69) measures every pair
the palette declares (its text, boundary and focus colors, each on the surfaces it is meant for): text at
the palette's own [level](#the-palettes-text-level-062), **the focus color at 4.5:1 (from 0.75; it was 3:1)**, the rest at 3:1. It returns a `PaletteReport`
that names each pair that falls short. It changes nothing: warn, refuse or accept, as your application needs.

```rust,ignore
{{#include ../../../examples/book_snippets/src/tokens.rs:tokens_reverify_contrast}}
```

- **It does not cover** hovered and pressed states, or the dim behind a dialog. snora's own tests hold those for the
  presets, not for a palette it has never seen. **The focus ring's color is `palette.focus` (from 0.75), and it is covered:** the color
  `check` approves is the color drawn, and a focus color under 4.5:1 is reported (it was drawn as black or white before, and nothing said
  so). `FocusTokens::ring_color` is deprecated since 0.75 and removed in 0.78: it is no longer drawn.
- For a pair of your own, such as your text on your card, use
  `snora::design::contrast::contrast_ratio(text, background)`.

## Storing tokens in application state

Because `view()` borrows from `&self`, store `Tokens` in your state struct
rather than constructing them inline in `view()`:

```rust,ignore
{{#include ../../../examples/book_snippets/src/tokens.rs:tokens_storing_in_state}}
```
