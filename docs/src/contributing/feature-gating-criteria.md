# Feature-gating criteria

## Supported feature combinations (CI matrix)

**The supported combinations are the rows of `ci.yaml`'s `feature-matrix` job.** It runs `cargo check` on each (with `-D warnings`), on
every push to `main` and every pull request, and on the engine-only, design-only and icons-without-widgets rows also the
tests and doc-tests that show what the combination does not have. This page does not copy the list, because a copy has drifted twice.
What the rows cover, in summary:

- `snora` by default, with `--all-features`, and engine-only (`--no-default-features --features iced-default`);
- `widgets` alone, and with each icon feature;
- `design` alone, with `widgets`, and with `widgets` and each icon feature;
- `system-appearance` alone, and with `widgets`;
- `snora-interaction` with and without its default features.

**Every `--no-default-features` row also turns on `iced-default`** (RFC-112). Without it the build has no renderer
and no windowing, and winit refuses to compile; an application's own `iced` line normally supplies them.

**`lucide-icons` and `svg-icons` are mostly about `widgets`, not only about it.** Without `widgets` they still add
the `Icon::Lucide` and `Icon::Svg` variants to `snora-core` (reachable as `snora::Icon`), and `svg-icons` still turns
on iced's `svg`. Drawing those variants is `snora-widgets`' job, so the matrix tests each icon feature with
`widgets`, not alone (see RFC-014-D for the v2 icon-gating policy).

## When to introduce per-widget feature gates

Snora's current widget feature gating is **coarse**: a single
`widgets` feature on the `snora` crate switches the entire
`snora-widgets` set on or off. There is no `widget-tab-bar` /
`widget-breadcrumb` / `widget-header` distinction.

This page records the criteria that would justify revisiting that
decision and introducing per-widget feature gates. **Do not split
the `widgets` feature into multiple features unless two or more of the
indicators below apply, or indicator 3 alone does** (the rule the status table below uses).

## Background

The wider the feature matrix, the more combinations have to compile,
test, and stay coherent in documentation. Five widgets with five
toggleable features yields 32 combinations; ten widgets, 1024. Each
combination is a potential bug surface (one widget references
another's helper, breaks when the helper is gated out) and a piece
of documentation surface (which combinations are supported, which
are not).

We accepted the cost of *one* on/off (`widgets`) because engine-only
builds are a real, named use case. We deferred everything finer.

## Indicators that justify revisiting

If two or more of these become true, open a discussion to introduce
per-widget feature gates.

### 1. Compile time grows past acceptable

**Threshold:** `cargo build -p snora-widgets` from cold cache
exceeds **30 seconds on a developer's machine of average specs**
(8-core laptop, SSD, 16 GB RAM, no other heavy work).

**How to measure it:**

```bash
cargo clean -p snora-widgets --release   # without --release the clean misses the release profile, and the build is a no-op
cargo build -p snora-widgets --release   # timed
```

**What it has to be read against is the marginal cost:** `snora-widgets` alone, with its dependencies built. Per-widget gating can
reduce only that. It cannot reduce iced's closure, which every snora application pays with or without a widget.

| Measured 2026-09-12, on a 16-core desktop with 60 GB of RAM | Value | Against 30 000 ms |
|---|---|---|
| **Marginal** | ~0.2 s (181 to 222 ms over four runs) | about 150 times under |
| Cold closure, the release profile cleaned first | 29 523 ms | about at it, on a machine faster than the reference one |

**Not met, by about 150 times.** The threshold's size fits the second quantity and its purpose the first. Restating it is the
owner's decision, and at this margin it changes nothing.

`build_widgets_ms` in [`compile-time.csv`](../reference/build-cost-budget/compile-time.csv) is **not** this indicator: it is a cold
build of iced's whole closure on a shared CI runner, and it varies by 36 to 60 % between releases on its own.

### 2. Binary size measurably increases for engine-only consumers

**Threshold:** `widgets_diff_bytes` exceeds **150 KiB (153,600 B) stripped** on
Linux x86_64, the figure `binary-size.yaml` warns at.

Reasoning: at a small absolute size the noise from iced itself
swamps any saving. The threshold reflects "noticeable in a
discriminating distribution" rather than "the largest possible
absolute saving".

**How to measure:** `widgets_diff_bytes` in [`binary-size.csv`](../reference/binary-size-budget/binary-size.csv), one row per release. It
is the difference between two probe applications that call widgets and do not; the [binary-size budget](../reference/binary-size-budget.md)
says why a build with the feature merely turned on would measure nothing. The current value is in the [status table](#current-status)
and only there.

### 3. A widget gains a heavy optional dependency

**Threshold:** any single widget pulls in a crate larger than
**500 KB compiled** that is not already required by the rest of
`snora-widgets`.

Examples that would qualify (none have shipped):

- A `markdown_view` widget pulling in a markdown parser.
- A `data_table` widget pulling in a sortable-table or virtualized-list crate.
- A `chart` widget pulling in `plotters`.

When this happens, the widget should ship behind its own feature
flag *immediately* — that is the only way users who do not need
it can avoid paying for it. Do not wait for two indicators.

This is the only indicator that, taken alone, justifies a new
feature gate. The others require corroboration.

### 4. A widget needs a new platform-specific dependency

**Threshold:** any single widget links a system library that the
rest of snora does not (e.g. `libnotify` for desktop notification
fallback, a system clipboard binding beyond what iced provides).

Reasoning: optional system bindings are exactly what feature flags
are for. Engine-only builds and CI cross-compile builds need to
opt out cleanly.

### 5. A widget category is requested for distinct opt-in

**Threshold:** at least **three independent applications** in the
field tell us they want a specific subset of widgets without the
rest. "I only use the chrome widgets, not navigation" or "I only
want icons and menus, no tab bar".

Reasoning: this is the user-experience signal that the coarse gate
no longer matches actual usage patterns. It is a soft indicator —
two reports could be a coincidence; three suggests a structural
mismatch.

## What "revisiting" looks like

If the criteria justify per-widget gates, the work is:

1. Add features named after their widget (`widget-header`,
   `widget-sidebar`, `widget-tab-bar`, …) to `snora-widgets/Cargo.toml`.
2. Gate each module declaration in `snora-widgets/src/lib.rs` with
   `#[cfg(feature = "widget-X")]`.
3. Make the existing `widgets` feature on `snora` enable all of
   them, so the *default* user experience is unchanged.
4. Document the new features in the table of `docs/src/reference/feature-flags.md`.
5. Bump the minor version (these are additive features).

The `widgets` umbrella feature should remain. We never want users
who do not care about the partition to face a long feature list.

## What this document is not

This is not a checklist that *forces* a split when an indicator is
met. It is a list of inputs to a judgment call. If compile time
grows but the cause is a transitive iced bump that affects all
crates equally, splitting widget features will not help; the right
fix is elsewhere. Indicators trigger a discussion, not a refactor.

## Current status

*Snora 0.79.0, re-derived 2027-01-01 (RFC-062); indicator 2 was read after the tag.*

**Every row states a measured value against its threshold and whether
the threshold is met.**

| Indicator | Threshold | Current | Met? |
|---|---|---|---|
| 1. Compile time | 30 000 ms, developer machine, cold | **~0.2 s marginal** (2026-09-12), about 150× under. The cold closure, 29 523 ms on the same machine, is iced's and is paid with or without a widget | **No** |
| 2. Binary size | 150 KiB (153,600 B) stripped (`widgets_diff_bytes`) | **126,080 B (~123 KiB)**, from `binary-size.csv`'s 0.79.0 row, read back after the tag. **82.1% of the 153,600 B bar**. It moved **−1,152 B** from 0.78.0's 127,232, a clean comparison (rustc 1.101.0, `ubuntu-latest` in both rows): `engine_bytes` rose 145,408 and `widgets_bytes` rose 144,256. (`design_bytes` rose 145,024, and `design_diff_bytes` is 15,872, from 15,104: noted, not an indicator.) Earlier releases are in the CSV | **No** |
| 3. Heavy optional dep | >500 KB compiled crate, not already shared | None — re-checked for 0.79.0 against the manifests: they name no new third-party crate since 0.78.0; the overlays' changes (RFC-165, RFC-166) are snora's own code. 0.72's opt-in `system-appearance` brings, on Linux, the D-Bus crates iced's own theme detection already uses (`zbus` through `mundy` under `iced_winit`): in the default build nothing new is compiled for it, and an application that turned iced's theme detection off compiles them for this feature alone. | **No** |
| 4. Platform-specific dep | Any system library not already required | None — re-checked for 0.79.0: `Cargo.lock` changed since 0.78.0 in snora's own versions, and in `zbus` 5.19.3 and `zvariant` 5.15.3 (`RUSTSEC-2026-0740`, `-0741`, `-0752`), which link no system library. `system-appearance` links no system library: `cargo tree -p snora -e normal` lists the same four `-sys` crates with and without it | **No** |
| 5. Field requests | Three independent applications | None received | **No** |

**No indicator is met, and that is now measured rather than open.**
The trigger needs two or more; it has none. See
[design decisions § coarse `widgets` feature gate](design-decisions.md#why-widget-feature-gating-is-coarse-not-per-widget)
for the full not-fired statement.

The [release checklist](release-process.md#release-checklist) re-evaluates this table at every cut.

## Icon and asset feature policy

The icon feature policy is intentionally separate from the widget-splitting
criteria above. It is documented in `docs/src/guides/icons.md` (the
"Why icons are feature-gated" section). Key rules:

- `Icon::Text` is always available (no feature flag).
- `lucide-icons` and `svg-icons` are optional. Without `widgets` they add only the `Icon` variants (and, for
  `svg-icons`, iced's `svg`); drawing them is `snora-widgets`' job.
- Adding a new icon ecosystem (a third icon pack) requires an RFC and
  evidence of repeated demand.
- Raster asset helpers are application responsibility.
