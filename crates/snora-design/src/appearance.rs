//! [`Appearance`]: a scheme and a contrast level, resolved into [`Tokens`] (RFC-144 R-1).

use crate::Tokens;

/// The colour scheme: light or dark. One axis of an [`Appearance`], independent of [`ContrastLevel`].
///
/// Exhaustive: it has two values, as WCAG's [`crate::TextContrast`] has two levels. "No preference" is not a scheme, it is the
/// *absence* of one, and an application that follows the system holds an `Option<Scheme>` (the later opt-in `system-appearance`
/// feature reports exactly that).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scheme {
    /// Dark text on a light page.
    Light,
    /// Light text on a dark page.
    Dark,
}

/// How much contrast the text and the marks have: the second axis of an [`Appearance`].
///
/// The names are stable identifiers, not display strings: an application labels them in its own language.
///
/// | level | what it holds | light / dark preset |
/// |---|---|---|
/// | [`Soft`](Self::Soft) | text at AA (4.5:1), body text **at most 13:1**: low glare, for readers whom brightness or high contrast hurts | `soft_light` / `soft_dark` |
/// | [`Standard`](Self::Standard) | text at AA (4.5:1) | `light` / `dark` |
/// | [`Enhanced`](Self::Enhanced) | text at AAA (7:1), WCAG's own word for criterion 1.4.6 | `light_aaa` / `dark_aaa` |
/// | [`High`](Self::High) | AAA and beyond, **and the geometry**: a thicker focus ring and no shadows | `high_contrast_light` / `high_contrast_dark` |
///
/// `#[non_exhaustive]`: a platform may later report a setting these four do not name, and a value may follow.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    /// Low glare: AA text, and body text at most 13:1 (snora's own ceiling; no standard sets one).
    Soft,
    /// AA: today's `light` and `dark`.
    Standard,
    /// AAA (WCAG 1.4.6): `light_aaa` and `dark_aaa`.
    Enhanced,
    /// High contrast, colour *and* geometry: `high_contrast_light` and `high_contrast_dark`.
    High,
}

/// A colour scheme and a contrast level: the two independent choices a reader makes, resolved into the [`Tokens`] every snora
/// widget already reads (RFC-144 R-1).
///
/// **No widget learns what an appearance is.** `tokens()` is a `match` onto the preset constructors, so the eight cells are the
/// eight presets, unchanged: choosing one is exactly `Tokens::light()` and the rest.
///
/// ```
/// use snora_design::{Appearance, ContrastLevel, Scheme, Tokens};
///
/// let appearance = Appearance::new(Scheme::Dark, ContrastLevel::Enhanced);
/// assert_eq!(appearance.tokens(), Tokens::dark_aaa());
/// assert_eq!(appearance.name(), "dark_aaa");
/// ```
///
/// An application stores an `Appearance` (it is `Copy`, `Eq` and `Hash`), lets the reader change either axis, and resolves it into
/// tokens when it changes; the book's recipe shows the settings section. With `snora`'s `design` feature,
/// `snora::design::theme(&appearance.tokens())` is the theme for iced's own widgets.
///
/// *Text size and target size are not part of an `Appearance`:* they are applied to any `Tokens`, an application's own palette
/// included, with [`Tokens::with_text_scale`](crate::Tokens::with_text_scale) and `targets.min`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Appearance {
    /// The colour scheme.
    pub scheme: Scheme,
    /// The contrast level.
    pub contrast: ContrastLevel,
}

impl Appearance {
    /// An appearance from its two axes.
    #[must_use]
    pub const fn new(scheme: Scheme, contrast: ContrastLevel) -> Self {
        Self { scheme, contrast }
    }

    /// The tokens of this appearance: the matching preset, every other token its default.
    #[must_use]
    pub fn tokens(self) -> Tokens {
        match (self.scheme, self.contrast) {
            (Scheme::Light, ContrastLevel::Soft) => Tokens::soft_light(),
            (Scheme::Dark, ContrastLevel::Soft) => Tokens::soft_dark(),
            (Scheme::Light, ContrastLevel::Standard) => Tokens::light(),
            (Scheme::Dark, ContrastLevel::Standard) => Tokens::dark(),
            (Scheme::Light, ContrastLevel::Enhanced) => Tokens::light_aaa(),
            (Scheme::Dark, ContrastLevel::Enhanced) => Tokens::dark_aaa(),
            (Scheme::Light, ContrastLevel::High) => Tokens::high_contrast_light(),
            (Scheme::Dark, ContrastLevel::High) => Tokens::high_contrast_dark(),
        }
    }

    /// The preset's stable name, as [`Tokens::presets`] lists it: `"soft_light"`, `"light"`, `"dark_aaa"`,
    /// `"high_contrast_dark"` and so on. An identifier, not a display string.
    #[must_use]
    pub fn name(self) -> &'static str {
        match (self.scheme, self.contrast) {
            (Scheme::Light, ContrastLevel::Soft) => "soft_light",
            (Scheme::Dark, ContrastLevel::Soft) => "soft_dark",
            (Scheme::Light, ContrastLevel::Standard) => "light",
            (Scheme::Dark, ContrastLevel::Standard) => "dark",
            (Scheme::Light, ContrastLevel::Enhanced) => "light_aaa",
            (Scheme::Dark, ContrastLevel::Enhanced) => "dark_aaa",
            (Scheme::Light, ContrastLevel::High) => "high_contrast_light",
            (Scheme::Dark, ContrastLevel::High) => "high_contrast_dark",
        }
    }
}

#[cfg(test)]
mod tests;
