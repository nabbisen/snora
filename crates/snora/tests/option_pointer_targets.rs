//! **Every pointer target snora draws reaches the control floor in both directions: `max(24, 1.5 x its text, targets.min)`**,
//! including the ones that are not focus targets (0.68, orbok's letter of 2026-11-30, finding 3).
//!
//! # The finding
//!
//! A `radio_group` is one focus stop, and each option is a pointer target inside it: a `mouse_area` around the option's dot and
//! label, 6 px above and below. At the default text that is 30.2 px tall, over the default floor of 24, and **under every floor
//! the token raises**: orbok's `targets.min` of 44 measured 60.4 x 30.2 per option, while the group as a whole reached it.
//! `every_control.rs` reads **focus** targets' boxes, so no test saw an option.
//!
//! # The inventory
//!
//! Made from drawn frames, not from a source search: the interface's own answer, with the pointer on every point of a 2 px grid
//! over the window (`Interaction::Pointer`), and a click at each such point (what it publishes), for every scene of the
//! design sweep (`common/sweep.rs`) at the default token and at 60, and for every unstyled and designed subject of
//! `common/subjects.rs` (`.git-exclude/review-request/coverage-0-68-radio-floor/`). **Every pointer region was a focus target
//! (its bounds are one's) or an option of a radio group.** This file reads the second kind, in both groups' layouts, both
//! directions, both paths.
//!
//! # How an option's target is read
//!
//! By clicking: no option is selected, so every option publishes its own message. A seed point is found on a coarse grid; each
//! edge of the rectangle that answers with that message is found by doubling and halving to 0.01 px. Nothing is read from how the
//! group is built. The floor is written out in `floor` below, from the inputs the test sets (the host's text size, or the
//! design label's; the token), and is not read from the code.
//!
//! No frame is drawn. The renderer is a tiny-skia headless one at the text size the case sets: the host's `default_text_size`
//! moves the `1.5 x text` term, and is a property of the renderer.
#![cfg(all(feature = "widgets", feature = "design"))]

use iced::widget::container;
use iced::{Element, Font, Length, Pixels, Point, Rectangle, Size, Theme, mouse};
use iced_runtime::core::renderer::Headless;
use iced_runtime::core::{Event, clipboard};
use iced_runtime::user_interface::{self, UserInterface};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TargetTokens, Tokens};

#[derive(Clone, Debug, PartialEq)]
struct Msg(String);

/// 1/100 px: the edges are found to this, and the floor is held to it.
const EPS: f32 = 0.05;

/// The rule, written out: the largest of 24, 1.5 times the text, and the token.
fn floor(text: f32, token: f32) -> f32 {
    24.0_f32.max(1.5 * text).max(token)
}

struct Interface {
    ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
    renderer: iced::Renderer,
}

impl Interface {
    /// `view`, laid out in a 600 x 600 window by a headless renderer whose default text size is `host`.
    fn new(view: Element<'static, Msg>, host: f32) -> Self {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(host),
            Some("tiny-skia"),
        ))
        .expect("a tiny-skia renderer needs no GPU");
        let ui = UserInterface::build(
            view,
            Size::new(600.0, 600.0),
            user_interface::Cache::default(),
            &mut renderer,
        );
        Self { ui, renderer }
    }

    /// What a left click at `at` publishes.
    fn click(&mut self, at: Point) -> Vec<Msg> {
        let mut messages = Vec::new();
        let cursor = mouse::Cursor::Available(at);
        for event in [
            Event::Mouse(mouse::Event::CursorMoved { position: at }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ] {
            let _ = self.ui.update(
                &[event],
                cursor,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut messages,
            );
        }
        messages
    }

    fn answers(&mut self, at: Point, name: &str) -> bool {
        self.click(at) == [Msg(name.to_owned())]
    }

    /// The rectangle that answers with `name`: a seed point on a 3 px grid, then each edge found by doubling and halving.
    fn target(&mut self, name: &str) -> Option<Rectangle> {
        let seed = (0..200)
            .flat_map(|j| {
                (0..200).map(move |i| Point::new(i as f32 * 3.0 + 0.5, j as f32 * 3.0 + 0.5))
            })
            .find(|p| self.answers(*p, name))?;
        let mut reach = |dx: f32, dy: f32| {
            let at = |d: f32| Point::new(seed.x + dx * d, seed.y + dy * d);
            let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
            while hi < 1000.0 && self.answers(at(hi), name) {
                lo = hi;
                hi *= 2.0;
            }
            for _ in 0..16 {
                let mid = (lo + hi) / 2.0;
                if self.answers(at(mid), name) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        let (left, right, up, down) = (
            reach(-1.0, 0.0),
            reach(1.0, 0.0),
            reach(0.0, -1.0),
            reach(0.0, 1.0),
        );
        Some(Rectangle::new(
            Point::new(seed.x - left, seed.y - up),
            Size::new(left + right, up + down),
        ))
    }
}

#[derive(Clone, Copy, Debug)]
enum Path {
    /// The unstyled path at this host text size.
    Engine(f32),
    /// The design path: this `targets.min`, and this label size (the label's own, which the design path measures `1.5 x` against).
    Design { token: f32, label: f32 },
}

impl Path {
    /// The text size the floor's `1.5 x text` term reads, and the token.
    fn inputs(self) -> (f32, f32, f32) {
        match self {
            Path::Engine(host) => (host, host, 0.0),
            Path::Design { token, label } => (16.0, label, token),
        }
    }
}

/// The group itself.
fn group(
    path: Path,
    labels: &'static [&'static str],
    dir: LayoutDirection,
    horizontal: bool,
) -> iced::widget::Container<'static, Msg> {
    let pick = |s: &'static str| Msg(s.to_owned());
    let g = match path {
        Path::Engine(_) => snora::radio_group(labels.to_vec(), None::<&&str>, pick, dir),
        Path::Design { token, label } => {
            let mut t = Tokens::light();
            t.targets = TargetTokens::new(token);
            t.typography.label.size = label;
            let t: &'static Tokens = Box::leak(Box::new(t));
            snora::design::radio_group(t, labels.to_vec(), None::<&&str>, pick, dir)
        }
    };
    container(g.horizontal(horizontal))
}

fn view(
    path: Path,
    labels: &'static [&'static str],
    dir: LayoutDirection,
    horizontal: bool,
) -> Element<'static, Msg> {
    group(path, labels, dir, horizontal).padding(16).into()
}

const LONG: &[&str] = &["Small", "Medium", "Large"];
/// Labels short enough that an option is narrower than a large floor: the width term.
const SHORT: &[&str] = &["A", "B"];

fn cases() -> Vec<Path> {
    let mut v = Vec::new();
    // 80: where `1.5 x text` (120) is larger than an option's own height (1.3 x 80 + 12 = 116), so the rule's text term binds.
    for host in [16.0, 24.0, 40.0, 80.0] {
        v.push(Path::Engine(host));
    }
    for token in [24.0, 44.0, 60.0] {
        v.push(Path::Design { token, label: 14.0 });
    }
    // A label large enough that 1.5 x text (45) is the largest term, over a token of 24.
    v.push(Path::Design {
        token: 24.0,
        label: 30.0,
    });
    // And where the term binds on the design path: the label's own size, not the host's 16.
    v.push(Path::Design {
        token: 24.0,
        label: 80.0,
    });
    v
}

#[test]
fn every_radio_option_reaches_the_control_floor_in_both_directions() {
    let mut failures = Vec::new();
    for path in cases() {
        let (host, text, token) = path.inputs();
        let want = floor(text, token);
        for dir in [Ltr, Rtl] {
            for horizontal in [false, true] {
                for labels in [LONG, SHORT] {
                    let mut ui = Interface::new(view(path, labels, dir, horizontal), host);
                    let mut edges = Vec::new();
                    for name in labels {
                        let context = format!(
                            "{path:?} / {dir:?} / {} / {labels:?} / {name}",
                            if horizontal { "row" } else { "column" }
                        );
                        let Some(r) = ui.target(name) else {
                            failures.push(format!("{context}: no point answers with this option"));
                            continue;
                        };
                        if r.width < want - EPS || r.height < want - EPS {
                            failures.push(format!(
                                "{context}: {:.2} x {:.2}, under the {want} px floor",
                                r.width, r.height
                            ));
                        }
                        edges.push((r.x, r.x + r.width));
                    }
                    // The options hug the start edge: in a column the dots line up, whatever each label's width.
                    if !horizontal && edges.len() == labels.len() {
                        let starts: Vec<f32> = edges
                            .iter()
                            .map(|(l, r)| if dir == Ltr { *l } else { *r })
                            .collect();
                        if starts.iter().any(|s| (s - starts[0]).abs() > EPS) {
                            failures.push(format!(
                                "{path:?} / {dir:?} / {labels:?}: the options do not share a start edge: {starts:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} option targets under the floor:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **A short option made wider than itself keeps its dot and label at the start edge.** At a token of 60 an option labelled "A"
/// is 60 wide and "Medium" is wider: if the room went to both sides, or to the wrong end under RTL, the dots of the column would
/// not line up. Read from the label's own bounds (the simulator's text selector) against the pointer target's edge, which is the
/// click's answer: the distance from the target's start edge to its label is the same for every option.
#[test]
fn a_short_option_made_wider_keeps_its_content_at_the_start_edge() {
    use iced_test::Simulator;
    let path = Path::Design {
        token: 60.0,
        label: 14.0,
    };
    let labels: &'static [&'static str] = &["A", "Medium"];
    let mut failures = Vec::new();
    for dir in [Ltr, Rtl] {
        let mut ui = Interface::new(view(path, labels, dir, false), 16.0);
        let mut sim = Simulator::new(view(path, labels, dir, false));
        let mut offsets = Vec::new();
        for name in labels {
            let target = ui.target(name).expect("the option answers a click");
            let text = sim
                .find(*name)
                .unwrap_or_else(|_| panic!("{name:?} is drawn"))
                .visible_bounds()
                .expect("the label is visible");
            offsets.push(match dir {
                Ltr => text.x - target.x,
                Rtl => (target.x + target.width) - (text.x + text.width),
            });
        }
        if (offsets[0] - offsets[1]).abs() > EPS {
            failures.push(format!(
                "{dir:?}: the label sits {:.2} px from its target's start edge in \"A\" and {:.2} in \"Medium\"",
                offsets[0], offsets[1]
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **An option in a room narrower than the floor lays out inside the room** (RFC-105: nothing is drawn past its parent). At a token of
/// 60 an "A" option is 60 wide; in a pane 50 wide it is the pane's width, and its target does not reach past the pane's edges, in a column and
/// in a row, in both directions. The floor is a floor where there is room: `Control` resolves it inside its limits, and so does `MinTarget`.
#[test]
fn an_option_in_a_room_narrower_than_the_floor_stays_inside_the_room() {
    const PANE: f32 = 50.0;
    const INSET: f32 = 16.0;
    let path = Path::Design {
        token: 60.0,
        label: 14.0,
    };
    let mut failures = Vec::new();
    for dir in [Ltr, Rtl] {
        for horizontal in [false, true] {
            let el: Element<'static, Msg> =
                container(group(path, SHORT, dir, horizontal).width(Length::Fixed(PANE)))
                    .padding(INSET)
                    .into();
            let mut ui = Interface::new(el, 16.0);
            for name in SHORT {
                let Some(r) = ui.target(name) else {
                    failures.push(format!(
                        "{dir:?} / {horizontal} / {name}: no point answers with this option"
                    ));
                    continue;
                };
                // Premise: it is still the floor that matters in height, and the room that bounds it in width.
                if r.x < INSET - EPS || r.x + r.width > INSET + PANE + EPS {
                    failures.push(format!(
                        "{dir:?} / {} / {name}: the target spans x {:.2}..{:.2}, the room {INSET}..{}",
                        if horizontal { "row" } else { "column" },
                        r.x,
                        r.x + r.width,
                        INSET + PANE
                    ));
                }
                if r.height < 60.0 - EPS {
                    failures.push(format!("{dir:?} / {name}: height {:.2} is under the floor of 60 where there is room", r.height));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
