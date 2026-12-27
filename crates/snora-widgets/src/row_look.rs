//! **The look of a row in an open list, one for the two kinds of list** (RFC-162 A-1): a select's, and a menu's.
//!
//! A row shows nothing at rest, a tint of the label's own color under the pointer, and a stronger one while it is pressed. Until
//! RFC-162 the select drew it and a menu's item did not (`menu_button_style`, the same for every status), so under the pointer a
//! menu's row looked as it did at rest. Both now take [`RowLook::style`], and the form controls' rows (a checkbox's, a radio's) are
//! drawn by the same function, so there is one place that says what a row looks like.
//!
//! The engine path draws it from the host's theme; the design path from the tokens, `snora_style::form::row`, which is read once
//! when the geometry is made (the tokens do not change under a geometry), as the few colors that vary, so that the geometry stays `Copy`.

#[cfg(feature = "design")]
use iced::Color;
use iced::widget::button;
use iced::{Background, Border, Theme};

/// How a row is drawn: from the host's theme (the engine path), or from what the tokens give it (the design path).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum RowLook {
    /// The host's theme: `weak` and `strong` tiers of its background, with the text iced pairs with them.
    Theme,
    /// What `snora_style::form::row` gives: the corner radius, and the fill and the label's color for `Active`, `Hovered`, `Pressed`
    /// and `Disabled`, in that order. Nothing else of the row's style varies.
    #[cfg(feature = "design")]
    Tokens {
        radius: f32,
        states: [(Color, Color); 4],
    },
}

impl RowLook {
    /// The design path's look for `tokens`.
    #[cfg(feature = "design")]
    pub(crate) fn of_tokens(tokens: &snora_design::Tokens) -> Self {
        let of = |status| snora_style::form::row(tokens, status);
        let pair = |status| {
            let style = of(status);
            let fill = match style.background {
                Some(Background::Color(c)) => c,
                _ => Color::TRANSPARENT,
            };
            (fill, style.text_color)
        };
        Self::Tokens {
            radius: of(button::Status::Active).border.radius.top_left,
            states: [
                pair(button::Status::Active),
                pair(button::Status::Hovered),
                pair(button::Status::Pressed),
                pair(button::Status::Disabled),
            ],
        }
    }

    /// The style function of a control's row.
    pub(crate) fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style + 'static {
        move |theme, status| match self {
            Self::Theme => unstyled_row(theme, status),
            #[cfg(feature = "design")]
            Self::Tokens { radius, states } => {
                let (fill, text_color) = states[match status {
                    button::Status::Active => 0,
                    button::Status::Hovered => 1,
                    button::Status::Pressed => 2,
                    button::Status::Disabled => 3,
                }];
                button::Style {
                    background: Some(fill.into()),
                    text_color,
                    border: Border::default().rounded(radius),
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            }
        }
    }
}

/// The engine path's row style: nothing at rest, the theme's own `weak` and `strong` tiers (with the text iced pairs with them)
/// hovered and pressed.
fn unstyled_row(theme: &Theme, status: button::Status) -> button::Style {
    let ep = theme.extended_palette();
    let (background, text_color) = match status {
        button::Status::Active => (None, ep.background.base.text),
        button::Status::Hovered => (
            Some(Background::Color(ep.background.weak.color)),
            ep.background.weak.text,
        ),
        button::Status::Pressed => (
            Some(Background::Color(ep.background.strong.color)),
            ep.background.strong.text,
        ),
        // Not faded (RFC-150 R-4): the five draw a disabled label at its own level, and nothing here is dimmed.
        button::Status::Disabled => (None, ep.background.base.text),
    };
    button::Style {
        background,
        text_color,
        border: Border::default().rounded(4.0),
        shadow: iced::Shadow::default(),
        snap: true,
    }
}
