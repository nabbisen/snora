# 1 — Install

Add snora and iced to your `Cargo.toml`. snora targets **iced 0.14** and
**Rust edition 2024**. The declared minimum supported Rust version is
**rustc ≥ 1.88**, which `iced` and `wgpu` require, and which snora's own code
needs too (it uses `let` chains, stable from 1.88).

*(Corrected 2026-11-28, from the 0.67 audit: this said snora's own code needs
only 1.85.)*

```toml
[dependencies]
iced  = { version = "0.14", features = ["tokio"] }
snora = "0.71"
```

You normally do **not** depend on `snora-core` directly. The `snora` crate
re-exports the vocabulary (`AppLayout`, `Toast`, `ToastPosition`,
`Dialog`, `Sheet`, `LayoutDirection`, …), so a single `use snora::…`
suffices. `ShortcutRoute` and `TargetRole`, the types `Shortcuts::routes()`
returns, are re-exported from `snora::keyboard` since 0.67. Before 0.67, code
that named them needed `snora-core`.

## Which crate should I depend on?

| Use case | Depend on |
|---|---|
| Building a typical application | `snora` only |
| Testing `update` state logic (no renderer needed) | `snora` only — `pub` fields on vocabulary types are directly assertable |
| Building an alternate engine or test double | `snora-core` directly (no iced) |
| Extending widget visuals | `snora-widgets` directly (rare; `snora` re-exports everything) |

Advanced users who want to depend on `snora-core` without iced can do so — the crate's only dependency is the optional `lucide-icons`. The `snora` umbrella crate is still the recommended path for applications.

## Optional features

| Feature | What it adds | When to enable |
|---|---|---|
| `widgets` | Prefab `app_header` / `app_side_bar` / `app_footer` / `app_tab_bar` / `app_breadcrumb` / `render_menu` / `icon_element`, and the five form controls (`snora::{checkbox, toggler, radio_group, select, slider}`). **On by default.** | You want a working app on screen quickly without writing chrome from scratch |
| `iced-default` | iced's own default features (the renderers, the windowing backends, `linux-theme-detection`). **On by default.** | Leave it on unless you name your own iced features; see [Engine-only build](#engine-only-build) |
| `design` | Snora Design: `snora::design` (tokens, the token-derived iced theme, the design primitives with `widgets`) | You want snora's tokens, presets and design components |
| `system-appearance` | `snora::system`: one subscription, `appearance_changes()`, that tells your application the system's colour scheme and whether the person asked for more contrast, and `SystemAppearance::resolve`, which turns that into an `Appearance` from your default. Brings `design`. **Recommended** for an application with a window. On Linux it adds the same D-Bus crates (`zbus`, through `mundy`) that iced's `linux-theme-detection` brings, with the three accepted advisories `RUSTSEC-2026-0370` to `-0372` | You want the person to set their light, dark or high-contrast preference once, in their system, and have your application agree. See [what follows the system](../guides/accessibility.md#what-follows-the-system-per-platform). Do not also read `iced::system::theme` |
| `lucide-icons` | `Icon::Lucide` variant + `snora::lucide` re-exports | You want the [Lucide icon set](https://lucide.dev/). **Your application must load the font** (`snora::lucide::LUCIDE_FONT_BYTES`): see [Icons](../guides/icons.md#iconlucide--the-curated-icon-set) |
| `svg-icons` | `Icon::Svg(PathBuf)` variant | You want to load custom SVG files at runtime |

Enable them on the `snora` line:

```toml
snora = { version = "0.71", features = ["lucide-icons"] }
```

When a feature is disabled the corresponding `Icon` variant does not
exist in the enum at all, so code that names it does not compile. `Icon`
is `#[non_exhaustive]` (0.67, RFC-142), so a `match` on it needs a `_` arm.
snora's own renderers have one too: it draws nothing, and through snora's
features it is never reached (a test fails if a variant lands there). It
could be reached only if some crate turned a variant's feature on in
`snora-core` alone. *(Corrected 2026-11-30, from the 0.68 coverage triage: this said there is no runtime
"feature missing" branch.)*

## Engine-only build

Applications that supply 100 % of their UI parts (header, sidebar,
footer, menu) and do not want the prefab widgets compiled in can opt
out:

```toml
snora = { version = "0.71", default-features = false }
```

In this configuration the `snora-widgets` crate is not pulled in,
`snora::widget` does not exist, and your build pays only for the
engine (`render`, overlay layers, toast lifecycle).

**This also turns off `iced-default`** (RFC-112), the feature that passes
iced's own defaults through, such as the renderers and windowing. An
application already has its own `iced` dependency, which supplies them, so
nothing changes for it. To choose iced's features yourself, see
[feature flags](../design/feature-flags.md#choosing-iceds-features-yourself-iced-default-rfc-112).

## Verify

```text
cargo build
```

If the build succeeds you are ready for [Hello, snora](02-hello-world.md).
