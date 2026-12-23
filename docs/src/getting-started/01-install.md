# 1 — Install

Add snora and iced to your `Cargo.toml`. snora targets **iced 0.14** and
**Rust edition 2024**. The declared minimum supported Rust version is
**rustc ≥ 1.88**, which `iced` and `wgpu` require, and which snora's own code
needs too (it uses `let` chains, stable from 1.88).

*(Corrected 2026-11-28, from the 0.67 audit: this said snora's own code needs
only 1.85.)*

```toml
[dependencies]
iced  = "0.14"
snora = "0.75"
```

**snora runs your application on iced's `tokio` executor,** so you need not name one. It is kept on purpose: under
`tokio` a task that panics does not stop your application's other tasks and subscriptions, while on iced's
`thread-pool` each panicking task kills a worker thread for good, until the application stops updating with no message
(measured, RFC-154). So `iced::time::every` is available, and another executor, such as `smol`, cannot be chosen. If your
own code awaits `tokio` APIs, you may name `tokio` on your `iced` line as well; nothing changes.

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

The default is `["widgets", "iced-default"]`: the prefab widgets, and iced's own default features (the renderers, the
windowing backends and the rest). Everything else is opt-in, on the `snora` line:

```toml
snora = { version = "0.75", features = ["design", "lucide-icons"] }
```

The six features are `widgets`, `iced-default`, `design`, `system-appearance`, `lucide-icons` and `svg-icons`. What each
one adds, and when to turn it on, is in one table on the [feature flags](../reference/feature-flags.md#flags) page.
`lucide-icons` asks one thing more of you: **your application must load the font** (`snora::lucide::LUCIDE_FONT_BYTES`;
see [Icons](../guides/icons.md#iconlucide--the-curated-icon-set)).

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
snora = { version = "0.75", default-features = false }
```

In this configuration the `snora-widgets` crate is not pulled in,
`snora::widget` does not exist, and your build pays only for the
engine (`render`, overlay layers, toast lifecycle).

**This also turns off `iced-default`** (RFC-112), the feature that passes
iced's own defaults through, such as the renderers and windowing. An
application already has its own `iced` dependency, which supplies them, so
nothing changes for it. To choose iced's features yourself, see
[feature flags](../reference/feature-flags.md#choosing-iceds-features-yourself-iced-default-rfc-112).

## Verify

```text
cargo build
```

If the build succeeds you are ready for [Hello, snora](02-hello-world.md).
