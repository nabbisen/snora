//! snora's scrollbar: one style for every list and panel snora scrolls (RFC-135, RFC-144 step 2).

use iced::widget::scrollable;

use crate::contrast::contrast_ratio;

/// A thumb's contrast floor, a hair above WCAG 1.4.11's 3:1 so that rounding a color to 8 bits cannot take it under.
const THUMB_FLOOR: f32 = 3.05;

/// The scrollbar of a menu, of a select's list and of a sheet (RFC-135): iced's own scrollable style, with **the thumb held at 3:1 against its track and
/// against the surface it sits on** (the theme's page color: the dropdown card, the sheet).
///
/// iced's default draws the thumb in `background.strongest` on a `background.weak` track, which on the dropdown's
/// white card reads 1.8:1 on `light`, and as little as 1.02 on `high_contrast_dark`. Here each thumb color iced
/// would draw (at rest, hovered, dragged) is **kept where it already holds the floor** and otherwise moved toward the
/// page's text color by the smallest step that does (2% at a time). The rest of iced's style (the track, the
/// corners, the auto-scroll overlay) is its own.
///
/// One function for both paths: the floor is WCAG's 3:1 and does not depend on a palette's text level, so it reads
/// the theme.
/// Not for applications: snora's crates pass it to the scrollables they build.
pub fn scrollbar_style(theme: &iced::Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    let page = theme.extended_palette().background.base.color;
    let text = theme.extended_palette().background.base.text;
    for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
        let track = match rail.background {
            Some(iced::Background::Color(c)) => Some(c),
            _ => None,
        };
        let iced::Background::Color(thumb) = rail.scroller.background else {
            continue;
        };
        let holds = |c: iced::Color| {
            contrast_ratio(c, page) >= THUMB_FLOOR
                && track.is_none_or(|t| contrast_ratio(c, t) >= THUMB_FLOOR)
        };
        let mix = |share: f32| iced::Color {
            r: thumb.r + (text.r - thumb.r) * share,
            g: thumb.g + (text.g - thumb.g) * share,
            b: thumb.b + (text.b - thumb.b) * share,
            a: thumb.a,
        };
        let held = (0..=50)
            .map(|k| mix(k as f32 / 50.0))
            .find(|&c| holds(c))
            .unwrap_or(text);
        rail.scroller.background = iced::Background::Color(held);
    }
    style
}

/// The scrollbar of a scroll area that sits on a **surface of its own**, not on the theme's page: a toast, whose fill is its intent's
/// color (RFC-160). [`scrollbar_style`] reads the page's colors, which a toast's fill is not; here the thumb is held at 3:1 against the
/// toast's `surface`, **moved toward `text` (the color the toast's words are drawn in) by the smallest step that does it**, and
/// is `text` itself while the bar is hovered or dragged. The track is not drawn: the surface is the track, so the thumb has one thing to be
/// seen against.
///
/// Not for applications: snora's crates pass it to the scrollables they build.
pub fn scrollbar_style_on(
    surface: iced::Color,
    text: iced::Color,
) -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style + 'static {
    move |theme, status| {
        let mut style = scrollable::default(theme, status);
        let at_rest = (0..=50)
            .map(|k| {
                let share = k as f32 / 50.0;
                iced::Color {
                    r: surface.r + (text.r - surface.r) * share,
                    g: surface.g + (text.g - surface.g) * share,
                    b: surface.b + (text.b - surface.b) * share,
                    a: 1.0,
                }
            })
            .find(|c| contrast_ratio(*c, surface) >= THUMB_FLOOR)
            .unwrap_or(text);
        // Stronger only while the bar itself is hovered or dragged, as iced's own is.
        let thumb = match status {
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            }
            | scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            } => text,
            _ => at_rest,
        };
        for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
            rail.background = None;
            rail.scroller.background = iced::Background::Color(thumb);
        }
        style
    }
}
