//! # snora-design
//!
//! The **iced-free** design vocabulary of the Snora GUI framework's optional
//! design system (Snora Design).
//!
//! This crate defines design *tokens* as plain data — colors, spacing,
//! typography, radius, focus, and a small semantic variant vocabulary — plus
//! eight built-in [`Tokens`] presets ([`Tokens::light`], [`Tokens::dark`], [`Tokens::light_aaa`],
//! [`Tokens::dark_aaa`], [`Tokens::high_contrast_light`], [`Tokens::high_contrast_dark`], [`Tokens::soft_light`],
//! [`Tokens::soft_dark`]), listed by [`Tokens::presets`].
//!
//! It has **no dependency on iced**. Converting these tokens into iced widget
//! styles is the job of the `snora-style` style bridge (RFC-055); this crate
//! stays renderer-independent so it can be unit-tested without a renderer and
//! reused by any future engine.
//!
//! ## Usage
//!
//! ```
//! use snora_design::Tokens;
//!
//! let tokens = Tokens::light();
//! let gap = tokens.spacing.md;
//! let title = tokens.typography.title;
//! assert!(title.size > 0.0);
//! ```
//!
//! Tokens are plain data: an application picks a preset, optionally tweaks
//! fields it owns, and stores the result in its own state. Snora does not own
//! token state.
//!
//! ## Accessibility note
//!
//! The built-in palettes hold every declared text pair to WCAG AA (4.5:1) at
//! least, and the AAA and high-contrast presets to 7:1, and are protected by automated, pure-Rust
//! contrast tests (see the [`contrast`] module and the crate test suite).
//! Snora Design provides accessibility-oriented *defaults*; it cannot
//! guarantee that arbitrary application content is accessible.
//!
//! ## Non-goals
//!
//! * No iced style types (those live in `snora-style`).
//! * No font loading or default font family.
//! * No OS theme/contrast detection.
//! * No global theme registry or CSS-like cascade.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

/// [`Appearance`]: a scheme and a contrast level, resolved into [`Tokens`].
pub mod appearance;
/// Abstract, renderer-independent color (`Color`).
pub mod color;
/// Pure-Rust contrast utilities (relative luminance, contrast ratio).
pub mod contrast;
/// Elevation tokens ([`Elevation`]).
pub mod elevation;
/// Visible-focus styling tokens ([`FocusTokens`]).
pub mod focus;
/// Semantic color [`Palette`] roles.
pub mod palette;
/// Built-in [`Tokens`] presets (reached via `Tokens::light()` etc.).
mod presets;
/// Corner [`Radius`] scale.
pub mod radius;
/// [`Spacing`] scale.
pub mod spacing;
/// Composited/derived surfaces that are not a `Palette` role
/// ([`surfaces::modal_dim`], RFC-065).
pub mod surfaces;
/// Pointer-target tokens ([`TargetTokens`]).
pub mod targets;
/// [`TextScale`]: the five text-size steps.
pub mod text_scale;
/// The top-level [`Tokens`] bundle and its constructors.
pub mod tokens;
/// Text role and [`Typography`] scale (size + line-height).
pub mod typography;
/// Shared semantic variant vocabulary ([`Tone`], [`Density`]).
pub mod variants;

pub use appearance::{Appearance, ContrastLevel, Scheme};
pub use color::Color;
pub use contrast::TextContrast;
pub use elevation::Elevation;
pub use focus::FocusTokens;
pub use palette::{
    Palette, PaletteFailure, PaletteProblem, PaletteReport, RoleUsage, ThresholdClass,
};
pub use radius::Radius;
pub use spacing::Spacing;
pub use targets::TargetTokens;
pub use text_scale::TextScale;
pub use tokens::Tokens;
pub use typography::{TextRole, Typography};
pub use variants::{Density, Tone};

#[cfg(test)]
mod tests;
