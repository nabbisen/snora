<div align="center">

<img src="https://raw.githubusercontent.com/nabbisen/snora/main/docs/src/assets/snora-eyecatch.png"
     alt="Snora" width="220" height="220">

# Snora

</div>

[![documentation](https://img.shields.io/badge/docs-github_pages-brightgreen)](https://nabbisen.github.io/snora/)
[![License](https://img.shields.io/github/license/nabbisen/snora)](https://github.com/nabbisen/snora/blob/main/LICENSE)
[![CI Docs](https://github.com/nabbisen/snora/actions/workflows/docs.yaml/badge.svg)](https://github.com/nabbisen/snora/actions/workflows/docs.yaml)

**An iced GUI framework that gets out of the way of your application.**

## Overview

Snora gives an iced application a small, opinionated **skeleton**
(header, sidebar, body, footer) plus the overlay surfaces it almost
certainly needs (dialog, sheet, context menu, toasts) — and
then steps back. Every slot accepts any `iced::Element`, so your UI
code stays your UI code.

## Features

- **Skeleton + injected slots.** `AppLayout::new(body).header(h).side_bar(s).footer(f)`.
  Each slot is any `iced::Element`. No trait to implement, no
  dispatcher enum to write.
- **Framework-managed toasts.** `Vec<Toast<Message>>` on your state,
  nothing to wire for lifetime (a toast sends its dismiss message when its time
  is up, and not while it is being read),
  intent → theme color, six anchor positions including RTL-aware ones.
- **Closing is wired once.** One message closes a dialog or a sheet, by a
  click outside it or Escape. A header menu asks to be closed by itself.
- **Vocabulary instead of magic numbers.** `SheetSize::Half`,
  `SheetEdge::Start`, `ToastPosition::TopEnd`,
  `LayoutDirection::Rtl`, `Edge::Start` — explicit choices, not
  hardcoded constants.
- **Navigation widgets out of the box.** `app_header`, `app_side_bar`,
  `app_tab_bar`, `app_breadcrumb`, plus dropdown menus and context
  menus — direction-aware, theme-aware, and entirely opt-in.
- **Six crates, one umbrella.** `snora-core` is the iced-free
  vocabulary, `snora-design` is the iced-free (opt-in) token system,
  `snora-style` is the opt-in iced style bridge, `snora-interaction` (renamed from `snora-control`) is the
  internal crate for how the reader operates snora, `snora-widgets` is the optional prefab
  UI parts, and `snora` is the engine — applications only depend on
  `snora`.

## When to use it

snora is a good fit when you are building:

- a **local-first desktop app** that runs heavy work alongside an
  interactive UI (AI inference, dataset converters, file processors);
- an app that needs **layout-direction and visual accessibility correct
  from day one** — RTL layout, theme-aware colors, logical edges baked
  into the API, not assistive-technology support;
- a **standard desktop chrome** (header / sidebar / body / footer)
  with a few overlays.

snora is *not* the right tool for games, real-time visualization,
or web-first applications. See
[When to use snora](docs/src/getting-started/05-when-to-use.md)
for fuller fit guidance.

## Quick start

<!-- This block is compile-tested as a doctest in crates/snora/src/lib.rs
     ("The README.md quick start") — F-23, RFC-089. Keep both in sync. -->

```toml
[dependencies]
iced  = "0.14"
snora = "0.79"
```

```rust
use iced::{Element, widget::text};
use snora::{AppLayout, render};

#[derive(Debug, Clone)]
enum Message {}

#[derive(Default)]
struct App;

impl App {
    fn update(&mut self, _msg: Message) {}
    fn view(&self) -> Element<'_, Message> {
        let body: Element<'_, Message> = text("Hello, snora!").into();
        render(AppLayout::new(body))
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("Hello"))
        .run()
}
```

That's the whole program. Adding a header, sidebar, and footer is
three more chained calls — see
[Getting started](docs/src/getting-started/) for the step-by-step
walk-through, or jump straight to the
[**workbench example**](https://github.com/nabbisen/snora/tree/main/examples/workbench)
to see every surface working together (header, sidebar, menus, dialog,
sheet, toasts, tabs, breadcrumb, and live LTR↔RTL toggle). Single-surface
demos are in the
[examples directory](https://github.com/nabbisen/snora/tree/main/examples).

## Design notes

- *Accessible by Default and by Design.* Layout is described in
  logical edges (`Edge::Start` / `Edge::End`); LTR ↔ RTL is one
  setter on `AppLayout`.
- *No silent drops.* If you populate an overlay but leave its close
  sink `None`, the overlay still renders — snora omits only the
  click-outside backdrop, never the content.
- *Skeleton first, optional design defaults.* Snora positions and stacks.
  The look of your dialog card and header typography are your decisions
  by default. Opt in to **Snora Design** (`features = ["widgets",
  "design"]`) for an iced-free token vocabulary — eight built-in presets,
  WCAG AA–tested palettes, a six-role typography scale (size **and**
  line-height) for your own text — that also supplies a coherent default
  for snora's own rendered surfaces, not only the primitives you build.

## Crates

| Crate | Purpose | Version | Docs | Dependencies |
|---|---|---|---|---|
| [`snora`](https://crates.io/crates/snora) | The engine — the only crate applications depend on | [![snora](https://img.shields.io/crates/v/snora?label=snora)](https://crates.io/crates/snora) | [![snora Docs](https://docs.rs/snora/badge.svg?version=latest)](https://docs.rs/snora) | [![snora Deps Status](https://deps.rs/crate/snora/latest/status.svg)](https://deps.rs/crate/snora) |
| [`snora-core`](https://crates.io/crates/snora-core) | Iced-free vocabulary and contract | [![snora-core](https://img.shields.io/crates/v/snora-core?label=snora-core)](https://crates.io/crates/snora-core) | [![snora-core Docs](https://docs.rs/snora-core/badge.svg?version=latest)](https://docs.rs/snora-core) | [![snora-core Deps Status](https://deps.rs/crate/snora-core/latest/status.svg)](https://deps.rs/crate/snora-core) |
| [`snora-design`](https://crates.io/crates/snora-design) | Iced-free design tokens (opt-in) | [![snora-design](https://img.shields.io/crates/v/snora-design?label=snora-design)](https://crates.io/crates/snora-design) | [![snora-design Docs](https://docs.rs/snora-design/badge.svg?version=latest)](https://docs.rs/snora-design) | [![snora-design Deps Status](https://deps.rs/crate/snora-design/latest/status.svg)](https://deps.rs/crate/snora-design) |
| [`snora-style`](https://crates.io/crates/snora-style) | Iced style bridge for those tokens (opt-in) | [![snora-style](https://img.shields.io/crates/v/snora-style?label=snora-style)](https://crates.io/crates/snora-style) | [![snora-style Docs](https://docs.rs/snora-style/badge.svg?version=latest)](https://docs.rs/snora-style) | [![snora-style Deps Status](https://deps.rs/crate/snora-style/latest/status.svg)](https://deps.rs/crate/snora-style) |
| [`snora-interaction`](https://crates.io/crates/snora-interaction) | Internal: how the reader operates snora (the focusable control, focus after a removal), renamed from `snora-control` in 0.57.0 — depend on `snora`, not on this | [![snora-interaction](https://img.shields.io/crates/v/snora-interaction?label=snora-interaction)](https://crates.io/crates/snora-interaction) | [![snora-interaction Docs](https://docs.rs/snora-interaction/badge.svg?version=latest)](https://docs.rs/snora-interaction) | [![snora-interaction Deps Status](https://deps.rs/crate/snora-interaction/latest/status.svg)](https://deps.rs/crate/snora-interaction) |
| [`snora-widgets`](https://crates.io/crates/snora-widgets) | Prefab UI parts — header, footer, sidebar, tab bar, breadcrumb, menu, icon, form controls; with `design`, cards, buttons, chips, notices and progress (optional) | [![snora-widgets](https://img.shields.io/crates/v/snora-widgets?label=snora-widgets)](https://crates.io/crates/snora-widgets) | [![snora-widgets Docs](https://docs.rs/snora-widgets/badge.svg?version=latest)](https://docs.rs/snora-widgets) | [![snora-widgets Deps Status](https://deps.rs/crate/snora-widgets/latest/status.svg)](https://deps.rs/crate/snora-widgets) |

## Read more

For the full picture, read **[the book](https://nabbisen.github.io/snora/)**, or its source in [docs/](docs/):

- New to snora? Start with [Getting started](docs/src/getting-started/).
- Looking up something specific? [Reference](docs/src/reference/) and
  [Guides](docs/src/guides/).
- Wanting to contribute? [docs/src/contributing/](docs/src/contributing/) is
  for you — and we'd be glad to have you.

Per-release notes live in [CHANGELOG.md](CHANGELOG.md); the
direction of upcoming work is sketched in [ROADMAP.md](ROADMAP.md).

## Contributing and feedback

- **Bug reports and questions** — open an issue.
- **Feature requests** — use the
  [feature request template](https://github.com/nabbisen/snora/issues/new?template=feature-request.yml).
  Please read the scope guide first; Snora is intentionally narrow.
- **Using Snora in a real app?** Share your experience via the
  [downstream feedback template](https://github.com/nabbisen/snora/issues/new?template=downstream-feedback.yml).
  Real app stories are the strongest signal for 1.0 readiness.
- **PRs** — the most legible form of argument. See
  [docs/src/contributing/](docs/src/contributing/).

Built with [iced](https://iced.rs).
