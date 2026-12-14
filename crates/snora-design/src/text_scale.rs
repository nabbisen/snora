//! [`TextScale`]: the five steps a reader sets the text size to (RFC-144 step 2, R-6).

/// How large the text is, as a step of the reader's own choosing: 100 %, 125 %, 150 %, 175 % or 200 % of snora's standard sizes.
///
/// **What a scale reaches, and what it does not.** A scale resizes the six text roles in [`Tokens`] and nothing else: it does
/// **not** reach a `text` with no size set, iced's own widgets (`text_input` and the others take the host's default size, which
/// is fixed at start-up), or the engine path (`snora::render`), which has no runtime scale: its size is the host's
/// `default_text_size`, read once at start-up. To size your own text, take it from the tokens with
/// `snora::design::style::text::*_size(&tokens)`. **A size you set by hand does not move with the scale:** multiply it by
/// [`TextScale::factor`] to scale it. The same holds for the padding of a control you draw yourself, so that its target grows
/// with its text (WCAG 2.5.8); snora's own controls already do.
///
/// Apply one with [`Tokens::with_text_scale`], which **sets** the scale and never multiplies it. [`TextScale::ALL`] holds the
/// five in order, for a settings group.
///
/// ```
/// use snora_design::{TextScale, Tokens};
///
/// let tokens = Tokens::light().with_text_scale(TextScale::Percent150);
/// assert_eq!(tokens.typography.body.size, 24.0);
/// assert_eq!(tokens.text_scale(), TextScale::Percent150);
/// // Choosing 150 % again is the same tokens, not 225 %.
/// assert_eq!(tokens.clone().with_text_scale(TextScale::Percent150), tokens);
///
/// // A settings group: one option per step.
/// let labels: Vec<String> = TextScale::ALL.iter().map(|s| format!("{} %", s.percent())).collect();
/// assert_eq!(labels, ["100 %", "125 %", "150 %", "175 %", "200 %"]);
/// ```
///
/// [`Tokens`]: crate::Tokens
/// [`Tokens::with_text_scale`]: crate::Tokens::with_text_scale
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextScale {
    /// 100 %: snora's standard sizes. The default.
    #[default]
    Percent100,
    /// 125 %.
    Percent125,
    /// 150 %.
    Percent150,
    /// 175 %.
    Percent175,
    /// 200 %: WCAG 1.4.4 (Resize Text)'s own figure.
    Percent200,
}

impl TextScale {
    /// The five steps, smallest first, in the order a settings group lists them.
    pub const ALL: [TextScale; 5] = [
        TextScale::Percent100,
        TextScale::Percent125,
        TextScale::Percent150,
        TextScale::Percent175,
        TextScale::Percent200,
    ];

    /// The scale as a multiplier: `1.0` to `2.0`.
    #[must_use]
    pub const fn factor(self) -> f32 {
        match self {
            TextScale::Percent100 => 1.0,
            TextScale::Percent125 => 1.25,
            TextScale::Percent150 => 1.5,
            TextScale::Percent175 => 1.75,
            TextScale::Percent200 => 2.0,
        }
    }

    /// The scale as a percentage: `100` to `200`.
    #[must_use]
    pub const fn percent(self) -> u16 {
        match self {
            TextScale::Percent100 => 100,
            TextScale::Percent125 => 125,
            TextScale::Percent150 => 150,
            TextScale::Percent175 => 175,
            TextScale::Percent200 => 200,
        }
    }
}

#[cfg(test)]
mod tests;
