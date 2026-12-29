# Architecture overview

Snora is six crates with a strict dependency direction. `snora-core`
and `snora-design` are independent, iced-free leaves; `snora-style`
depends only on `snora-design` and `iced`; `snora-interaction` (how the
reader operates snora: the focusable control, focus, Escape, covered
layers) depends on `iced`, `iced_core` and `iced_graphics` and is internal (RFC-116; named
`snora-control` until 0.57, whose last release is a deprecation notice);
`snora-widgets` depends on `snora-core`, `snora-interaction`, `iced` and `iced_core`, and on
`snora-design` and `snora-style` behind its own `design` feature; `snora` depends on
`snora-core`, `snora-interaction`, `iced` and `iced_runtime`
always and on the other three behind its `widgets` / `design` features
— independently of each other (RFC-055). Two more are optional: `lucide-icons`, in `snora-core` and
`snora-widgets`, behind the feature of that name; and `mundy`, in `snora`, behind `system-appearance`.

```text
your application
       │
       ▼
   snora                    (engine — depends on iced)
       │
       ├──► snora-core      (vocabulary — no iced dependency)
       │
       ├──► snora-design    (design tokens — no iced dependency; opt-in)
       │
       ├──► snora-style     (iced style bridge — opt-in, independent of widgets)
       │        │
       │        └──► snora-design
       │
       ├──► snora-interaction (pointer, keyboard, focus — internal, always present; iced, iced_core and iced_graphics only)
       │
       └──► snora-widgets   (optional, prefab UI parts — depends on iced)
                │
                ├──► snora-core
                ├──► snora-interaction
                ├──► snora-design  (opt-in, when its own `design` feature is on)
                └──► snora-style   (opt-in, the same feature)
```

Applications normally depend on a single crate, `snora`, which
re-exports the vocabulary from `snora-core`, (when its `widgets`
feature is enabled, the default) the prefab widgets from
`snora-widgets`, and (when its `design` feature is enabled, opt-in,
independent of `widgets`) the design tokens and iced style bridge from
`snora-design` and `snora-style`.

## `snora-core` — vocabulary

This crate owns the **shape of the conversation** between an
application and a renderer. Among what it contains:

- `AppLayout<Node, Message>` — the data structure describing what
  should be on screen.
- Vocabulary enums — `LayoutDirection`, `Edge`, `ToastIntent`,
  `ToastLifetime`, `ToastPosition`, `SheetEdge`, `SheetSize`, `Icon`, and
  the rest listed on the [vocabulary page](vocabulary.md).
- Plain-data overlay types — `Dialog<Node, Message>`,
  `Sheet<Node, Message>`, `Menu`, `MenuItem`, `MenuAction`,
  `SideBar`, `SideBarItem`, `Toast`.

`snora-core` has zero dependency on iced. It is, in principle, a
candidate for being driven by an alternative engine (a test double,
a WGPU frontend, an HTML renderer).

## `snora-widgets` — optional prefab widgets

This crate owns the **visuals of the prefab parts** — the bordered
header bar, the icon-rail sidebar, the chrome-styled footer, the
drop-down menu rendering, the tab bar, the breadcrumb, the icon
resolver, and the five form controls (`checkbox`, `toggler`,
`radio_group`, `select`, `slider`). Each is a function
returning an `iced::Element`, so they slot into any `AppLayout`
position by hand.

`snora-widgets` depends on `snora-core` (vocabulary), `snora-interaction`,
`iced` and `iced_core`. It does **not** depend on `snora` — the widgets work against any engine
that consumes `snora-core`.

Applications normally do not depend on `snora-widgets` directly.
They are pulled in transparently by `snora`'s default `widgets`
feature, which re-exports them under `snora::widget`.

## `snora-design` — design tokens

This crate owns the **opt-in token vocabulary** for applications that
want contrast-tested, theme-aware styling without snora imposing a
theme. Among what it contains:

- `Tokens` — the top-level token bundle, with eight built-in presets
  (light, dark, light AAA, dark AAA, high-contrast light, high-contrast dark, soft light, soft dark),
  all listed by `Tokens::presets()`.
- `Palette` — 18 semantic color roles.
- WCAG 2.1 AA contrast utilities (`relative_luminance`,
  `contrast_ratio`, `composite_over`).
- Typography, spacing, radius, focus and pointer-target (`TargetTokens`)
  sub-token sets, and the text roles (`TextRole`, `TextContrast`).
- The shared variants `Tone` and `Density`, and the modal dim
  (`surfaces::DIM_ALPHA`, `surfaces::modal_dim`).

`snora-design` has zero dependency on iced, matching `snora-core`'s
guarantee. It is reached through the `design` feature (opt-in;
**independent of `widgets`** as of RFC-055 — see the next section),
which re-exports the token types under `snora::design`.

## `snora-style` — the iced style bridge

This crate owns the **mapping from tokens to iced values**: nine
modules — `color`, `button`, `chip`, `container`, `form`, `progress`,
`tab`, `text` (each taking `&Tokens` and returning a plain `iced` style
value), and `theme` (taking `&Tokens` and returning a complete
`iced::Theme`). No
`Element`, no layout, no message — a style, not a widget.

Extracted from `snora-widgets` by RFC-055: the style layer has three
consumers — the prefab widgets in `snora-widgets` (which style
themselves with it), the engine chrome in `snora` (`design::render`'s
dialog card and derived modal dim reach it directly), and applications
styling their own iced widgets (or theming iced's *own* stock widgets,
via `theme`) via `snora::design::*`. It was structurally below the
widget layer even while it lived inside `snora-widgets` — RFC-054
found the style modules import nothing from the widget layer, while
five widget-layer modules import them — so its previous placement was
an accident of where the original crate split happened to land, not a
requirement. `theme` joined the other five one round later in review
(RFC-055): it has the identical property — zero widget-layer imports —
and its one known consumer uses it with zero `snora::widget::*` call
sites, so gating it behind `widgets` would have made
design-without-widgets incomplete for exactly the consumer that
configuration exists to serve.

`snora-style` depends on `iced` and `snora-design` only — in
particular, not `snora-core`. It is reached through the `design`
feature, independently of `widgets`: `snora` with `default-features =
false` and `features = ["design"]` (`widgets` is a default) compiles
`snora::design::style::*`, `snora::design::theme`, `design::render`,
and `design::responsive_render` without pulling in `snora-widgets` at
all. `snora-widgets`' own prefab widgets (`button`, `card`, `notice`,
`chip`, `progress`) consume `snora-style` internally when its `design`
feature is on, but no longer re-export it —
`snora_widgets::design::{style, theme}` were removed in RFC-056; the
`snora::design::*` paths above are unaffected.

## `snora` — engine

This crate binds the vocabulary to iced 0.14:

- `render(layout)` — the engine path's entry point (`design::render(layout,
  tokens)` is the design path's, and `responsive_render` and
  `design::responsive_render` are the width-aware forms of each). Consumes
  `AppLayout<iced::Element<'_, M>, M>` and returns
  `iced::Element<'_, M>`.
- Toast layer — builds the stacked toast column and resolves
  `ToastPosition` to a physical anchor.
- Overlay renderers — `dialog`, `sheet`. `dialog` centers content — no
  card on the default path, a token-styled card via `design::render`
  (RFC-039) opt-in — and `sheet` paints an edge-anchored panel; the dim
  backdrop is owned by `render` itself.
- Toast lifetimes — the toast stack keeps each toast's time and publishes its
  `on_dismiss` when it runs out (0.70, RFC-148). An application installs no
  subscription for it.
- Re-exports of `snora-widgets` (when the `widgets` feature is on):
  its widgets under `snora::widget`, and `snora::direction`,
  `snora::style`, `snora::lucide` (with `lucide-icons` too) and the five
  form controls (`checkbox`,
  `toggler`, `radio_group`, `select`, `slider` and their types) at the
  crate root.

*(Corrected 2026-11-30, from the 0.68 coverage triage: this page said `snora-interaction` depends on `iced`
alone, listed four items as all `snora-design` contains, said
`--features design` alone leaves out `snora-widgets`, called `render` the
single entry point, and put every re-export under `snora::widget`.)*

## Why this split

Three reasons matter in practice:

1. **One iced upgrade only touches the iced-dependent crates.** When
   iced 0.15 ships, `snora-core`'s vocabulary and `snora-design`'s tokens
   stay the same; `snora`, `snora-widgets`, `snora-style` and
   `snora-interaction` need their iced lines bumped, including the
   `iced_core` and `iced_runtime` lines in `snora-interaction` and `snora`.
   Applications that depend only on the re-exported names see no
   churn.

2. **Engine and widgets evolve at different paces.** `snora` (engine)
   is conservative — z-stack rules and overlay machinery should
   change rarely. `snora-widgets` (visuals) is freer to add new
   prefab parts on a faster cadence. Splitting them lets each move
   without dragging the other.

3. **The vocabulary is the smallest reviewable surface.** Reading
   `snora-core`, a few thousand lines, is a quick way to understand
   what *can* be on screen in a snora application. Implementation
   details (z-stacks, dim layers, padding constants, widget styles)
   stay out of the conceptual model.

The split is not for runtime modularity — it is a documentation and
upgrade-management tool. Applications that supply 100 % of their UI
parts can opt out of `snora-widgets` via `default-features = false`
on `snora` to avoid pulling its compilation in.

## Layer-by-layer rendering

The `render` function composes layers in this order, bottom to top:

```text
0. skeleton          header / body+sidebar / footer
1. menu backdrop     transparent click sink (if a menu is open)
2. header_menu
3. context_menu
4. modal dim         44 % dim click sink (if a modal is present)
5. dialog
6. sheet
7. toasts            always on top, even over modals
```

Layers are conditional: each one materializes only when the
corresponding `AppLayout` field is populated. The dim layer's
click-to-close behavior is driven by `on_close_modals` /
`on_close_menus`. If `on_close_modals` is `None`, the dim still renders,
without click-outside dismissal; if `on_close_menus` is `None`, the menu
backdrop is omitted entirely. *(Corrected 2026-11-30, from the 0.68 coverage triage: this said both
layers still render.)* A dropdown of `app_header` and a select's list are not layers of this stack: they float from the page, cover
it while they are open, and ask to be closed themselves (RFC-164).

**Both paths dim at `44 %`.** `snora::design::render` composites the
modal dim at `44 %` (`DIM_ALPHA`, RFC-065), and this `render` function's
own engine path takes the same `0.44` (`UNSTYLED_DIM_ALPHA`), so the two
paths agree; `overlay_laws.rs` pins both. See [Token-derived engine
surfaces](../design/engine-surfaces.md#the-modal-dim) for the derivation.

*(Corrected 2026-11-28, from the 0.67 audit: this said the engine path
dims at 40 % and diverges deliberately; it also listed six `snora-style`
modules, said only two crates need an iced bump, and called `snora-core`
a few hundred lines.)*

## What is not in any of these crates

- Validation, and field widgets other than the text input. (snora has five
  form controls of its own from 0.65, and **a text input from 0.74**; see
  [Keyboard § Form controls](../guides/keyboard.md#form-controls) and
  [§ The text input](../guides/keyboard.md#the-text-input-from-074). For a text
  area, use iced's `text_editor`, which draws as iced does.)
- Data-table or chart components. Use iced's `canvas` or a
  data-visualization crate.
- A theming system on the engine path. There, snora consumes the active
  iced `Theme` to resolve intent colors and chrome styling. Opt-in
  themes are `snora-design`'s presets, with `snora::design::theme`
  deriving an iced `Theme` from them.
- Persistence, networking, business logic. snora is a presentation
  layer.
