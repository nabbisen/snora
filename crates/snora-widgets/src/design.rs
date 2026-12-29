//! Prefab design widgets for Snora Design tokens.
//!
//! This module is available when the `design` feature is enabled. It
//! provides the token-styled prefab widgets: `button`, `card`, `notice`,
//! `chip`, `progress`, `form` (the six form controls) and `widget` (the
//! chrome). Each is styled from the tokens through [`snora_style`]
//! internally; none of them expose the underlying style functions
//! themselves.
//!
//! **The iced style bridge — the `Tokens → iced style struct` mapping
//! functions these widgets are built on — is [`snora_style`], not this
//! module.** It moved there in RFC-055 and the compatibility re-export
//! that used to live here (`snora_widgets::design::{style, theme}`) was
//! removed in RFC-056: `snora-widgets` never documented a supported
//! path to it, and the widgets in this module consume it internally, so
//! there was nothing here for an application to keep depending on.
//! Applications wanting the style functions directly use
//! `snora::design::style::*` / `snora::design::theme` (through the
//! `snora` facade) or depend on `snora-style` directly.
//!
//! # Keyboard focus
//!
//! `iced::widget::button::Status` exposes `Active | Hovered | Pressed |
//! Disabled` only — there is **no focused state** — and iced 0.14's `button`
//! registers no focus target. The style bridge maps the statuses iced does
//! expose, so the controls in this module are not iced buttons. **Every
//! control here is a `control` (RFC-116):** a focus target that draws its own
//! ring: its width and offset from `Tokens::focus`, its color `palette.focus`. That is the buttons, the chips' and the notice's
//! actions, and the six form controls. **Which keys act differs:** a button
//! is pressed by Enter and Space, and each form control's page lists its own
//! keys. Cards, progress and `chip::tag` take no input and are not focus
//! targets.
//!
//! See the book's [semantic accessibility](https://nabbisen.github.io/snora/contributing/semantic-accessibility.html)
//! page for the documented limitation.
//!
//! # Data flow
//!
//! ```text
//! snora_design::Tokens
//!   → snora_style function (tokens + iced Status)
//!   → iced::widget::button::Style / container::Style
//!   → this module's prefab widgets
//!   → iced rendering
//! ```
//!
//! # Usage
//!
//! ```rust,no_run
//! use snora_design::Tokens;
//! use snora_widgets::design::button;
//!
//! #[derive(Clone)]
//! enum Message { Save }
//!
//! let tokens = Tokens::light();
//! let btn = button::primary(&tokens, "Save", Message::Save);
//! ```

/// Ergonomic pilot button helpers (RFC-028).
///
/// Each returns a snora `control` ([`button::Button`]), not an
/// `iced::widget::button`, styled from the tokens. See [`button::primary`],
/// [`button::secondary`], [`button::ghost`], [`button::danger`] and
/// [`button::link`], and the `*_maybe` disabled-state variants.
pub mod button;

/// Ergonomic pilot card helpers (RFC-029).
///
/// Wraps `iced::widget::container` with Snora Design token styling.
/// See [`card::surface`], [`card::raised`], [`card::selected`].
pub mod card;

/// Notice banner primitive (RFC-032).
///
/// Builder-style wrapper: tone, optional title, body, optional action
/// button, optional dismiss button. The action and dismiss buttons are
/// focusable: Tab reaches them (`render` answers the key; see
/// `snora::keyboard::answer_tab` for a window that holds more), Enter and Space press them, and a ring
/// shows which has focus.
pub mod notice;

// Its documentation is all in the file (`//!`): rustdoc 1.100 and 1.101 resolve the links of a module documented in two places differently.
pub mod chip;

pub mod progress;

pub mod form;

/// Token-derived chrome geometry — styled variants of the prefab chrome
/// widgets (RFC-040).
///
/// See the module documentation for the full spacing/radius mapping.
pub mod widget;

/// The channel register: asserts what a tone changes, exhaustively over
/// [`snora_design::Tone`]. Color, and for the four status tones of a notice
/// a mark of its own shape too (RFC-143). Not a 1.4.1 conformance check — see the
/// module's own documentation for what it does and does not prove.
#[cfg(test)]
mod channel_register;

/// A notice's message with its buttons beside it or below it (RFC-158 A-1, A-2). The notice builds it; it is not for applications.
mod notice_row;
