//! Elevation tokens ([`Elevation`]): how much shadow a raised surface casts (RFC-144 R-4).

/// The shadow a raised surface casts.
///
/// A raised card, and the bodies of the tooltips, are drawn with a soft drop shadow so that they read as lying above the page.
/// **This is the one number that says how strong it is.** `0.12` in the six presets that draw one (the four standard and AAA presets, which always did, and the soft pair), and `0.0` in the
/// two high-contrast presets (`Tokens::high_contrast_light`, `Tokens::high_contrast_dark`), which drew it until 0.69 and do not now: high contrast is geometry as well as
/// colour, and a blurred shadow is neither a border nor a flat fill, so those presets separate a surface from the page by its
/// border alone.
///
/// ```
/// use snora_design::Tokens;
///
/// assert_eq!(Tokens::light().elevation.shadow_alpha, 0.12);
/// assert_eq!(Tokens::high_contrast_light().elevation.shadow_alpha, 0.0);
///
/// // An application that wants no shadows, whatever its palette:
/// let mut tokens = Tokens::dark();
/// tokens.elevation.shadow_alpha = 0.0;
/// ```
///
/// The value is the shadow's alpha, from `0.0` (none is drawn) to `1.0`. The border of a raised card is firmed just far enough to
/// hold its contrast against the page *under* the shadow, so it follows this value: no shadow, no firming.
///
/// `#[non_exhaustive]`: further elevation tokens can be added without a breaking change. Read the field; build one with
/// [`Elevation::new`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elevation {
    /// The alpha of a raised surface's shadow, `0.0` to `1.0`. `0.0` draws no shadow.
    pub shadow_alpha: f32,
}

impl Elevation {
    /// Constructs elevation tokens from the shadow's alpha.
    #[must_use]
    pub const fn new(shadow_alpha: f32) -> Self {
        Self { shadow_alpha }
    }
}
