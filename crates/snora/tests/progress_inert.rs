//! **A progress indicator is display-only** (0.68 F12: B2-045, B2-056, B2-075, B2-079).
//!
//! `progress::row` and `progress::card` show a value and take no input: they are not a focus target, a click on the bar or the
//! label publishes nothing, and Tab goes past them to the next control. A bar wrapped in something that took a press (a
//! `mouse_area`, a button) would be a thing the pointer can press and the keyboard cannot reach, which is the gap RFC-116 closed.
//!
//! Every preset, both directions, a determinate and an indeterminate bar, `row` and `card`.
#![cfg(all(feature = "widgets", feature = "design"))]

mod common;

use common::removal::{Rig, answered};
use iced::widget::{column, container};
use iced::{Element, Point};
use snora::LayoutDirection;
use snora::design::{Tokens, Tone, button, progress};

#[derive(Debug, Clone, PartialEq)]
struct Msg(&'static str);

/// The progress element in a container the test can measure, and a control after it for Tab to land on.
fn page(
    tokens: &'static Tokens,
    card: bool,
    value: Option<f32>,
    direction: LayoutDirection,
) -> Element<'static, Msg> {
    let indicator: Element<'static, Msg> = if card {
        progress::card(tokens, "Indexing", value, Tone::Info, direction)
    } else {
        progress::row(tokens, "Indexing", value, Tone::Info, direction)
    };
    container(
        column![
            container(indicator).id("progress-probe"),
            button::primary(tokens, "Next", Msg("next")),
        ]
        .spacing(20),
    )
    .padding(20)
    .into()
}

#[test]
fn a_progress_indicator_takes_no_focus_and_no_press() {
    let mut cases = 0;
    for (preset, tokens) in common::par::presets() {
        let tokens: &'static Tokens = Box::leak(Box::new(tokens));
        for card in [false, true] {
            for value in [Some(0.4), None] {
                for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
                    let what = format!("{preset} card={card} value={value:?} {direction:?}");
                    let mut rig = Rig::new(page(tokens, card, value, direction));
                    let probe = rig
                        .container_bounds("progress-probe")
                        .unwrap_or_else(|| panic!("{what}: the probe container is not laid out"));
                    // Premise: the indicator has a body to press, and the one control after it is the only focus target.
                    assert!(
                        probe.width > 100.0 && probe.height > 8.0,
                        "{what}: premise: {probe:?}"
                    );
                    assert_eq!(
                        rig.targets().len(),
                        1,
                        "{what}: the indicator is a focus target (or the control after it is not)"
                    );
                    assert!(
                        rig.targets()[0].bounds.y >= probe.y + probe.height,
                        "{what}: premise: the one target is the control after the indicator"
                    );

                    // A click on a grid of points over the whole indicator publishes nothing.
                    let mut y = probe.y + 1.0;
                    while y < probe.y + probe.height {
                        let mut x = probe.x + 1.0;
                        while x < probe.x + probe.width {
                            rig.click_at(Point::new(x, y));
                            x += 12.0;
                        }
                        y += 6.0;
                    }
                    assert!(
                        rig.messages.is_empty(),
                        "{what}: a click on the indicator published {:?}",
                        rig.messages
                    );

                    // Tab goes past it: the first Tab is the control after it, and Enter presses that one.
                    let mut rig = Rig::new(answered(page(tokens, card, value, direction)));
                    rig.tab(false);
                    assert_eq!(
                        rig.focused(),
                        vec![0],
                        "{what}: the first Tab did not land on the control after the indicator"
                    );
                    rig.enter();
                    assert_eq!(rig.messages, vec![Msg("next")], "{what}");
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(
        cases,
        common::par::presets().len() * 2 * 2 * 2,
        "every preset, row and card, determinate and not, both directions"
    );
}
