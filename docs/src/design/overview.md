# Snora Design — Overview

Snora is not becoming a general widget component framework. Snora remains
a small layout and overlay framework for iced-based desktop applications.

By default, snora positions and stacks: applications supply content and
styling, and snora's own chrome carries only the minimum needed to be
legible.

When the optional `design` feature is active, Snora Design additionally
supplies a coherent visual default for the surfaces snora itself renders
— chrome, overlays, and notification surfaces — derived from tokens the
application owns and may replace. Applications still own their domain
behavior, complex widgets, validation, data presentation, navigation, and
final brand identity.

**Surface coverage.** Chrome colors follow the emitted theme automatically: the prefab widgets read iced's
palette. The dialog card, the modal dim (`snora::design::render`, RFC-039) and chrome spacing and radius
(`snora::design::widget::*`, RFC-040) are token-derived, but not automatically: each requires calling the
corresponding `design`-gated entry point instead of its unstyled `snora::render` / `snora::widget::*` counterpart,
per the compatibility promise below. `Tokens` also carries elevation (RFC-144 step 1): `elevation.shadow_alpha`,
the alpha of a raised surface's shadow (`0.0` in the high-contrast presets).

**Compatibility promise, as asserted.** `design` changes nothing unless you
call it. Without it, snora's **composition** is unchanged: layer order,
which surfaces materialise, how they dismiss, and how they mirror. That is
asserted by `render_semantics.rs`, which must pass unmodified. Default-path
**appearance** does change, but only by an accepted RFC that the minor's
migration guide names (0.42's toast colors and 0.52's label sizes, for
example). The skeleton remains the default; the coherent appearance above is
what activating the feature buys.

*(Corrected 2026-10-19, RFC-110. This said snora's rendered output is "unchanged
from v0.25" with `design` inactive, as "a guarantee, not an aspiration". It has
not been true since at least 0.42.0, when the toast colors changed on the default
path, and no release amended it until this correction.)*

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
- **Pilot button helpers** (`snora::design::button`) — `primary`, `secondary`,
  `ghost`, `danger`, and their `*_maybe` disabled-state variants.
- **Pilot card helpers** (`snora::design::card`) — `surface`, `raised`,
  `selected`.

## What it does not do

- Replace iced's `Theme` or the snora layout engine.
- Guarantee that arbitrary app content is accessible (see
  [Accessibility checklist](../contributing/accessibility-checklist.md)).
- Provide field widgets, validation, data tables, charts, or domain-specific widgets.
  (It does provide five form controls the keyboard can reach: `checkbox`, `toggler`,
  `radio_group`, `select` and `slider`, from 0.65, and a `text_input` from 0.74.)
- Apply OS contrast or reduced-motion settings automatically. (The opt-in `system-appearance` feature
  reports the system's color scheme and its "more contrast" setting, and your application chooses the
  preset: see [Accessibility](../guides/accessibility.md). Reduced motion is not read.)

## Three usage paths

**Minimal** — no design feature; iced's default theme only:

```toml
snora = { version = "0.75", default-features = false }
```

**Default** — snora's existing layout + prefab widgets, no design tokens:

```toml
snora = { version = "0.75" }   # default = ["widgets", "iced-default"]
```

**Design** — layout + widgets + Snora Design tokens and helpers:

```toml
snora = { version = "0.75", features = ["widgets", "design"] }
```

For the full feature flag reference see [Feature flags](../reference/feature-flags.md).

## Record

What happened, kept as it was written. The text above is the current one.

### Surface coverage, release by release (0.26 to 0.69)

Surface coverage arrives incrementally. As of v0.26.0, chrome colors
follow the emitted theme automatically — the prefab widgets already read
iced's palette. As of v0.27.0, the dialog card, the modal dim
(`snora::design::render`, RFC-039), and chrome spacing/radius
(`snora::design::widget::*`, RFC-040) are also token-derived — but not
automatically: each requires calling the corresponding `design`-gated
entry point instead of its unstyled `snora::render` /
`snora::widget::*` counterpart, per the compatibility promise below.
Elevation was out of scope in that milestone. Since 0.69 (RFC-144 step 1),
`Tokens` carries one: `elevation.shadow_alpha`, the alpha of a raised
surface's shadow (`0.0` in the high-contrast presets).
