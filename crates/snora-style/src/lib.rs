//! iced style bridge for Snora Design tokens (RFC-055).
//!
//! Each module maps [`snora_design::Tokens`] to a plain `iced` style struct,
//! and [`theme`] maps them to a complete `iced::Theme`: no `Element`, no layout,
//! no message. The crate is *below* the widget layer: it imports nothing from
//! `snora-widgets` or `snora-core`.
//!
//! # Who uses it
//!
//! - **Applications**, as `snora::design::style::*` and `snora::design::theme`:
//!   the `snora` crate re-exports this one at those paths. That is the route to
//!   prefer; depending on this crate directly also works.
//! - The **engine**: `snora::design::render` and
//!   `snora::design::responsive_render`, for the dialog card.
//! - The **prefab widgets** of `snora-widgets` (cards, buttons, notices, chips,
//!   progress and the rest).

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Color conversion between `snora_design::Color` and `iced::Color`.
pub mod color;

/// Semantic button style functions.
pub mod button;

pub(crate) mod state;

mod sound;

pub mod chip;

/// The look of a form control's row (RFC-134).
pub mod form;

pub mod tab;

/// Card and container style functions.
pub mod container;

/// Text style helpers.
pub mod text;

/// Progress bar style functions.
pub mod progress;

/// Token-derived `iced::Theme` emission (RFC-038).
pub mod theme;
