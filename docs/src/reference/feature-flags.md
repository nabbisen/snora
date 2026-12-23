# Feature flags

## Snora feature graph

```text
snora
  ├── (always)          snora-core          — iced-free vocabulary
  ├── (always)          snora-interaction   — the control, focus and overlay machinery
  ├── (feature=widgets) snora-widgets       — prefab iced elements
  │                       └── (feature=design) snora-design, snora-style — used internally
  ├── (feature=design)  snora-design        — iced-free design tokens
  │                     snora-style         — iced style bridge (RFC-055)
  └── (feature=system-appearance) design, and mundy — the system's scheme and contrast (RFC-144)
```

`widgets` and `design` are **independent** (RFC-055) — neither requires
the other. `snora-widgets` also takes `snora-style` as an optional
dependency (with `snora-design`), activated by its own `design` feature, because its own
prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style
themselves with it internally — not to re-export it; `snora_widgets::
design::{style, theme}` were removed in RFC-056. That edge does not
make `snora`'s `design` feature depend on `widgets`.

## Flags

One table; the [install page](../getting-started/01-install.md#optional-features) gives the default set and a link here.

| Flag | Default | Activates | When to turn it on |
|---|---|---|---|
| `widgets` | ✅ | `snora-widgets` crate; `snora::widget::*` re-exports: `app_header`, `app_side_bar`, `app_footer`, `app_tab_bar`, `app_breadcrumb`, `render_menu`, `icon_element`, the five form controls (`snora::{checkbox, toggler, radio_group, select, slider}`) and the text input (`snora::text_input`, from 0.74) | You want a working app on screen without writing the chrome yourself. Off only for an engine-only build that supplies its own element in every slot |
| `iced-default` | ✅ | iced's own default features, all eight of them (RFC-112): `wgpu` and `tiny-skia` (the renderers), `thread-pool`, `linux-theme-detection`, `x11` and `wayland` (the windowing), and `crisp` and `web-colors`, which snora turns on itself whatever you choose (see "Choosing iced's features yourself"). Also on `snora-interaction`, `snora-widgets` and `snora-style`. | Leave it on, unless you name your own iced features |
| `design` | ❌ | `snora-design` token crate; `snora-style` iced style bridge; `snora::design::*` re-exports: the token types (`Tokens`, `Palette`, `Typography` and the rest), `contrast`, `style`, `theme`, `control`, `render`, `responsive_render`, and, only when `widgets` is *also* on, `widget`, `button`, `card`, `notice`, `chip`, `progress`, `text_input` and the five form controls | You want snora's tokens, presets and design components |
| `system-appearance` | ❌ | `snora::system` (`appearance_changes`, `SystemAppearance`, `SystemContrast`): the system's color scheme and contrast, once and on each change. Brings `design`; adds the `mundy` dependency (on Linux the D-Bus crates that iced's `linux-theme-detection` brings, with `RUSTSEC-2026-0370` to `-0372`; leave both off and they are not in your graph). Independent of `widgets`. | You want the person to set their light, dark or high-contrast preference once, in their system, and have your application agree: see [what follows the system](../guides/accessibility.md#what-follows-the-system-per-platform). Do not also read `iced::system::theme` |
| `lucide-icons` | ❌ | `Icon::Lucide`; with `widgets` also on, the `snora::lucide` constants (`snora::lucide` does not exist without it). Independent of `design`. | You want the [Lucide icon set](https://lucide.dev/). **Your application must load the font** (`snora::lucide::LUCIDE_FONT_BYTES`): see [Icons](../guides/icons.md#iconlucide--the-curated-icon-set) |
| `svg-icons` | ❌ | `Icon::Svg`; iced svg feature. Independent of `design`. | You want to load your own SVG files at runtime |

When an icon feature is off, its `Icon` variant does not exist, so code that names it does not compile.

## Four expressible configurations (RFC-055)

`widgets` and `design` are independent flags, so all four combinations
are reachable (RFC-055 made `design` alone possible):

| `widgets` | `design` | What you get |
|---|---|---|
| ❌ | ❌ | Engine only — `AppLayout`, `render`, no prefab widgets, no design tokens |
| ✅ | ❌ | Today's default — engine + prefab widgets, no design tokens |
| ❌ | ✅ | Engine + design tokens, `design::render`/`design::responsive_render`, `design::style::*`; no prefab widgets |
| ✅ | ✅ | Both — everything, including the prefab-widget re-exports under `snora::design` |

No existing configuration lost a path; `design` alone is purely
additive.

*(Corrected 2026-11-28, from the 0.67 audit: the graph left out
`snora-interaction`, the default was given as `["widgets"]`, and the
`design` row's re-export list was partial.)*

## Key invariants

- **`design` stays opt-in** until binary-size and build-cost are measured
  with and without it. The default is `["widgets", "iced-default"]`
  (`iced-default` since 0.54, RFC-112); `design` is not in it. (RFC-054
  measured this from `binary-size.csv`'s 0.30.0 row: of the 50,176 bytes
  the `widgets`+`design` probe added over engine-only, 46,336 were
  `widgets`, so a consumer with no widget call sites could drop about 92%
  of it by dropping `widgets`. A figure of 0.30.0; the
  [size budget](binary-size-budget.md) holds today's.)
  *(Corrected 2026-11-30, from the 0.68 coverage triage: this said ~95%,
  which no measurement gives.)*
- **`widgets` compiles without `design`** — existing applications are
  unaffected by adding `snora-design`/`snora-style` to the workspace.
- **`design` compiles without `widgets`** (RFC-055) — the
  configuration `examples/responsive_body`'s intended reader could not
  previously reach.
- **`snora-design` has no iced dependency** — the token crate is always
  iced-free (CI gate Q3). Adding one would be a CI failure.
- **`snora-style` depends on `iced` and `snora-design` only** — in
  particular not `snora-core` (RFC-054/RFC-055): the style layer is
  structurally below the widget layer, not beside it.
- **Icon features are independent of `design`** — `lucide-icons` and
  `svg-icons` work with and without the design feature.
- **Engine-only builds remain green** — `snora --no-default-features
  --features iced-default` compiles with no widgets and no design. Without
  `iced-default`, your own `iced` dependency must supply a renderer and a
  windowing backend, as every application's does.
- **The default configuration (`widgets`, no `design`) compiles no
  style code** — `snora-style` stays an optional dependency of
  `snora-widgets`, gated by the same `design` feature as before
  extraction; proven by measurement, not just by the feature
  declaration (`size_probe_widgets` is byte-for-byte unchanged across
  RFC-055's extraction — measured in the RFC-055 review package).

## Choosing iced's features yourself (`iced-default`, RFC-112)

**The rule, stated once:** an iced feature that decides *how snora draws* is
snora's, and always on. A feature that decides *what draws, or where it runs*,
is the application's. So `web-colors` and `crisp` are always on, because every
contrast figure snora publishes was measured with them. Everything else iced
enables by default reaches it through `iced-default`, which is on by default.
A plain `cargo add snora` is unchanged.

To choose them yourself, for example to drop `linux-theme-detection` and the
`zbus` tree behind it, turn snora's defaults off and name iced's features on
your own line:

```toml
snora = { version = "0.75", default-features = false, features = ["widgets", "design"] }
iced  = { version = "0.14", default-features = false, features = [
    "wgpu", "tiny-skia", "thread-pool", "x11", "wayland",
] }
```

snora never chooses a renderer: the renderers you list are the ones you get.
CI proves this recipe from a consumer's position (`examples/opt_out_probe`).

**The one case that stops compiling:** `default-features = false` on `snora`,
`snora-widgets` or `snora-style`, *together with* an `iced` line of your own that
also turns iced's defaults off and names no windowing backend. winit then
refuses the platform. Add `iced-default` back, or name the features you want.

### Drawing in software only: a build with no GPU renderer (0.73)

**Supported.** Leave `wgpu` out of the list above, and iced draws with `tiny-skia` on the CPU. Then no graphics driver
can stop the application from starting. (On some software GPU drivers, such as llvmpipe on Debian 12 aarch64,
`iced_wgpu` 0.14 panics at start instead of falling back: a stikk report, 2026-12-15.)

```toml
snora = { version = "0.75", default-features = false, features = ["widgets", "design"] }
iced  = { version = "0.14", default-features = false, features = [
    "tiny-skia", "thread-pool", "x11", "wayland",
] }
```

**What CI checks, on every change** (`examples/gpu_free_probe`, `scripts/check-opt-out-probe.sh`):
- this build resolves with no `wgpu` and no `iced_wgpu` anywhere in its graph;
- it builds **and links**;
- **the drawing:** every drawn test of snora runs on `tiny-skia` as well as on `wgpu`, and a job checks that the two
  renderers draw the same elements. It checks the elements, not every pixel.

**What CI does not do:** open a window in this build. The window was opened once by hand, on X11, when this section was
written.

**Without a rebuild,** iced 0.14 reads `ICED_BACKEND` at start (`iced_renderer`'s `fallback.rs`). So
`ICED_BACKEND=tiny-skia` should choose software drawing on a default build. This is read from iced's source, and not
tested by snora.

## Cargo snippets

```toml
# Minimal (engine only)
snora = { version = "0.75", default-features = false }

# Default (layout + prefab widgets)
snora = { version = "0.75" }

# Design tokens + helpers, no prefab widgets (RFC-055)
snora = { version = "0.75", default-features = false, features = ["design"] }

# Widgets + design tokens
snora = { version = "0.75", features = ["widgets", "design"] }

# Widgets + design + Lucide icons
snora = { version = "0.75", features = ["widgets", "design", "lucide-icons"] }
```

## Token-only use (no iced dependency in your crate)

Use `snora-design` directly for a pure-Rust token library with no iced
dependency:

```toml
snora-design = { version = "0.75" }
```

This is useful for testing token values, computing contrast in a CLI tool,
or building an alternative renderer against the token vocabulary.

## Does the token surface churn?

See [Stability](../design/stability.md) for the contractual answer: `Tokens`,
`Palette`, and the rest of the token/style-bridge surface are under an
additive-only covenant, with one narrow accessibility-repair exception.
