//! Anchored source for `docs/src/guides/responsive.md` (RFC-136).

use iced::Element;
use snora::{SideBar, SideBarItem};

#[derive(Clone)]
enum Message {}

struct State;

fn body(state: &State) -> Element<'_, Message> {
    iced::widget::space().into()
}

fn sidebar(state: &State) -> Element<'_, Message> {
    iced::widget::space().into()
}

// ANCHOR: responsive_view
use snora::{AppLayout, responsive_render};

fn view(state: &State) -> Element<'_, Message> {
    responsive_render(move |width| {
        let layout = AppLayout::new(body(state));

        if width < 600.0 {
            layout // your own choice: no sidebar below 600px
        } else {
            layout.side_bar(sidebar(state))
        }
    })
}
// ANCHOR_END: responsive_view

fn footer(state: &State) -> Element<'_, Message> {
    iced::widget::space().into()
}

// ANCHOR: responsive_height
use iced::Size;
use iced::widget::Responsive;

fn view_by_size(state: &State) -> Element<'_, Message> {
    Responsive::new(move |size: Size| snora::render(layout_for(state, size))).into()
}

// Your own thresholds, on both axes.
fn layout_for(state: &State, size: Size) -> snora::AppLayout<Element<'_, Message>, Message> {
    let layout = snora::AppLayout::new(body(state));
    let layout = if size.width < 600.0 {
        layout
    } else {
        layout.side_bar(sidebar(state))
    };
    if size.height < 400.0 {
        layout // no footer in a short window
    } else {
        layout.footer(footer(state))
    }
}
// ANCHOR_END: responsive_height

/// P98 (A2-112): the page's route for height, `iced::widget::Responsive` with `snora::render` called inside its closure, is
/// compiled (above, the anchor the page includes) and run: the layout the closure builds follows the height as well as the width.
/// Expected, written out: 800 x 600 has the side bar and the footer; 800 x 300 the side bar only; 500 x 600 the footer only.
/// What it would not catch: the element `Responsive` returns being laid out at a size other than the one given (iced's), which a
/// test with no renderer cannot draw.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_route_builds_the_layout_from_both_axes() {
        for (w, h, side, foot) in [
            (800.0, 600.0, true, true),
            (800.0, 300.0, true, false),
            (500.0, 600.0, false, true),
        ] {
            let layout = layout_for(&State, Size::new(w, h));
            assert_eq!(
                (layout.side_bar.is_some(), layout.footer.is_some()),
                (side, foot),
                "at {w} x {h}: (side bar, footer)"
            );
        }
        // And the view itself builds.
        let _ = view_by_size(&State);
    }
}
