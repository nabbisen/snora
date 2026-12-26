//! **Crowded scenes: more than fits, for every snora surface that holds several things** (RFC-159 R-4).
//!
//! > Nothing snora draws disappears because there is no room for it, and nothing that cannot be seen can be pressed.
//!
//! `size_sweep.rs` looked for "a control out of reach", but every scene it drew fitted: none was crowded (RFC-159 F-3). This file draws
//! the scenes Unit 0 measured (`common/crowded.rs`: a dialog of 300 words, a side bar of 16 items, a context menu of 40, a sheet of 40
//! buttons, a footer of 14, a page of 30 buttons ...), on **both paths, both directions, both windows (800 x 600, 480 x 640) and the
//! five text steps**, and says of each cell:
//!
//! 1. **no control is laid out with no size** (read from the targets: a control that is, is a Tab stop on a build without R-3, which
//!    is how this reading fails on the code before the rule; with R-3 it is no target, which is what 3 reads);
//! 2. **each Tab stop is whole in sight when Tab reaches it** (a scroll area brings it in), so nothing that cannot be seen is a stop;
//! 3. for a surface that is snora's own (`Kind::Kept`): **it has every Tab stop it has when there is room**, which is the same scene
//!    in a window far larger than any of them. An application's own layout (`Kind::Own`) is held to 1 and 2 only: R-3 takes what has
//!    no room from the keyboard, and that is all snora can promise there.
//!
//! 4. **no control the keyboard is on is under a toast, and nor is its focus ring** (RFC-160 R-4: the toast stack stands aside); the scenes
//!    with a long toast over a page of buttons are what this reads, and every other scene has no toast in it to cover anything.
//!
//! The probe is validated first (`the_reading_sees_what_it_is_for`): a strip of controls with no room is read as having controls with no
//! size or lost stops, a roomy one as clean.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::crowded::{Kind, STEPS, Surface, WINDOWS, rig_for, surfaces};
use common::removal::Rig;
use common::shown::seen;
use common::sweep::Msg;
use common::toasts::{clear_with_reach, ring_reach};
use iced::Size;
use snora::LayoutDirection;

const HUGE: Size = Size::new(3200.0, 2400.0);
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

/// What a cell shows: the faults found in it, as words.
fn read_cell(
    s: &Surface,
    hold: Kind,
    engine: bool,
    d: LayoutDirection,
    window: Size,
    step: f32,
    stops_with_room: usize,
) -> Vec<String> {
    let mut faults = Vec::new();
    let mut rig: Rig<Msg> = rig_for(&*s.make, engine, step, d, window);
    let all = seen(&mut rig, window);
    let squeezed = all.iter().filter(|c| c.no_size()).count();
    if squeezed > 0 {
        faults.push(format!(
            "{squeezed} of {} controls laid out with no size",
            all.len()
        ));
    }
    if hold == Kind::Kept && all.len() != stops_with_room {
        faults.push(format!(
            "{} Tab stops, and {stops_with_room} when there is room",
            all.len()
        ));
    }
    let mut unseen = 0;
    let mut first = None;
    // The ring reaches the tokens' offset from the control on the design path, and 4 px on the engine's.
    let reach = if engine { 4.0 } else { ring_reach(step) };
    let (mut under, mut first_under) = (0, None);
    for i in 0..all.len() {
        rig.tab(false);
        rig.redraw();
        if !clear_with_reach(&mut rig, window, reach) {
            under += 1;
            first_under.get_or_insert(i);
        }
        let now = seen(&mut rig, window);
        if let Some(at) = now.iter().position(|c| c.focused) {
            let c = now[at];
            // **A control as tall as the window cannot be whole** (one radio group of 20 options is one Tab stop, 612 px tall, in a dialog
            // whose card is the window less its padding): then what a scroll area brings into sight is most of the window.
            let fills = c.layout.height >= 0.9 * window.height
                && c.shown.is_some_and(|r| r.height >= 0.9 * window.height);
            if !c.whole() && !fills {
                unseen += 1;
                first.get_or_insert(c);
            }
        }
    }
    if under > 0 {
        faults.push(format!(
            "{under} controls under a toast when Tab reached them (or their rings), the first stop {first_under:?}"
        ));
    }
    if unseen > 0 {
        faults.push(format!(
            "Tab reached {unseen} controls that are not whole in sight, the first {first:?}"
        ));
    }
    faults
}

fn sweep(only: Option<&str>) -> Vec<String> {
    let mut found = Vec::new();
    for s in surfaces() {
        if only.is_some_and(|o| !s.name.contains(o)) {
            continue;
        }
        for engine in [false, true] {
            for d in DIRECTIONS {
                for step in STEPS {
                    // The same scene with all the room it could want.
                    let mut roomy: Rig<Msg> = rig_for(&*s.make, engine, step, d, HUGE);
                    let room = roomy.targets().len();
                    drop(roomy);
                    for window in WINDOWS {
                        let faults = read_cell(&s, s.kind, engine, d, window, step, room);
                        for f in faults {
                            found.push(format!(
                                "{} | {} | {d:?} | {}x{} | {} %: {f}",
                                s.name,
                                if engine { "engine" } else { "design" },
                                window.width,
                                window.height,
                                (step * 100.0).round()
                            ));
                        }
                    }
                }
            }
        }
    }
    found
}

#[test]
fn every_crowded_scene_keeps_what_it_promises() {
    let found = sweep(None);
    assert!(
        found.is_empty(),
        "{} faults in the crowded scenes:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// Three controls in a strip `high` tall: a column gives each what is left, so a strip as tall as one gives the others nothing.
/// (A height of 0.4 px would also do; **not** `Fixed(0.0)`, which `column!` drops: Unit 0's review.)
fn strip(high: f32) -> Surface {
    use iced::Length;
    use iced::widget::{column, container, text};
    Surface {
        name: format!("strip {high} px"),
        kind: Kind::Kept,
        make: Box::new(move |t, d| {
            let mut col = column![].spacing(8);
            for i in 1..=3 {
                let label = format!("Control {i}");
                col = col.push(match t {
                    Some(t) => snora::design::control(t, text(label), d).on_press(Msg::Go),
                    None => snora::control(text(label), d).on_press(Msg::Go),
                });
            }
            let body = container(col).height(Length::Fixed(high));
            match t {
                Some(t) => {
                    snora::design::render(snora::AppLayout::new(body.into()).direction(d), t)
                }
                None => snora::render(snora::AppLayout::new(body.into()).direction(d)),
            }
        }),
    }
}

/// **The reading is validated first:** it finds what it is for, and finds nothing where there is nothing.
#[test]
fn the_reading_sees_what_it_is_for() {
    let window = WINDOWS[0];
    for engine in [false, true] {
        let squeezed = strip(31.0);
        let fine = strip(400.0);
        let mut roomy: Rig<Msg> = rig_for(&*fine.make, engine, 1.0, LayoutDirection::Ltr, window);
        let room = roomy.targets().len();
        assert_eq!(
            room, 3,
            "premise: the strip has three controls when there is room"
        );
        let faults = read_cell(
            &squeezed,
            Kind::Kept,
            engine,
            LayoutDirection::Ltr,
            window,
            1.0,
            room,
        );
        assert!(
            !faults.is_empty(),
            "engine={engine}: the reading found nothing wrong with a strip that has two controls with no room"
        );
        let faults = read_cell(
            &fine,
            Kind::Kept,
            engine,
            LayoutDirection::Ltr,
            window,
            1.0,
            room,
        );
        assert!(
            faults.is_empty(),
            "engine={engine}: it reports a strip with room: {faults:?}"
        );
    }
}
