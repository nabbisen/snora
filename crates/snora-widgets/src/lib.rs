//! # snora-widgets
//!
//! Optional prefab `iced::Element` builders for snora's skeleton slots.
//!
//! These widgets are entirely **optional** — the snora engine
//! (`snora::render`) consumes any `iced::Element` in any slot. Use
//! these helpers to get a working app on screen quickly, and replace
//! them with hand-written elements the moment you need to customize
//! beyond what they expose.
//!
//! # Crate boundary
//!
//! This crate exists so that snora's engine (the `snora` crate) can
//! evolve independently of widget visuals. Applications normally do
//! **not** depend on `snora-widgets` directly. With its `widgets` feature
//! (the default), `snora` re-exports the chrome builders as `snora::widget`,
//! the six form controls at its root, `direction`, `style` and `lucide` as
//! `snora::direction`, `snora::style` and `snora::lucide`, and the `design`
//! module's widgets under `snora::design`.
//!
//! Direct `snora-widgets` use is supported for two cases:
//!
//! * Engine-only applications that opt out of `snora`'s `widgets`
//!   feature and want to add the widget set back selectively.
//! * Alternative engines built against `snora-core` that want to
//!   reuse the widget visuals.
//!
//! # ABDD
//!
//! Every widget that has start/end asymmetry takes a
//! [`snora_core::LayoutDirection`] argument and mirrors accordingly.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]
mod crumb;
pub mod direction;
mod flow_row;
mod footer;
mod form;
mod header;
mod icon;
mod menu;
mod row_look;
mod sidebar;
#[cfg(feature = "design")]
mod sound;
pub mod style;
mod tab;
mod whole_rows;

/// Widget-layer contrast suite (RFC-085). See this module's own doc
/// comment for what it measures, how the set under test is derived, and
/// the iced-palette dependency it accepts as a cost.
#[cfg(all(test, feature = "design"))]
mod contrast_tests;

#[cfg(all(test, feature = "design"))]
mod state_register;

/// W1-078 (RFC-155 B4): the rail and breadcrumb buttons draw no border.
#[cfg(test)]
mod chrome_button_border_tests;

/// Prefab design widgets for Snora Design tokens.
///
/// Available when the `design` feature is enabled. Provides the
/// token-styled prefab widgets: `button`, `card`, `notice`, `chip`,
/// `progress`, the six form controls (`form`), and the chrome (`widget`).
/// Each is styled from the tokens through [`snora_style`] internally. **The iced style
/// bridge itself is [`snora_style`], not this module** — see this
/// module's own doc comment for the full boundary.
#[cfg(feature = "design")]
pub mod design;

pub use crumb::app_breadcrumb;
pub use footer::app_footer;
pub use form::{
    Checkbox, RadioGroup, Select, Slider, TextInput, Toggler, checkbox, radio_group, select,
    slider, text_input, toggler,
};
pub use header::app_header;
pub use icon::{icon_element, icon_element_sized};
pub use menu::{context_menu, render_menu};
pub use sidebar::{SideBarLabels, app_side_bar, app_side_bar_with};
pub use tab::app_tab_bar;

/// Convenience re-export of the Lucide icon constants, available when
/// the `lucide-icons` feature is enabled.
///
/// **The application must load [`LUCIDE_FONT_BYTES`](lucide::LUCIDE_FONT_BYTES) once, at start-up**
/// (`iced::application(..).font(LUCIDE_FONT_BYTES)`): a Lucide icon is drawn
/// as a glyph of that font, and a library cannot load a font. Without it,
/// every `Icon::Lucide` draws as a stray glyph or a missing-glyph box.
/// snora's own marks never use this font (RFC-139).
#[cfg(feature = "lucide-icons")]
pub mod lucide {
    pub use lucide_icons::{Icon::*, LUCIDE_FONT_BYTES};
}
