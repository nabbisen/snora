//! The focus ring at 200 % text, in the tightest places (RFC-144 step 2, Unit 1 section 5).
//!
//! `Tokens::with_text_scale` doubles the ring's **width** and moves its offset by as much (2 px wide and 4 out becomes 4 and 6;
//! high contrast, 3 and 5 becomes 6 and 8). Is the ring still whole where there is least room for it: the tab bar (one row and
//! wrapped), a chip row, the side bar in all three label modes, the five form controls, and a control at a scrollable's edge (where
//! RFC-147 grows the scroll by the ring's reach)? And does it stay clear of a filled button?
//!
//! **Each control is identified by what the pointer meets inside its box**, not by its place in the tree (an iced button takes no
//! focus from a click, so the focus is Tab's, and the pointer says what the box is): its centre, or for a `focus_only` control,
//! which shows its content's pointer (RFC-146 Unit 1) and so none over a radio group's gaps and selected option, the first
//! point of a 4 px grid over the box that answers. The ring is
//! read from pixels: the frame with the control focused against the same scene never focused, on each of the control's four
//! sides, on five lines across the centre of the edge (the worst of them), outward from the control's box. For each side: the **band** (unchanged pixels between
//! the box and the ring) and the **thickness** (the run of changed pixels that follows), in physical pixels.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`. Window scales 1.0 and 1.5.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::sweep::{self, Msg, rail};
use iced::widget::{column, container, row, scrollable};
use iced::{Element, Length, Point, Rectangle, Size};
use snora::design::{TextScale, Tokens, button, widget as dw};
use snora::{LayoutDirection, Tab, TabBar};

const WINDOW: Size = Size::new(480.0, 640.0);
const DIFF: i32 = 12;

type Make = Box<dyn Fn(&'static Tokens, LayoutDirection) -> Element<'static, Msg>>;

fn tabs(n: usize) -> TabBar<u8> {
    TabBar {
        tabs: [
            "Overview", "Activity", "Members", "Billing", "Settings", "Reports", "Archive", "Help",
        ]
        .iter()
        .take(n)
        .enumerate()
        .map(|(i, l)| Tab {
            id: i as u8,
            label: (*l).to_owned(),
            icon: None,
        })
        .collect(),
        active: 0,
    }
}

/// A scene is not flush with the window's edge: a ring drawn outside the window is not a ring a layout could have kept in.
fn padded(el: Element<'static, Msg>) -> Element<'static, Msg> {
    container(el)
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// A bar at the start edge, as the engine puts it: the right edge under RTL (a tooltip that opens toward the page needs the room).
fn at_start(el: Element<'static, Msg>, d: LayoutDirection) -> Element<'static, Msg> {
    let align = if d == LayoutDirection::Rtl {
        iced::alignment::Horizontal::Right
    } else {
        iced::alignment::Horizontal::Left
    };
    container(el)
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(align)
        .into()
}

fn scenes() -> Vec<(&'static str, Make)> {
    use dw::SideBarLabels as L;
    vec![
        (
            "tab bar, four tabs (wrapped)",
            Box::new(|t, d| padded(dw::app_tab_bar(t, tabs(4), &sweep::ON_TAB, d))),
        ),
        (
            "tab bar, eight tabs (wrapped)",
            Box::new(|t, d| padded(dw::app_tab_bar(t, tabs(8), &sweep::ON_TAB, d))),
        ),
        (
            "tab bar, two tabs (one row)",
            Box::new(|t, d| padded(dw::app_tab_bar(t, tabs(2), &sweep::ON_TAB, d))),
        ),
        (
            "chip row",
            Box::new(|t, _| {
                padded(
                    row![
                        snora::design::chip::filter(
                            t,
                            "Filter",
                            true,
                            Msg::Go,
                            snora::LayoutDirection::Ltr
                        ),
                        snora::design::chip::filter(
                            t,
                            "Other",
                            false,
                            Msg::Go,
                            snora::LayoutDirection::Ltr
                        ),
                        snora::design::chip::filter(
                            t,
                            "More",
                            false,
                            Msg::Go,
                            snora::LayoutDirection::Ltr
                        ),
                    ]
                    .spacing(t.spacing.sm)
                    .into(),
                )
            }),
        ),
        (
            "side bar, beneath",
            Box::new(|t, d| at_start(dw::app_side_bar_with(t, rail(4), d, L::Beneath), d)),
        ),
        (
            "side bar, beside",
            Box::new(|t, d| at_start(dw::app_side_bar_with(t, rail(4), d, L::Beside), d)),
        ),
        (
            "side bar, tooltip",
            Box::new(|t, d| at_start(dw::app_side_bar_with(t, rail(4), d, L::Tooltip), d)),
        ),
        (
            "checkbox",
            Box::new(|t, d| {
                padded(
                    snora::design::checkbox(t, true, d)
                        .label("Remember me")
                        .on_toggle(|_| Msg::Go)
                        .into(),
                )
            }),
        ),
        (
            "toggler",
            Box::new(|t, d| {
                padded(
                    snora::design::toggler(t, true, d)
                        .label("Dark mode")
                        .on_toggle(|_| Msg::Go)
                        .into(),
                )
            }),
        ),
        (
            "radio group",
            Box::new(|t, d| {
                padded(
                    snora::design::radio_group(
                        t,
                        ["Small", "Medium", "Large"],
                        Some(&"Medium"),
                        |_| Msg::Go,
                        d,
                    )
                    .into(),
                )
            }),
        ),
        (
            // Without `on_open_change` a select is disabled and no focus target.
            "select",
            Box::new(|t, d| {
                padded(
                    snora::design::select(
                        t,
                        ["Small", "Medium", "Large"],
                        Some(&"Medium"),
                        |_| Msg::Go,
                        d,
                    )
                    .on_open_change(|_| Msg::Go)
                    .into(),
                )
            }),
        ),
        (
            "slider",
            Box::new(|t, d| {
                padded(
                    snora::design::slider(t, 0.0..=100.0, 35.0, |_| Msg::Go, d)
                        .width(Length::Fixed(300.0))
                        .into(),
                )
            }),
        ),
        (
            "buttons at a scrollable's edge",
            Box::new(|t, _| {
                // A focused button is scrolled to the viewport's edge, where the ring has no room unless the scroll grows by its reach (RFC-147); the content has 8 px of its own around it, which is no less than the ring reaches at 200 % (6; 8 in high contrast).
                snora::render(snora::AppLayout::new(
                    container(
                        scrollable(
                            column(
                                (0..10)
                                    .map(|i| {
                                        button::primary(t, format!("Action {i}"), Msg::Go).into()
                                    })
                                    .collect::<Vec<Element<'static, Msg>>>(),
                            )
                            .spacing(t.spacing.sm)
                            .padding(8.0),
                        )
                        // Full width: iced draws its 10 px scrollbar **over** the content's end edge, so a scrollable that shrinks to
                        // its buttons would paint the scrollbar over their rings.
                        .width(Length::Fill)
                        .height(Length::Fixed(220.0)),
                    )
                    .padding([0.0, 20.0])
                    .into(),
                ))
            }),
        ),
    ]
}

/// A side: (the band, thickness) in physical pixels: how many unchanged pixels lie between the control's box and the first
/// changed one going outward, and how many changed pixels follow without a break. `(usize::MAX, 0)` for no ring at all.
type Side = (usize, usize);

fn changed(a: &[u8], b: &[u8], i: usize) -> bool {
    (0..3).any(|k| (i32::from(a[i * 4 + k]) - i32::from(b[i * 4 + k])).abs() > 8)
}

/// Left, right, top, bottom.
fn sides(clean: &[u8], focused: &[u8], bounds: Rectangle, scale: f32) -> [Side; 4] {
    let fw = (WINDOW.width * scale) as usize;
    let fh = (WINDOW.height * scale) as usize;
    let (x0, y0) = (
        (bounds.x * scale).round() as i32,
        (bounds.y * scale).round() as i32,
    );
    let (x1, y1) = (
        ((bounds.x + bounds.width) * scale).round() as i32,
        ((bounds.y + bounds.height) * scale).round() as i32,
    );
    let reach = (DIFF as f32 * scale) as i32;
    let at = |x: i32, y: i32| -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < fw
            && (y as usize) < fh
            && changed(clean, focused, y as usize * fw + x as usize)
    };
    let mut out = [(usize::MAX, 0); 4];
    for (k, o) in out.iter_mut().enumerate() {
        // Five lines across the centre of the edge (a pill's ring curves away from its box toward the corners), and the **worst**
        // of them: the thinnest ring, and among equals the band furthest out.
        let mid = if k < 2 { (y0 + y1) / 2 } else { (x0 + x1) / 2 };
        let mut worst: Option<Side> = None;
        for t in mid - 2..=mid + 2 {
            let pixel = |d: i32| match k {
                0 => at(x0 - 1 - d, t),
                1 => at(x1 + d, t),
                2 => at(t, y0 - 1 - d),
                _ => at(t, y1 + d),
            };
            let read = (0..=reach)
                .find(|&d| pixel(d))
                .map_or((usize::MAX, 0), |first| {
                    (
                        first as usize,
                        (first..=reach).take_while(|&d| pixel(d)).count(),
                    )
                });
            if worst.is_none_or(|(band, thick)| (read.1, band) < (thick, read.0)) {
                worst = Some(read);
            }
        }
        *o = worst.expect("five lines were read");
    }
    out
}

/// Where the focused target is **drawn**: its laid-out bounds less the translation of every scrollable around it (an operation
/// reports bounds as laid out).
fn drawn(rig: &mut Rig<Msg>) -> Option<Rectangle> {
    use iced::Vector;
    use iced_runtime::core::widget::operation::{Focusable, Scrollable};
    use iced_runtime::core::widget::{Id, Operation};
    #[derive(Default)]
    struct Shared {
        around: Vec<Vector>,
        entering: Option<Vector>,
        found: Option<Rectangle>,
    }
    struct Look(std::sync::Arc<std::sync::Mutex<Shared>>);
    impl Operation for Look {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            let entered = self.0.lock().unwrap().entering.take();
            if let Some(t) = entered {
                self.0.lock().unwrap().around.push(t);
            }
            operate(self);
            if entered.is_some() {
                self.0.lock().unwrap().around.pop();
            }
        }
        fn scrollable(
            &mut self,
            _: Option<&Id>,
            _: Rectangle,
            _: Rectangle,
            translation: Vector,
            _: &mut dyn Scrollable,
        ) {
            self.0.lock().unwrap().entering = Some(translation);
        }
        fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
            let mut s = self.0.lock().unwrap();
            if state.is_focused() && s.found.is_none() {
                let moved = s.around.iter().fold(Vector::ZERO, |a, t| a + *t);
                s.found = Some(bounds - moved);
            }
        }
    }
    let shared = std::sync::Arc::new(std::sync::Mutex::new(Shared::default()));
    rig.run(Box::new(Look(shared.clone())));
    shared.lock().unwrap().found
}

struct Reading {
    scene: &'static str,
    dir: LayoutDirection,
    target: usize,
    sides: [Side; 4],
}

fn read_all(tokens: &'static Tokens, scale: f32) -> Vec<Reading> {
    read_scenes(scenes(), tokens, scale)
}

fn read_scenes(
    scenes: Vec<(&'static str, Make)>,
    tokens: &'static Tokens,
    scale: f32,
) -> Vec<Reading> {
    let theme = sweep::design_theme(tokens);
    let mut out = Vec::new();
    for (name, make) in scenes {
        for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            let mut probe = Rig::sized(make(tokens, dir), WINDOW);
            let n = probe.targets().len();
            assert!(n > 0, "{name}: no focus target");
            for i in 0..n {
                let mut rig = Rig::sized(make(tokens, dir), WINDOW);
                rig.focus_at(i);
                rig.point_at(None);
                rig.redraw();
                assert_eq!(
                    rig.focused(),
                    vec![i],
                    "{name} {dir:?}: focus_at({i}) left {:?} focused",
                    rig.focused()
                );
                // The box is read after the focus: a scrollable has moved the control into view (RFC-147).
                let bounds = drawn(&mut rig).expect("the focused target is found");
                // Identified by what the pointer meets there, not by its place in the tree: the centre first, then a 4 px grid
                // over the box (a `focus_only` control shows its content's pointer, which is none over a radio group's gaps).
                let answers = |m: iced::mouse::Interaction| {
                    m != iced::mouse::Interaction::None && m != iced::mouse::Interaction::Idle
                };
                let centre = Point::new(
                    bounds.x + bounds.width / 2.0,
                    bounds.y + bounds.height / 2.0,
                );
                let grid = (0..)
                    .map(|k| bounds.y + 2.0 + 4.0 * k as f32)
                    .take_while(|y| *y < bounds.y + bounds.height)
                    .flat_map(|y| {
                        (0..)
                            .map(move |k| Point::new(bounds.x + 2.0 + 4.0 * k as f32, y))
                            .take_while(|p| p.x < bounds.x + bounds.width)
                    });
                let meets = std::iter::once(centre)
                    .chain(grid)
                    .map(|at| rig.interaction_at(at))
                    .find(|m| answers(*m));
                // **The one target the pointer cannot identify:** the title of an open header menu in the engine. RFC-164 F-6 keeps it in the
                // keyboard's reach (it is a focus target, with its ring) and leaves it under the cover for the pointer (a press on it is a
                // press outside the list), so nothing there answers the pointer, and that is what is asserted of it.
                if name == "header menu, open, long list" && i == 0 {
                    assert!(
                        meets.is_none(),
                        "{name} {dir:?}: the covered trigger answers the pointer ({meets:?})"
                    );
                } else {
                    assert!(
                        meets.is_some(),
                        "{name} {dir:?}: no point of target {i}'s box {bounds:?} is interactive under the pointer"
                    );
                }
                // **The pointer leaves again, and the interface is redrawn, before either frame.** A widget takes up hover at a
                // redraw, so a pointer left on the control would put hover in one frame and not the other, and the control's
                // whole body would read as changed pixels.
                rig.point_at(None);
                rig.redraw();
                let focused = rig.frame_scaled(&theme, scale);
                // The same frame, scroll and all, with the focus taken away.
                rig.run(Box::new(
                    iced_runtime::core::widget::operation::focusable::unfocus(),
                ));
                rig.redraw();
                let clean = rig.frame_scaled(&theme, scale);
                if let Ok(dir_out) = std::env::var("SNORA_RING_FRAMES") {
                    let w = (WINDOW.width * scale) as u32;
                    let h = (260.0 * scale) as u32;
                    let file = std::fs::File::create(format!(
                        "{dir_out}/{}-{:?}-{}-x{scale}-{}.png",
                        name.replace([' ', ','], "_"),
                        dir,
                        i,
                        tokens.text_scale().percent()
                    ))
                    .unwrap();
                    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
                    enc.set_color(png::ColorType::Rgba);
                    enc.set_depth(png::BitDepth::Eight);
                    enc.write_header()
                        .unwrap()
                        .write_image_data(&focused[..(w * h * 4) as usize])
                        .unwrap();
                }
                let sides = sides(&clean, &focused, bounds, scale);
                out.push(Reading {
                    scene: name,
                    dir,
                    target: i,
                    sides,
                });
            }
        }
    }
    out
}

fn leaked(scale: TextScale) -> &'static Tokens {
    Box::leak(Box::new(Tokens::light().with_text_scale(scale)))
}

/// The ring is whole at 200 %: on all four sides, the band clear and then as thick as the token says, wherever it is drawn. In `light`, and in high
/// contrast, whose ring is the widest and reaches furthest.
#[test]
fn the_ring_is_whole_at_200_percent_in_the_tightest_places() {
    for (preset, base, want_ring) in [
        ("light", Tokens::light(), (4.0, 6.0)),
        (
            "high_contrast_light",
            Tokens::high_contrast_light(),
            (6.0, 8.0),
        ),
    ] {
        let tokens: &'static Tokens =
            Box::leak(Box::new(base.with_text_scale(TextScale::Percent200)));
        assert_eq!(
            (tokens.focus.ring_width, tokens.focus.ring_offset),
            want_ring,
            "{preset}"
        );
        for scale in [1.0_f32, 1.5] {
            let want = (tokens.focus.ring_width * scale).round() as usize;
            let band =
                ((tokens.focus.ring_offset - tokens.focus.ring_width) * scale).round() as usize;
            for r in read_all(tokens, scale) {
                for (k, name) in ["left", "right", "top", "bottom"].iter().enumerate() {
                    let (gap, thick) = r.sides[k];
                    assert!(
                        thick + 1 >= want && gap.abs_diff(band) <= 1,
                        "{preset}: {} {:?} target {} at window scale {scale}: the {name} side of the ring is {thick} px thick, {gap} px out; want {want} px thick, {band} px out",
                        r.scene,
                        r.dir,
                        r.target
                    );
                }
            }
        }
    }
}

/// Thirty options of two lengths, open: taller than the window leaves it, so the list scrolls.
fn long_open_select() -> (&'static str, Make) {
    (
        "select, open, long list",
        Box::new(|t, d| {
            let options: Vec<String> = (0..30)
                .map(|i| format!("Option {i}{}", " and more".repeat(usize::from(i % 3 == 0))))
                .collect();
            padded(
                snora::design::select(t, options, None::<&String>, |_| Msg::Go, d)
                    .placeholder("Choose")
                    .on_open_change(|_| Msg::Go)
                    .opened(true)
                    .into(),
            )
        }),
    )
}

/// The header's dropdown, open with thirty items: the same shape of list as the select's.
fn long_open_menu() -> (&'static str, Make) {
    (
        "header menu, open, long list",
        Box::new(|t, d| {
            let header = dw::app_header(
                t,
                "App",
                vec![sweep::menu(0, "File", 30)],
                &sweep::ON_MENU,
                Some(&0u8),
                None,
                d,
            );
            let page: Element<'static, Msg> = column![].into();
            snora::design::render(snora::AppLayout::new(page).header(header).direction(d), t)
        }),
    )
}

/// The premise of the test below: some scrollable of the scene holds more than it shows.
fn scrolls(rig: &mut Rig<Msg>) -> bool {
    use iced_runtime::core::widget::operation::Scrollable;
    use iced_runtime::core::widget::{Id, Operation};
    struct Look(std::sync::Arc<std::sync::atomic::AtomicBool>);
    impl Operation for Look {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&Id>,
            bounds: Rectangle,
            content: Rectangle,
            _: iced::Vector,
            _: &mut dyn Scrollable,
        ) {
            if content.height > bounds.height + 1.0 {
                self.0.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
    }
    let found = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    rig.run(Box::new(Look(found.clone())));
    found.load(std::sync::atomic::Ordering::SeqCst)
}

/// The two dropdown lists snora draws, long enough to scroll: iced draws a scrollbar **over** the content unless it is embedded, and the items sit
/// inside the ring's reach of that edge (under `Rtl` every item hugs it).
#[test]
fn an_open_list_that_scrolls_keeps_its_items_rings_whole() {
    for (preset, base) in [
        ("light", Tokens::light()),
        ("high_contrast_light", Tokens::high_contrast_light()),
    ] {
        for ts in [TextScale::Percent100, TextScale::Percent200] {
            let tokens: &'static Tokens = Box::leak(Box::new(base.clone().with_text_scale(ts)));
            for list in [long_open_select, long_open_menu] {
                let name = list().0;
                for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
                    let mut rig = Rig::sized((list().1)(tokens, dir), WINDOW);
                    assert!(
                        scrolls(&mut rig),
                        "{preset} {ts:?} {dir:?} {name}: the premise, the list scrolls"
                    );
                    assert_eq!(
                        rig.targets().len(),
                        31,
                        "{name}: the trigger and thirty items"
                    );
                }
                for scale in [1.0_f32, 1.5] {
                    let want = (tokens.focus.ring_width * scale).round() as usize;
                    let band = ((tokens.focus.ring_offset - tokens.focus.ring_width) * scale)
                        .round() as usize;
                    for r in read_scenes(vec![list()], tokens, scale) {
                        for (k, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                            let (gap, thick) = r.sides[k];
                            assert!(
                                thick + 1 >= want && gap.abs_diff(band) <= 1,
                                "{preset} {ts:?} {:?} {name} target {} at window scale {scale}: the {side} side of the ring is {thick} px thick, {gap} px out; want {want} px thick, {band} px out",
                                r.dir,
                                r.target
                            );
                        }
                    }
                }
            }
        }
    }
}

/// The table the README prints: every control, side by side, band and thickness, at both window scales.
#[test]
#[ignore = "prints the table: run with --ignored --nocapture"]
fn the_ring_table() {
    for ts in [TextScale::Percent100, TextScale::Percent200] {
        let tokens = leaked(ts);
        for scale in [1.0_f32, 1.5] {
            println!(
                "RING text {}% window scale {scale}: (band, thickness) physical px, left right top bottom",
                ts.percent()
            );
            for r in read_all(tokens, scale) {
                println!(
                    "RING   {:<34} {:?} #{}: {:?}",
                    r.scene, r.dir, r.target, r.sides
                );
            }
        }
    }
}

/// A ring never touches its control (0.68), at every step. Along the middle of a primary button's left edge, outward from the box,
/// one entry per physical pixel: unchanged by the focus (the surface between), then the ring's ink. The band is the offset less the
/// width, 2 px.
#[test]
fn the_ring_never_touches_a_filled_button() {
    for ts in TextScale::ALL {
        let tokens = leaked(ts);
        let theme = sweep::design_theme(tokens);
        for scale in [1.0_f32, 2.0] {
            let make = || padded(button::primary(tokens, "Action", Msg::Go).into());
            let mut rig = Rig::sized(make(), WINDOW);
            let bounds = rig.targets()[0].bounds;
            rig.focus_at(0);
            rig.point_at(None);
            rig.redraw();
            let focused = rig.frame_scaled(&theme, scale);
            rig.run(Box::new(
                iced_runtime::core::widget::operation::focusable::unfocus(),
            ));
            rig.redraw();
            let clean = rig.frame_scaled(&theme, scale);
            let fw = (WINDOW.width * scale) as usize;
            let y = ((bounds.y + bounds.height / 2.0) * scale) as usize;
            let x0 = (bounds.x * scale).round() as usize;
            let pattern: String = (1..=(14.0 * scale) as usize)
                .map(|d| {
                    if changed(&clean, &focused, y * fw + x0 - d) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect();
            let band = pattern
                .find('#')
                .expect("a ring is drawn beside the button");
            println!("PATTERN {}% x{scale}: {pattern}", ts.percent());
            assert!(
                band + 1 >= (2.0 * scale) as usize,
                "text {}% window scale {scale}: {band} px between the button and its ring ({pattern})",
                ts.percent()
            );
        }
    }
}
