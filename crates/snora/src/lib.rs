//! # snora
//!
//! The iced engine for the Snora GUI framework.
//!
//! This crate binds [`snora_core`] vocabulary to iced. [`render()`] and
//! [`responsive_render()`] draw an `AppLayout` as one `iced::Element`; with
//! the `design` feature, `design::render` and `design::responsive_render` draw
//! the same from tokens. With the `widgets` feature (the default) it also
//! re-exports the prefab `iced::Element` builders of the [`snora-widgets`]
//! crate, as `snora::widget`, and the five form controls.
//!
//! # Layering
//!
//! ```text
//! Your application
//!         │
//!         ▼
//!  snora::render(AppLayout<Element, Message>) -> Element
//!         │
//!         ├─► snora-widgets   (optional, prefab UI parts)
//!         │         │
//!         │         ├─► snora-style    (optional, the iced style bridge)
//!         │         │         │
//!         │         │         ▼
//!         │         │   snora-design   (optional, design tokens — no iced dependency)
//!         │         ▼
//!         ├─► snora-interaction   (always present: the focusable control both
//!         │                    the engine and snora-widgets are built on)
//!         ▼
//!  snora-core   (vocabulary: Toast, Dialog, Sheet, SheetSize, …)
//! ```
//!
//! The dependency graph above is strict and the only way crates relate
//! to each other:
//!
//! * `snora-core` has zero iced dependency. It owns the vocabulary
//!   (what choices exist).
//! * `snora-design` has zero iced dependency. It owns the opt-in design
//!   token vocabulary (`Tokens`, `Palette`, contrast utilities).
//! * `snora-style` depends on `iced` and `snora-design` only. It owns the
//!   iced style bridge that turns tokens into `iced::*::Style`.
//! * `snora-interaction` depends on `iced`, `iced_core` and `iced_graphics`
//!   only, and on nothing of snora's. It owns the focusable, key-activatable
//!   control (RFC-116). It is an **internal** crate, published only
//!   because `snora` and `snora-widgets` cannot be without it, and
//!   versioned in lockstep with them: depend on `snora`, not on it.
//! * `snora-widgets` depends on `snora-core`, `snora-interaction`, `iced`,
//!   and (behind the `design` feature) `snora-design` and `snora-style`.
//!   It owns the prefab widget visuals.
//! * `snora` depends on `snora-core`, `snora-interaction` and (optionally)
//!   `snora-widgets`, `snora-design` and `snora-style`. It owns the
//!   engine — `render`, the layer composition, and the toast lifecycle
//!   helpers. `snora-interaction` is non-optional so the engine can build
//!   the toast's close button without depending on `snora-widgets`,
//!   which stays optional so engine-only builds stay small.
//!   Behind the opt-in `system-appearance` feature (which needs `design`)
//!   it also owns `system`: the subscription that reads the system's
//!   colour scheme and contrast, and the one extra dependency it brings
//!   (mundy).
//!
//! Applications normally only depend on `snora` and use it as the single
//! umbrella crate; the workspace split exists so each layer can evolve
//! at its own pace.
//!
//! # A minimal application view
//!
//! ```rust,no_run
//! use iced::{Element, widget::text};
//! use snora::{AppLayout, render, LayoutDirection};
//!
//! struct MyState;
//!
//! #[derive(Debug, Clone)]
//! enum Message {}
//!
//! fn view(_state: &MyState) -> Element<'_, Message> {
//!     let body: Element<'_, Message> = text("Hello, snora!").into();
//!
//!     let layout = AppLayout::new(body)
//!         .direction(LayoutDirection::Ltr);
//!
//!     render(layout)
//! }
//! ```
//!
//! # The `README.md` quick start
//!
//! This exact block is `README.md`'s own "Quick start" section — kept
//! byte-identical on purpose (F-23, RFC-089) so it is compile-checked
//! here instead of only looking correct. If you change one, change the
//! other.
//!
//! ```rust,no_run
//! use iced::{Element, widget::text};
//! use snora::{AppLayout, render};
//!
//! #[derive(Debug, Clone)]
//! enum Message {}
//!
//! #[derive(Default)]
//! struct App;
//!
//! impl App {
//!     fn update(&mut self, _msg: Message) {}
//!     fn view(&self) -> Element<'_, Message> {
//!         let body: Element<'_, Message> = text("Hello, snora!").into();
//!         render(AppLayout::new(body))
//!     }
//! }
//!
//! fn main() -> iced::Result {
//!     iced::application(App::default, App::update, App::view)
//!         .title(|_: &App| String::from("Hello"))
//!         .run()
//! }
//! ```
//!
//! # Engine-only builds
//!
//! Applications that supply 100 % of their UI parts and do not want the
//! prefab widgets compiled in can opt out:
//!
//! ```toml
//! [dependencies]
//! snora = { version = "0.71", default-features = false }
//! ```
//!
//! In this configuration `snora-widgets` is not pulled in and the
//! `snora::widget` module does not exist.
//!
//! **It also turns off `iced-default`, iced's own default features** (the
//! renderers and windowing backends among them). An application that depends
//! on `iced` with its default features is unaffected; one that does not must
//! add `features = ["iced-default"]` back, or name its own iced features, or
//! nothing draws.
//!
//! [`snora-widgets`]: https://docs.rs/snora-widgets

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

// ---- Re-export the vocabulary from snora-core --------------------------
pub use snora_core::{
    AppLayout, BreadcrumbAction, Crumb, Dialog, Edge, Icon, LayoutDirection, Menu, MenuAction,
    MenuItem, Sheet, SheetEdge, SheetSize, SideBar, SideBarItem, Tab, TabAction, TabBar, Toast,
    ToastIntent, ToastLifetime, ToastPosition,
};
// The relay's type, deprecated in 0.70 and still exported until it is removed.
#[allow(deprecated)]
pub use snora_core::ToastAttention;

/// Zone-navigation vocabulary (RFC-060): [`focus::Cycle`] is the binding's direction, passed to
/// [`keyboard::focus_zone`], which moves focus (RFC-126). `FocusZone`, `ZonePresence` and
/// `next_zone` were **removed in 0.64.0** (deprecated since 0.61.0): `focus_zone` reads the zone
/// that holds focus from the tree, so an application holds and passes nothing.
///
/// Re-exported as a module, not as individual names (RFC-076 Q-1) — `focus` is
/// a coherent unit, matching how [`keyboard`] already appears as a module.
/// [`keyboard::cycle_zones`] returns `Option<focus::Cycle>`; before this
/// re-export, a consumer depending only on `snora` could call that function but
/// could not name its return type (RFC-076).
///
/// ```
/// use iced::keyboard::{Key, Modifiers, key::Named};
///
/// // The whole point of this re-export: name the return type using only
/// // `snora` — no `snora-core` dependency needed.
/// let cycle: Option<snora::focus::Cycle> =
///     snora::keyboard::cycle_zones(Key::Named(Named::F6), Modifiers::empty());
/// assert_eq!(cycle, Some(snora::focus::Cycle::Forward));
/// ```
pub use snora_core::focus;

// ---- Engine modules (always present) ----------------------------------
mod control;
/// Stable identifiers snora attaches to the surfaces it renders itself
/// (RFC-047). Private module; the identifier reference page under
/// `docs/src/reference/` is the public-facing form of this contract.
mod identifiers;
/// Keyboard helpers and the shortcuts router: [`keyboard::traverse`], [`keyboard::cycle_zones`].
pub mod keyboard;
mod list;
mod overlay;
/// The engine path's rendering entry point: [`render()`] (the design path's is `design::render`).
pub mod render;
/// Width-aware rendering: [`responsive::responsive_render`] (RFC-046).
pub mod responsive;
mod sound;
/// Toast rendering, and the lifecycle helpers deprecated in 0.70
/// ([`subscription`](toast::subscription), [`Holds`](toast::Holds)).
pub mod toast;

pub use control::{Control, control};
pub use list::{List, list};
pub use render::render;
pub use responsive::responsive_render;

// ---- Widget re-exports (feature-gated) --------------------------------

/// Direction-aware row helpers. Re-exported from `snora-widgets`.
#[cfg(feature = "widgets")]
pub use snora_widgets::direction;

/// Shared style functions used by the prefab widgets.
/// Re-exported from `snora-widgets`.
#[cfg(feature = "widgets")]
pub use snora_widgets::style;

/// Optional prefab `iced::Element` builders: header, side bar, tab bar,
/// breadcrumb, footer, menu and icon. Re-exported from `snora-widgets`.
///
/// This module is only available when the `widgets` feature is enabled
/// (which is the default).
#[cfg(feature = "widgets")]
pub mod widget;

/// The five form controls the keyboard can reach (RFC-134), on the engine path: coloured by the
/// host's iced theme. `snora::design::{checkbox, toggler, radio_group, select, slider}` are the
/// same, drawn from the tokens.
///
/// Each is one focus target: Tab lands on it once, the focus ring shows, and a click and a key
/// publish the same message. **Which keys act differs by control:** see [`checkbox`], [`toggler`],
/// [`radio_group`], [`select`] and [`slider`] for each one's keys.
#[cfg(feature = "widgets")]
pub use snora_widgets::{
    Checkbox, RadioGroup, Select, Slider, Toggler, checkbox, radio_group, select, slider, toggler,
};

/// Convenience re-export of Lucide icon constants. Available when both
/// `widgets` and `lucide-icons` features are enabled.
///
/// **The application must load [`lucide::LUCIDE_FONT_BYTES`] once, at
/// start-up** (`iced::application(..).font(snora::lucide::LUCIDE_FONT_BYTES)`):
/// a Lucide icon is drawn as a glyph of that font, and a library cannot load a
/// font. Without it, every `Icon::Lucide` draws as a stray glyph or a
/// missing-glyph box. snora's own marks never use this font (RFC-139).
#[cfg(all(feature = "widgets", feature = "lucide-icons"))]
pub use snora_widgets::lucide;

// ---- Design re-exports (feature-gated) --------------------------------

/// Snora Design token types, iced style bridge, and contrast utilities.
///
/// With the `design` feature:
///
/// * Token vocabulary from [`snora_design`]: [`design::Tokens`],
///   [`design::Palette`], [`design::Color`], and the full variant /
///   sub-token set.
/// * The iced style bridge under [`design::style`]: color conversion,
///   semantic button styles, and card/container styles, and
///   `design::theme`, the iced theme a [`design::Tokens`] gives.
/// * `design::control`, a [`control()`] styled from the tokens.
/// * `design::render` and `design::responsive_render`: the engine's two
///   entry points with the dialog card and the dim drawn from the tokens.
/// * Pure-Rust WCAG contrast utilities under [`design::contrast`]:
///   [`design::contrast::relative_luminance`],
///   [`design::contrast::contrast_ratio`],
///   [`design::contrast::composite_over`].
///
/// **With `widgets` as well** (the default): the prefab builders drawn from
/// the tokens under `design::widget`, the primitives [`design::button`],
/// [`design::card`], [`design::notice`], [`design::chip`] and
/// [`design::progress`], and the five form controls.
///
/// # Keyboard focus: snora's controls have it, iced's `button` does not
///
/// iced 0.14's `button` takes no keyboard input and registers no focus
/// target, so a style closure on a standard `button` has no focus to
/// reflect, and the style bridge maps only the statuses iced exposes
/// (hover, pressed, disabled).
///
/// **snora's own controls are not iced buttons.** Every control the prefab
/// widgets and the engine draw (tabs, breadcrumb crumbs, menu triggers
/// and items, the notice and chip buttons, [`design::button`], the toast's
/// close mark) is a `control` (RFC-116): a focus target that Enter and
/// Space press, publishing the message a click publishes, with a focus ring
/// drawn from [`design::Tokens::focus`]. The ring is the control's own, and
/// is not a button status. iced binds no Tab: route it with
/// [`keyboard::traverse`]. See the book's
/// [Semantic accessibility](https://nabbisen.github.io/snora/contributing/semantic-accessibility.html)
/// for detail.
///
/// # The palette's contrast level is named through here
///
/// [`design::Palette`]'s public field `text_contrast` is a [`design::TextContrast`], and lowering it is an explicit act, so an
/// application that depends on `snora` alone can write it:
///
/// ```
/// use snora::design::{TextContrast, Tokens};
///
/// let mut tokens = Tokens::light_aaa();
/// assert_eq!(tokens.palette.text_contrast, TextContrast::Aaa);
/// tokens.palette.text_contrast = TextContrast::Aa;
/// assert_eq!(tokens.palette.text_contrast.ratio(), 4.5);
/// ```
#[cfg(feature = "design")]
pub mod design;

// The module's own page (`system.rs`) carries its documentation: a `///` here would be mixed with its `//!`, and rustdoc would then
// resolve the module's links from this file's scope.
#[cfg(feature = "system-appearance")]
pub mod system;

// Doc-tests only (never in a build): what a feature set does not have, as `compile_fail` doc-tests (tranche 4, P89 to P93).
#[cfg(doctest)]
mod feature_doctests;
