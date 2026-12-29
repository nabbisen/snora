# Feature flags

## Snora feature graph

```text
snora
  ├── (always)          snora-core          — iced-free vocabulary
  ├── (always)          snora-interaction   — the control, focus and overlay machinery
  ├── (feature=widgets) snora-widgets       — prefab iced elements
  │                       └── (feature=design) snora-design, snora-style — used internally
  ├── (feature=design)  snora-design        — iced-free design tokens
  │                     snora-style         — iced style bridge
  └── (feature=system-appearance) design, and mundy — the system's scheme and contrast
```

`widgets` and `design` are **independent**: neither requires
the other. `snora-widgets` also takes `snora-style` as an optional
dependency (with `snora-design`), activated by its own `design` feature, because its own
prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style
themselves with it internally. That edge does not
make `snora`'s `design` feature depend on `widgets`.

## Flags

One table; the [install page](../getting-started/01-install.md#optional-features) gives the default set and a link here.

| Flag | Default | Activates | When to turn it on |
|---|---|---|---|
| `widgets` | ✅ | `snora-widgets` crate; `snora::widget::*` re-exports: `app_header`, `app_side_bar`, `app_footer`, `app_tab_bar`, `app_breadcrumb`, `render_menu`, `icon_element`, the five form controls (`snora::{checkbox, toggler, radio_group, select, slider}`) and the text input (`snora::text_input`) | You want a working app on screen without writing the chrome yourself. Off only for an engine-only build that supplies its own element in every slot |
| `iced-default` | ✅ | iced's own default features, all eight of them: `wgpu` and `tiny-skia` (the renderers), `thread-pool`, `linux-theme-detection`, `x11` and `wayland` (the windowing), and `crisp` and `web-colors`, which snora turns on itself whatever you choose (see "Choosing iced's features yourself"). Also on `snora-interaction`, `snora-widgets` and `snora-style`. | Leave it on, unless you name your own iced features |
| `design` | ❌ | `snora-design` token crate; `snora-style` iced style bridge; `snora::design::*` re-exports: the token types (`Tokens`, `Palette`, `Typography` and the rest), `contrast`, `style`, `theme`, `control`, `render`, `responsive_render`, and, only when `widgets` is *also* on, `widget`, `button`, `card`, `notice`, `chip`, `progress`, `text_input` and the five form controls | You want snora's tokens, presets and design components |
| `system-appearance` | ❌ | `snora::system` (`appearance_changes`, `SystemAppearance`, `SystemContrast`): the system's color scheme and contrast, once and on each change. Brings `design`; adds the `mundy` dependency (on Linux the D-Bus crates that iced's `linux-theme-detection` brings, with `RUSTSEC-2026-0370` to `-0372`; leave both off and they are not in your graph). Independent of `widgets`. | You want the person to set their light, dark or high-contrast preference once, in their system, and have your application agree: see [what follows the system](../guides/system-appearance.md). Do not also read `iced::system::theme` |
| `lucide-icons` | ❌ | `Icon::Lucide`; with `widgets` also on, the `snora::lucide` constants (`snora::lucide` does not exist without it). Independent of `design`. | You want the [Lucide icon set](https://lucide.dev/). **Your application must load the font** (`snora::lucide::LUCIDE_FONT_BYTES`): see [Icons](../guides/icons.md#iconlucide--the-curated-icon-set) |
| `svg-icons` | ❌ | `Icon::Svg`; iced svg feature. Independent of `design`. | You want to load your own SVG files at runtime |

When an icon feature is off, its `Icon` variant does not exist, so code that names it does not compile.

## The four configurations

`widgets` and `design` are independent flags, so all four combinations
work:

| `widgets` | `design` | What you get |
|---|---|---|
| ❌ | ❌ | Engine only — `AppLayout`, `render`, no prefab widgets, no design tokens |
| ✅ | ❌ | The default — engine + prefab widgets, no design tokens |
| ❌ | ✅ | Engine + design tokens, `design::render`/`design::responsive_render`, `design::style::*`; no prefab widgets |
| ✅ | ✅ | Both — everything, including the prefab-widget re-exports under `snora::design` |

## What is held

- **`design` is opt-in,** and changes nothing until you call it. Turning a feature on that you do not call costs about nothing in
  the binary: see [what these numbers mean for your application](binary-size-budget.md#what-these-numbers-mean-for-your-application).
- **`widgets` compiles without `design`,** and then no style code is compiled at all. **`design` compiles without `widgets`.**
- **`snora-design` has no iced dependency,** and `snora-style` depends on `iced` and `snora-design` only. CI checks both.
- **The icon features are independent of `design`.**
- **An engine-only build works:** `snora --no-default-features --features iced-default` compiles with no widgets and no design.
  Without `iced-default`, your own `iced` dependency must supply a renderer and a windowing backend, as every application's does.

## Choosing iced's features yourself (`iced-default`)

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
snora = { version = "0.78", default-features = false, features = ["widgets", "design"] }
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

### Drawing in software only: a build with no GPU renderer

**Supported.** Leave `wgpu` out of the list above, and iced draws with `tiny-skia` on the CPU. Then no graphics driver
can stop the application from starting. (On some software GPU drivers, such as llvmpipe on Debian 12 aarch64,
`iced_wgpu` 0.14 panics at start instead of falling back.)

```toml
snora = { version = "0.78", default-features = false, features = ["widgets", "design"] }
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
snora = { version = "0.78", default-features = false }

# Default (layout + prefab widgets)
snora = { version = "0.78" }

# Design tokens + helpers, no prefab widgets
snora = { version = "0.78", default-features = false, features = ["design"] }

# Widgets + design tokens
snora = { version = "0.78", features = ["widgets", "design"] }

# Widgets + design + Lucide icons
snora = { version = "0.78", features = ["widgets", "design", "lucide-icons"] }
```

## Token-only use (no iced dependency in your crate)

Use `snora-design` directly for a pure-Rust token library with no iced
dependency:

```toml
snora-design = { version = "0.78" }
```

This is useful for testing token values, computing contrast in a CLI tool,
or building an alternative renderer against the token vocabulary.

## Does the token surface churn?

See [Stability](../design/stability.md) for the contractual answer: `Tokens`,
`Palette`, and the rest of the token/style-bridge surface are under an
additive-only covenant, with one narrow accessibility-repair exception.
