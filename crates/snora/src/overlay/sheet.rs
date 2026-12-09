//! Edge-anchored sheet renderer.
//!
//! Resolves a [`Sheet`] (content + [`SheetEdge`] + [`SheetSize`]) to an
//! `iced::Element` placed against the chosen window edge.
//!
//! # Size resolution
//!
//! The declared size is a share of the window (`OneThird`, `Half`,
//! `TwoThirds`, `Ratio`, as [`portions`] out of 100) or pixels. How it
//! grows with the text and with its content, and when the content
//! scrolls, is `snora_interaction::sheet_layer`'s (RFC-144 step 2).
//!
//! # Corner radius
//!
//! Each anchor edge rounds only the *inside-facing* corners — the corners
//! that sit against the application content rather than against the
//! window edge. So a bottom-anchored sheet has its top corners rounded;
//! a start-anchored sheet (LTR=left) has its right corners rounded; etc.
//! Direction-aware: `SheetEdge::Start` / `End` resolve through the
//! [`LayoutDirection`].

use iced::{
    Element, Length,
    border::Radius,
    widget::{container, opaque},
};
use snora_core::{LayoutDirection, Sheet, SheetEdge, SheetSize};
use snora_interaction::{SheetLength, SheetMeasure, SheetSide, sheet_layer};

pub(crate) fn render_sheet<'a, Message>(
    sheet: Sheet<Element<'a, Message>, Message>,
    direction: LayoutDirection,
    measure: SheetMeasure,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let edge = sheet.edge;
    // Resolve a logical edge to a side of the window.
    let side = match (edge, direction) {
        (SheetEdge::Top, _) => SheetSide::Top,
        (SheetEdge::Bottom, _) => SheetSide::Bottom,
        (SheetEdge::Start, LayoutDirection::Ltr) | (SheetEdge::End, LayoutDirection::Rtl) => {
            SheetSide::Left
        }
        (SheetEdge::End, LayoutDirection::Ltr) | (SheetEdge::Start, LayoutDirection::Rtl) => {
            SheetSide::Right
        }
    };
    let length = match sheet.size {
        SheetSize::Pixels(pixels) => SheetLength::Pixels(pixels),
        size => {
            let (spacer, sheet) = portions(size.as_ratio().unwrap_or(1.0 / 3.0));
            SheetLength::Portions { spacer, sheet }
        }
    };

    sheet_layer(
        sheet.content,
        |content| {
            // The sheet must capture its own events; otherwise clicks inside
            // it fall through to the modal backdrop and dismiss it.
            opaque(
                container(content)
                    .style(move |theme: &iced::Theme| sheet_surface_style(theme, edge, direction))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .id(crate::identifiers::SHEET_PANEL),
            )
        },
        side,
        length,
        measure,
    )
}

/// Split a 0..1 ratio into (spacer_portion, sheet_portion) as `u16`s for
/// `Length::FillPortion`. Uses a 100-unit base so rounding is intuitive
/// (e.g. 1/3 → 67 spacer / 33 sheet).
///
/// Both returned portions are at least 1 to avoid the (0, 0) panic in iced.
fn portions(sheet_ratio: f32) -> (u16, u16) {
    let sheet = (sheet_ratio * 100.0).round().clamp(0.0, 100.0) as u16;
    let spacer = 100u16.saturating_sub(sheet);
    if sheet == 0 {
        (100, 1)
    } else if spacer == 0 {
        (1, 100)
    } else {
        (spacer, sheet)
    }
}

/// Theme-aware surface style for the sheet body. Rounds the corners that
/// face the application content; leaves the corners against the window
/// edge square.
fn sheet_surface_style(
    theme: &iced::Theme,
    edge: SheetEdge,
    direction: LayoutDirection,
) -> iced::widget::container::Style {
    use iced::{Background, Border, widget::container::Style};

    let palette = theme.extended_palette();
    let r = 12.0;
    let radius = match edge {
        SheetEdge::Bottom => Radius {
            top_left: r,
            top_right: r,
            bottom_left: 0.0,
            bottom_right: 0.0,
        },
        SheetEdge::Top => Radius {
            top_left: 0.0,
            top_right: 0.0,
            bottom_left: r,
            bottom_right: r,
        },
        // Start (LTR=left): inside-facing corners are top-right + bottom-right.
        // Start (RTL=right): inside-facing corners are top-left + bottom-left.
        SheetEdge::Start => match direction {
            LayoutDirection::Ltr => Radius {
                top_left: 0.0,
                top_right: r,
                bottom_left: 0.0,
                bottom_right: r,
            },
            LayoutDirection::Rtl => Radius {
                top_left: r,
                top_right: 0.0,
                bottom_left: r,
                bottom_right: 0.0,
            },
        },
        SheetEdge::End => match direction {
            LayoutDirection::Ltr => Radius {
                top_left: r,
                top_right: 0.0,
                bottom_left: r,
                bottom_right: 0.0,
            },
            LayoutDirection::Rtl => Radius {
                top_left: 0.0,
                top_right: r,
                bottom_left: 0.0,
                bottom_right: r,
            },
        },
    };

    Style {
        background: Some(Background::Color(palette.background.base.color)),
        text_color: Some(palette.background.base.text),
        border: Border {
            radius,
            width: 1.0,
            color: palette.background.weak.color,
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portions_handle_edges() {
        assert_eq!(portions(0.5), (50, 50));
        assert_eq!(portions(1.0 / 3.0), (67, 33));
        assert_eq!(portions(2.0 / 3.0), (33, 67));
        let (a, b) = portions(0.0);
        assert!(a > 0 && b > 0);
        let (a, b) = portions(1.0);
        assert!(a > 0 && b > 0);
    }

    /// O-038 (the 0.62 audit): only the corners that face the application are rounded, for
    /// every edge in both directions. Written as a table by the side of the **window** the
    /// sheet is against, not derived from the style function.
    #[test]
    fn only_the_inside_facing_corners_are_rounded() {
        const R: f32 = 12.0;
        // (edge, direction, [top_left, top_right, bottom_right, bottom_left])
        let table = [
            (SheetEdge::Bottom, LayoutDirection::Ltr, [R, R, 0.0, 0.0]),
            (SheetEdge::Bottom, LayoutDirection::Rtl, [R, R, 0.0, 0.0]),
            (SheetEdge::Top, LayoutDirection::Ltr, [0.0, 0.0, R, R]),
            (SheetEdge::Top, LayoutDirection::Rtl, [0.0, 0.0, R, R]),
            // Against the left edge: the right-hand corners face the page.
            (SheetEdge::Start, LayoutDirection::Ltr, [0.0, R, R, 0.0]),
            (SheetEdge::End, LayoutDirection::Rtl, [0.0, R, R, 0.0]),
            // Against the right edge: the left-hand corners face the page.
            (SheetEdge::End, LayoutDirection::Ltr, [R, 0.0, 0.0, R]),
            (SheetEdge::Start, LayoutDirection::Rtl, [R, 0.0, 0.0, R]),
        ];
        for (edge, direction, [tl, tr, br, bl]) in table {
            let radius = sheet_surface_style(&iced::Theme::Light, edge, direction)
                .border
                .radius;
            assert_eq!(
                [
                    radius.top_left,
                    radius.top_right,
                    radius.bottom_right,
                    radius.bottom_left
                ],
                [tl, tr, br, bl],
                "{edge:?} under {direction:?}"
            );
        }
    }

    /// The same style has a fill and a 1 px border (O-049, as the surface the sheet is drawn on).
    #[test]
    fn the_surface_has_a_fill_and_a_one_pixel_border() {
        let theme = iced::Theme::Light;
        let palette = theme.extended_palette();
        let style = sheet_surface_style(&theme, SheetEdge::Bottom, LayoutDirection::Ltr);
        assert_eq!(
            style.background,
            Some(iced::Background::Color(palette.background.base.color))
        );
        assert_eq!(style.border.width, 1.0);
        assert_eq!(style.border.color, palette.background.weak.color);
    }
}
