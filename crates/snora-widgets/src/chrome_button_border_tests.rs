//! **"Sidebar, breadcrumb: button padding 0, border width 0"** (RFC-155 B4, row W1-078): the border half.
//!
//! `docs/src/design/chrome-geometry.md`, the geometry table's row for "sidebar, breadcrumb": "button padding 0, border width 0 — 'no
//! padding', 'no border'". The rail button's style (`sidebar_button_style`) and the breadcrumb button's (`crumb_button_style`) are
//! private functions, so the test is in this crate; the only border-width assertion the widgets had was the tab bar's
//! (`tab::tests::tab_bar_container_style_paints_no_border`), and `contrast_tests` merely skips a zero-width border.
//!
//! What is read: `.border.width` of the style each function returns, for **every stock theme** (all 22: the width is a literal, and
//! reading it under every theme is what shows it is not derived from one), **every button status**, both `is_active` values for the
//! rail, and three radii (a radius must not turn into a width). Zero is `== 0.0`, not "small".
//!
//! **What it would not catch:** the padding half of the sentence (`.padding(0)` on the buttons is a layout matter, read from bounds in
//! `design_chrome_drawn.rs`); a border drawn some other way than the style's `border` (a container around the button, a shadow);
//! the design path's own buttons (they are `button.rs`'s, a different function).

use iced::Theme;
use iced::widget::button;

use super::crumb::crumb_button_style;
use super::sidebar::sidebar_button_style;

const ALL_STATUSES: [button::Status; 4] = [
    button::Status::Active,
    button::Status::Hovered,
    button::Status::Pressed,
    button::Status::Disabled,
];

#[test]
fn the_rail_and_breadcrumb_buttons_draw_no_border() {
    let mut read = 0;
    for theme in Theme::ALL {
        for status in ALL_STATUSES {
            for radius in [0.0_f32, 6.0, 20.0] {
                for is_active in [false, true] {
                    let w = sidebar_button_style(theme, status, is_active, radius)
                        .border
                        .width;
                    assert_eq!(
                        w, 0.0,
                        "{theme}: the rail button ({status:?}, active {is_active}, radius {radius}) has a border of width {w}; the page says border width 0"
                    );
                    read += 1;
                }
                let w = crumb_button_style(theme, status, radius).border.width;
                assert_eq!(
                    w, 0.0,
                    "{theme}: the breadcrumb button ({status:?}, radius {radius}) has a border of width {w}; the page says border width 0"
                );
                read += 1;
            }
        }
    }
    assert_eq!(
        read,
        Theme::ALL.len() * 4 * 3 * 3,
        "every theme x status x radius was read (rail twice, breadcrumb once)"
    );
}
