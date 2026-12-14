//! **A `focus_only` control shows its content's pointer** (RFC-146, Unit 0's review, ruling 5).
//!
//! A radio group and a slider are each one focus stop around content that answers the pointer itself: the group's options and
//! the slider's bar. Until 0.71 the control never asked its content, and showed the hand over the whole of itself:
//!
//! - over the radio option already selected, where a click publishes nothing (RFC-134 ruling 3);
//! - over the gaps between options, where a click publishes nothing;
//! - over a slider, whose own code asks for the grab hand at rest and the grabbing hand during a drag.
//!
//! **The rule:** a `focus_only` control shows what its content asks for. The radio group asks for the hand only over an option
//! that a click would choose; the slider asks for `Grab` over the bar and `Grabbing` while it is dragged, also with the pointer
//! off the bar.
//!
//! **Where each part is, found by behaviour, not by how the control is built:** a label's place is read from the tree's text
//! (`Operation::text`), and a gap is a point inside the group's focus target where a click, with no option selected, publishes
//! nothing. The expected pointer for each part is written out here.
//!
//! **An option that cannot be chosen** (RFC-146 R-1, R-2; RFC-150 R-9): a click publishes nothing there, so no hand shows over it,
//! and **the pointer is `NotAllowed`**, over it and over any option of a group with none left to choose. (Before 0.73 it was
//! `None`.) The same pointer over the other four disabled controls is `disabled_look.rs`'s.
//!
//! The pointer an interface reports is layout and interaction, and reads no pixel, so it is the same on both renderers; the file
//! runs on both because it costs little. A stock theme changes no layout, so the engine path is read once, not per theme.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::widget::container;
use iced::{Element, Length, Point, Rectangle, mouse};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::Tokens;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Pick(String),
    Moved(f32),
}

/// Three labels of different lengths, so that a vertical group has room at the end of its shorter rows.
const OPTIONS: [&str; 3] = ["Short", "A much longer option", "Mid option"];

#[derive(Clone, Copy)]
enum Path {
    Engine,
    Design(&'static str, &'static Tokens),
}

impl Path {
    fn name(self) -> &'static str {
        match self {
            Path::Engine => "engine",
            Path::Design(name, _) => name,
        }
    }
}

/// The engine path, then the design path on every preset this target runs on this renderer.
fn paths() -> Vec<Path> {
    let mut out = vec![Path::Engine];
    for (name, tokens) in common::par::presets() {
        out.push(Path::Design(name, Box::leak(Box::new(tokens))));
    }
    out
}

fn group(
    path: Path,
    selected: Option<&'static str>,
    dir: LayoutDirection,
    horizontal: bool,
) -> Element<'static, Msg> {
    group_with(path, selected, &[], dir, horizontal)
}

/// As [`group`], with the options in `unavailable` listed through `disabled_options`.
fn group_with(
    path: Path,
    selected: Option<&'static str>,
    unavailable: &[&'static str],
    dir: LayoutDirection,
    horizontal: bool,
) -> Element<'static, Msg> {
    let pick = |s: &'static str| Msg::Pick(s.to_owned());
    let selected = selected.as_ref();
    let g = match path {
        Path::Engine => snora::radio_group(OPTIONS.to_vec(), selected, pick, dir),
        Path::Design(_, t) => snora::design::radio_group(t, OPTIONS.to_vec(), selected, pick, dir),
    };
    container(
        g.horizontal(horizontal)
            .disabled_options(unavailable.iter().copied()),
    )
    .padding(40)
    .into()
}

fn slider(path: Path, dir: LayoutDirection) -> Element<'static, Msg> {
    let s = match path {
        Path::Engine => snora::slider(0.0..=100.0, 50.0, Msg::Moved, dir),
        Path::Design(_, t) => snora::design::slider(t, 0.0..=100.0, 50.0, Msg::Moved, dir),
    };
    container(s.width(Length::Fixed(300.0))).padding(40).into()
}

/// The one focus target in the view: the group or the slider.
fn the_target(rig: &mut Rig<Msg>) -> Rectangle {
    let targets = rig.targets();
    assert_eq!(
        targets.len(),
        1,
        "the view holds one control, so one focus target"
    );
    targets[0].bounds
}

fn centre(r: Rectangle) -> Point {
    Point::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn label(rig: &mut Rig<Msg>, name: &str) -> Rectangle {
    rig.text_runs()
        .into_iter()
        .find(|(text, _)| text == name)
        .unwrap_or_else(|| panic!("the label {name:?} is drawn"))
        .1
}

/// What a click at `at` publishes.
fn click(rig: &mut Rig<Msg>, at: Point) -> Vec<Msg> {
    let before = rig.messages.len();
    rig.click_at(at);
    rig.messages.split_off(before)
}

/// **The pointer over each part of a radio group, on both paths, both directions, stacked and in a row.**
///
/// | where | pointer |
/// |---|---|
/// | an option that is not selected (a click chooses it) | `Pointer` |
/// | the option already selected (a click publishes nothing) | `None` |
/// | a gap inside the group (a click publishes nothing) | `None` |
/// | an option that cannot be chosen (`disabled_options`; a click publishes nothing) | `NotAllowed` (RFC-150 R-9) |
/// | any option of a group with every option unavailable (the disabled state) | `NotAllowed` |
///
/// **What it would not catch:** a gap narrower than the 1 px scan step, and a pointer over the group's own padding outside every
/// row (the scan reads the rows' own line, through each label's centre).
#[test]
fn a_radio_group_shows_the_hand_only_where_a_click_would_choose() {
    let mut failures = Vec::new();
    let (mut gaps, mut cases) = (0, 0);
    for path in paths() {
        for dir in [Ltr, Rtl] {
            for horizontal in [false, true] {
                cases += 1;
                let case = format!(
                    "{} {dir:?} {}",
                    path.name(),
                    if horizontal { "row" } else { "stacked" }
                );

                // Nothing selected: every option chooses, and every other point of the group is a gap.
                let mut rig = Rig::new(group(path, None, dir, horizontal));
                let target = the_target(&mut rig);
                for name in OPTIONS {
                    let at = centre(label(&mut rig, name));
                    let published = click(&mut rig, at);
                    assert_eq!(
                        published,
                        vec![Msg::Pick(name.to_owned())],
                        "{case}: a click on {name:?} chooses it (premise)"
                    );
                    let got = rig.interaction_at(at);
                    if got != mouse::Interaction::Pointer {
                        failures.push(format!("{case}: over {name:?}, which a click chooses, the pointer is {got:?}, not Pointer"));
                    }
                }
                let mut found = Vec::new();
                for name in OPTIONS {
                    let y = centre(label(&mut rig, name)).y;
                    let mut x = target.x + 1.0;
                    while x < target.x + target.width - 1.0 {
                        let at = Point::new(x, y);
                        if click(&mut rig, at).is_empty() {
                            found.push(at);
                        }
                        x += 1.0;
                    }
                }
                assert!(
                    !found.is_empty(),
                    "{case}: no gap was found inside the group (premise: a scan that cannot see one)"
                );
                gaps += found.len();
                if let Some(at) = found
                    .iter()
                    .find(|at| rig.interaction_at(**at) != mouse::Interaction::None)
                {
                    let got = rig.interaction_at(*at);
                    failures.push(format!(
                        "{case}: at the gap ({}, {}), where a click publishes nothing, the pointer is {got:?}, not None \
                         ({} gap points read)",
                        at.x,
                        at.y,
                        found.len()
                    ));
                }

                // "Mid option" selected: a click on it publishes nothing, and no hand shows there.
                let mut rig = Rig::new(group(path, Some("Mid option"), dir, horizontal));
                let at = centre(label(&mut rig, "Mid option"));
                assert!(
                    click(&mut rig, at).is_empty(),
                    "{case}: a click on the selected option publishes nothing (premise)"
                );
                let got = rig.interaction_at(at);
                if got != mouse::Interaction::None {
                    failures.push(format!(
                        "{case}: over the selected option the pointer is {got:?}, not None"
                    ));
                }
                let at = centre(label(&mut rig, "Short"));
                let got = rig.interaction_at(at);
                if got != mouse::Interaction::Pointer {
                    failures.push(format!("{case}: beside a selected option, over \"Short\", the pointer is {got:?}, not Pointer"));
                }

                // "A much longer option" cannot be chosen: a click on it publishes nothing, and no hand shows there; the
                // option beside it still chooses, with the hand.
                let mut rig = Rig::new(group_with(
                    path,
                    None,
                    &["A much longer option"],
                    dir,
                    horizontal,
                ));
                let at = centre(label(&mut rig, "A much longer option"));
                assert!(
                    click(&mut rig, at).is_empty(),
                    "{case}: a click on an option that cannot be chosen publishes nothing (premise)"
                );
                let got = rig.interaction_at(at);
                if got != mouse::Interaction::NotAllowed {
                    failures.push(format!(
                        "{case}: over an option that cannot be chosen the pointer is {got:?}, not NotAllowed"
                    ));
                }
                let at = centre(label(&mut rig, "Mid option"));
                let got = rig.interaction_at(at);
                if got != mouse::Interaction::Pointer {
                    failures.push(format!("{case}: beside an unavailable option, over \"Mid option\", the pointer is {got:?}, not Pointer"));
                }

                // Every option unavailable: the disabled state, no hand anywhere.
                let mut rig = Rig::new(group_with(path, None, &OPTIONS, dir, horizontal));
                for name in OPTIONS {
                    let at = centre(label(&mut rig, name));
                    let got = rig.interaction_at(at);
                    if got != mouse::Interaction::NotAllowed {
                        failures.push(format!(
                            "{case}: over {name:?} in a group with none to choose the pointer is {got:?}, not NotAllowed"
                        ));
                    }
                }
            }
        }
    }
    assert!(cases >= 4 * 2, "only {cases} cases were read");
    assert!(
        gaps >= cases,
        "only {gaps} gap points were read across {cases} cases"
    );
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **The pointer over a slider, on both paths and both directions:** `Grab` over it at rest, `Grabbing` while it is dragged (with
/// the pointer on it and with the pointer 100 px below it), `Grab` again once the button is released, and `None` off it at rest.
///
/// **What it would not catch:** the hand at the bar's very ends (it reads the centre and 60 px from it), and the pointer over a
/// disabled slider (`NotAllowed` since 0.73: `disabled_look.rs`).
#[test]
fn a_slider_shows_the_grab_hands_its_bar_asks_for() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for path in paths() {
        for dir in [Ltr, Rtl] {
            cases += 1;
            let case = format!("{} {dir:?}", path.name());
            let mut rig = Rig::new(slider(path, dir));
            let bar = the_target(&mut rig);
            let on = centre(bar);
            let along = Point::new(on.x + 60.0, on.y);
            let below = Point::new(on.x, bar.y + bar.height + 100.0);
            let mut expect =
                |rig: &mut Rig<Msg>, at: Point, want: mouse::Interaction, when: &str| {
                    let got = rig.interaction_at(at);
                    if got != want {
                        failures.push(format!(
                            "{case}: {when}, the pointer is {got:?}, not {want:?}"
                        ));
                    }
                };
            expect(
                &mut rig,
                below,
                mouse::Interaction::None,
                "off the slider at rest",
            );
            expect(
                &mut rig,
                on,
                mouse::Interaction::Grab,
                "over the slider at rest",
            );
            rig.left_button(true);
            assert!(
                matches!(rig.messages.last(), Some(Msg::Moved(_))) || rig.messages.is_empty(),
                "{case}: a press on the slider publishes a move or nothing"
            );
            expect(
                &mut rig,
                along,
                mouse::Interaction::Grabbing,
                "while dragging, on the slider",
            );
            expect(
                &mut rig,
                below,
                mouse::Interaction::Grabbing,
                "while dragging, 100 px below the slider",
            );
            rig.left_button(false);
            expect(
                &mut rig,
                on,
                mouse::Interaction::Grab,
                "over the slider after the drag",
            );
        }
    }
    assert!(cases >= 4, "only {cases} cases were read");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
