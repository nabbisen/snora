//! The top-level [`Tokens`] bundle and its preset constructors.

use crate::{
    Density, Elevation, FocusTokens, Palette, Radius, Spacing, TargetTokens, TextScale, Typography,
};

/// A complete, resolved set of design tokens.
///
/// `Tokens` is `#[non_exhaustive]`: future token groups can be added without a
/// breaking change. Obtain one from a preset constructor below, then
/// optionally mutate fields the application owns:
///
/// ```
/// use snora_design::Tokens;
///
/// let mut tokens = Tokens::light();
/// tokens.palette.accent = snora_design::Color::rgb(0.0, 0.5, 0.4);
/// tokens.radius.md = 8.0;
/// ```
///
/// `Copy` is intentionally not derived (future fields may be non-`Copy`);
/// `Tokens` is cheap to `Clone`.
///
/// **A bad number in `Tokens` never panics or hangs a draw.** A color channel outside `0.0..=1.0`, or NaN, is drawn
/// clamped (NaN as `0.0`), and [`Palette::check`] reports it. A length (a spacing, a radius, the focus ring's width or offset,
/// `targets.min`) that is NaN is drawn as 0, and one past a million pixels is held there; an alpha (`elevation.shadow_alpha`)
/// that is NaN is drawn as 0, and the rest is held to `0.0..=1.0`. A text size that is not a finite number above 0 is drawn at
/// 16 px, **at any text scale**: a scale applies to the sizes you set, not to the fallback. A line height that is not a finite
/// number above 0 is drawn at 1.3 times the size. A size past 1000 px, or a line height past 100 times the size, is held there.
/// These are fallbacks that keep the frame drawing, not a promise that it looks right: check tokens you build yourself.
/// The focus ring's color is `palette.focus` (from 0.75), which `Palette::check` measures; `focus.ring_color` is deprecated and not drawn.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    /// Semantic color roles.
    pub palette: Palette,
    /// Spacing scale.
    pub spacing: Spacing,
    /// Text-role / line-height scale.
    pub typography: Typography,
    /// Corner-radius scale.
    pub radius: Radius,
    /// Focus-ring tokens.
    pub focus: FocusTokens,
    /// Pointer-target tokens: the minimum size of a control's target
    /// (RFC-115, RFC-116).
    pub targets: TargetTokens,
    /// UI density. Every preset is [`Density::Comfortable`], and nothing reads it yet.
    pub density: Density,
    /// The shadow a raised surface casts: `0.12` in the six presets that draw one and `0.0` in the two high-contrast presets
    /// (RFC-144 R-4).
    pub elevation: Elevation,
    /// The text scale the sizes above are at. **Private on purpose**: the only way to set it is [`Tokens::with_text_scale`],
    /// which also moves the sizes. A public field would be a second way, and one that changes no size.
    pub(crate) text_scale: TextScale,
}

impl Tokens {
    /// These tokens at a text scale: the six text roles' sizes and the focus ring's **width**, at 100 % to 200 % of the standard.
    /// The ring's offset moves with its width, so the ring never closes on its control.
    ///
    /// **A scale reaches only what the tokens size.** It does not reach a `text` with no size, iced's own widgets (which take
    /// the host's default size, fixed at start-up), or the engine path, which has no runtime scale. Size your own text from the
    /// tokens, with `snora::design::style::text::*_size(&tokens)`. **A size you set by hand does not move with the scale:** to
    /// scale it, multiply it by `tokens.text_scale().factor()` (a caption of your own at 12 px is 18 px at 150 %). See
    /// [`TextScale`].
    ///
    /// **It sets the scale and never multiplies it**: each size is divided by the current scale's factor, then multiplied by
    /// the new one, so `t.with_text_scale(a).with_text_scale(b)` equals `t.with_text_scale(b)` and 100 % gives the preset back.
    ///
    /// **[`FocusTokens::ring_offset`] is the distance to the ring's outer edge, so it moves by exactly as much as the width
    /// does.** The band of surface between a control and its ring is the same at every scale (2 px in the presets).
    ///
    /// **Not touched:** the line heights (ratios); `targets.min` (an absolute minimum); `spacing`; `radius`; `elevation`.
    /// **snora's own controls** grow their targets with their text, so they need nothing more. **A control you draw yourself**
    /// (an iced widget with padding you set) does not: multiply its padding by `tokens.text_scale().factor()`, or its text
    /// grows and its target stays the size it was (WCAG 2.5.8).
    #[must_use]
    pub fn with_text_scale(mut self, scale: TextScale) -> Self {
        let (from, to) = (self.text_scale.factor(), scale.factor());
        let y = &mut self.typography;
        for role in [
            &mut y.body,
            &mut y.body_small,
            &mut y.label,
            &mut y.title,
            &mut y.heading,
            &mut y.display,
        ] {
            role.size = role.size / from * to;
        }
        let width = self.focus.ring_width;
        self.focus.ring_width = width / from * to;
        self.focus.ring_offset += self.focus.ring_width - width;
        self.text_scale = scale;
        self
    }

    /// The text scale these tokens were last set to with [`Tokens::with_text_scale`]; [`TextScale::Percent100`] for a preset.
    #[must_use]
    pub fn text_scale(&self) -> TextScale {
        self.text_scale
    }

    /// Calm, readable light theme for productivity apps.
    #[must_use]
    pub fn light() -> Self {
        crate::presets::light::tokens()
    }

    /// Dark theme with readable text and visible borders. For low glare, see [`Tokens::soft_dark`].
    #[must_use]
    pub fn dark() -> Self {
        crate::presets::dark::tokens()
    }

    /// [`Tokens::light`]'s character, with every declared text pair at
    /// WCAG AAA (7:1, criterion 1.4.6) rather than AA (RFC-118).
    ///
    /// Light and Dark remain AA presets, which is their stated floor.
    /// This is for an application that wants Light's look at AAA without
    /// the starkness of [`Tokens::high_contrast_light`]. **"AAA" here is contrast (WCAG 1.4.6)**: the targets are the standard
    /// 24 px; for target size 2.5.5 (AAA), set `targets.min = 44.0`. The background
    /// and surfaces are Light's own; the text roles and fills are
    /// darkened only as far as 7:1 requires, and the
    /// `text_primary`/`text_secondary`/`text_muted` hierarchy keeps its
    /// order, compressed.
    #[must_use]
    pub fn light_aaa() -> Self {
        crate::presets::light_aaa::tokens()
    }

    /// [`Tokens::dark`]'s character, with every declared text pair at
    /// WCAG AAA (RFC-118). See [`Tokens::light_aaa`]. "AAA" is contrast (1.4.6); its targets are the standard 24 px (for 2.5.5,
    /// set `targets.min = 44.0`).
    #[must_use]
    pub fn dark_aaa() -> Self {
        crate::presets::dark_aaa::tokens()
    }

    /// High-contrast light theme prioritizing legibility and border clarity.
    #[must_use]
    pub fn high_contrast_light() -> Self {
        crate::presets::high_contrast_light::tokens()
    }

    /// High-contrast dark theme prioritizing legibility and border clarity.
    #[must_use]
    pub fn high_contrast_dark() -> Self {
        crate::presets::high_contrast_dark::tokens()
    }

    /// A **low-glare** light theme for readers whom brightness or high contrast hurts (RFC-144 R-2): an off-white page, a dark
    /// slate text, desaturated accents.
    ///
    /// *Soft* is not *fails*: every declared text pair is still held at **AA (4.5:1)**, and body text (`text_primary`) is held
    /// **under 13:1** against each surface, snora's own ceiling (no standard sets one), so that Soft is clearly softer than
    /// [`Tokens::light`] (16.4 to 17.8:1). Non-text is held at 3:1 like every preset.
    #[must_use]
    pub fn soft_light() -> Self {
        crate::presets::soft_light::tokens()
    }

    /// [`Tokens::soft_light`]'s dark counterpart: a dark grey page and a warm light grey text rather than black and white. The
    /// same guarantees: AA for every declared text pair, `text_primary` under 13:1, non-text at 3:1.
    #[must_use]
    pub fn soft_dark() -> Self {
        crate::presets::soft_dark::tokens()
    }

    /// Every named preset, each with its name, in a fixed order (RFC-118).
    ///
    /// **The order is part of the contract:**
    ///
    /// 1. `light`, `dark`;
    /// 2. `light_aaa`, `dark_aaa`;
    /// 3. `high_contrast_light`, `high_contrast_dark`;
    /// 4. `soft_light`, `soft_dark` (0.69: **appended**, so that an index into this list that was right in 0.68 still is).
    ///
    /// **What each family guarantees**, in one line each:
    ///
    /// - `light`, `dark` — text at AA (4.5:1), non-text at 3:1; for general use;
    /// - `light_aaa`, `dark_aaa` — text at **AAA (7:1)**, non-text at 3:1, in
    ///   the character of their parents; for readers who need more;
    /// - `high_contrast_light`, `high_contrast_dark` — AAA and beyond (at
    ///   least 8.38:1), borders at 21:1 against the page and `surface` (19.80:1 against
    ///   `high_contrast_dark`'s raised surface); for maximum contrast;
    /// - `soft_light`, `soft_dark` — text at AA (4.5:1) and **no more than 13:1** for body text, non-text at 3:1; for readers
    ///   whom glare or high contrast hurts.
    ///
    /// **The list is complete.** A test reads this file's own source and
    /// fails if a zero-argument constructor returning `Self` exists that is
    /// not listed here, so a ninth preset cannot be added to the crate
    /// and forgotten by this function — or by any sweep that iterates it.
    ///
    /// # Why a `Vec` of `(name, tokens)`
    ///
    /// It is the shape an application's theme picker already wants: a label
    /// to show and a value to apply, with no lookup in between.
    ///
    /// ```
    /// use snora_design::Tokens;
    ///
    /// // A theme picker's options: the name, and what choosing it applies.
    /// for (name, tokens) in Tokens::presets() {
    ///     assert!(!name.is_empty());
    ///     assert!(tokens.palette.background.is_valid());
    /// }
    ///
    /// // Or one by name.
    /// let aaa = Tokens::presets()
    ///     .into_iter()
    ///     .find(|(name, _)| *name == "light_aaa")
    ///     .map(|(_, tokens)| tokens)
    ///     .expect("light_aaa is a preset");
    /// assert_eq!(aaa, Tokens::light_aaa());
    /// ```
    ///
    /// A `Vec` rather than an array, so adding a preset is not a change to
    /// this function's *type*: `[(&str, Tokens); 8]` would become
    /// `[(&str, Tokens); 9]`, and every caller that named the length would
    /// break. The names are the constructors' own, and are stable
    /// identifiers rather than display strings; label them for your users.
    #[must_use]
    pub fn presets() -> Vec<(&'static str, Tokens)> {
        vec![
            ("light", Self::light()),
            ("dark", Self::dark()),
            ("light_aaa", Self::light_aaa()),
            ("dark_aaa", Self::dark_aaa()),
            ("high_contrast_light", Self::high_contrast_light()),
            ("high_contrast_dark", Self::high_contrast_dark()),
            ("soft_light", Self::soft_light()),
            ("soft_dark", Self::soft_dark()),
        ]
    }
}
