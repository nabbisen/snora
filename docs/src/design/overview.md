# Snora Design overview

snora is a small layout and overlay framework for iced desktop applications, and not a general widget library. By default it
positions and stacks, and its own chrome carries only what it needs to be legible.

**The optional `design` feature adds a coherent look** for the surfaces snora draws (chrome, overlays, toasts, controls),
derived from tokens your application owns and may replace. Your application still owns its domain behavior, complex widgets,
validation, data presentation, navigation and brand.

**What follows your tokens, and when.** The colors of the prefab chrome follow the `iced::Theme`, so
[`snora::design::theme`](theme.md) reaches them. The dialog's card, the dim and the toasts follow the tokens when you call
`snora::design::render` ([engine surfaces](engine-surfaces.md)). The chrome's spacing, corners and text sizes follow them when you
call `snora::design::widget::*` ([chrome geometry](chrome-geometry.md)). Elevation is one token, `elevation.shadow_alpha`: the
strength of a raised surface's shadow (`0.0` in the high-contrast presets).

**`design` changes nothing unless you call it.** Turning the feature on leaves an application that calls `snora::render` and
`snora::widget::*` as it was. What the default path looks like can change from release to release, and the release's
[migration guide](../guides/migrations.md) says so.

Enabled via the `design` feature (opt-in; the default is `["widgets", "iced-default"]`).

## What it provides

- **`snora-design` crate** — iced-free vocabulary: `Tokens`, `Palette`,
  `Color`, `Spacing`, `Typography`, `Radius`, `FocusTokens`, and the
  `Tone` / `Density` variant enums.
- **Eight built-in token presets** — `light`, `dark`, `light_aaa`, `dark_aaa`,
  `high_contrast_light`, `high_contrast_dark`, `soft_light`, `soft_dark` (all listed by
  `Tokens::presets()`) — each with verified WCAG AA contrast, and the `_aaa` and
  high-contrast presets at AAA for text ([AAA presets](aaa-presets.md)).
- **iced style bridge** (`snora::design::style`) — maps tokens to
  `iced::widget::button::Style` and `iced::widget::container::Style`.
- **Button helpers** (`snora::design::button`) — `primary`, `secondary`,
  `ghost`, `danger`, and their `*_maybe` disabled-state variants.
- **Card helpers** (`snora::design::card`) — `surface`, `raised`,
  `selected`.
- **[Notices](notices.md), [chips](chips.md), [progress](progress.md) and the [form controls](../guides/form-controls.md)** in the
  tokens' colors, and `control`, for a control of your own content ([Buttons](buttons.md#using-the-raw-style-bridge)).
- **[Text size and target size](text-and-target-size.md)** a reader can choose.

## What it does not do

- Replace iced's `Theme` or the snora layout engine.
- Guarantee that arbitrary app content is accessible (see
  [Accessibility checklist](../contributing/accessibility-checklist.md)).
- Provide field widgets, validation, data tables, charts, or domain-specific widgets.
  (It does provide five form controls the keyboard can reach: `checkbox`, `toggler`,
  `radio_group`, `select` and `slider`, and a `text_input`.)
- Apply OS contrast or reduced-motion settings automatically. (The opt-in `system-appearance` feature
  reports the system's color scheme and its "more contrast" setting, and your application chooses the
  preset: see [Following the system's appearance](../guides/system-appearance.md). Reduced motion is not read.)

## Three usage paths

**Minimal** — the engine only, with no prefab widgets and no design:

```toml
snora = { version = "0.79", default-features = false }
```

**Default** — snora's existing layout + prefab widgets, no design tokens:

```toml
snora = { version = "0.79" }   # default = ["widgets", "iced-default"]
```

**Design** — layout + widgets + Snora Design tokens and helpers:

```toml
snora = { version = "0.79", features = ["widgets", "design"] }
```

For the full feature flag reference see [Feature flags](../reference/feature-flags.md).
