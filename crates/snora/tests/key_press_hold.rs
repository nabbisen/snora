//! The held key press, through the engine's page (RFC-151 Unit 2).
//!
//! The in-crate tests (`snora-interaction`'s `key_press_tests`) read the status a control's style is given. These read **pixels**,
//! on the controls an application has (the removal scenes of RFC-120: a chip's x, a notice's dismiss, a row of a `snora::list`,
//! a toast, a breadcrumb), inside `snora::render`'s page, with its `Inert` tracker.
//!
//! Every case presses the removal control **from the keyboard with Space** (Tab to it, the key down), lets the application
//! rebuild without what the press removed, and **the key is still down**. Then, for every focus target on the page:
//!
//! - **no control but the pressed one shows a press**: the frame is the one a clean page shows with focus on the same control
//!   and nothing held (the control that takes a removed row's place inherits the removed one's state by position, and must
//!   not inherit its key); and
//! - **after the key's release the frame is the same**, so a hold that was only hidden while something else was true, or
//!   that waited for the release of a key that was never the control's, would show.
//!
//! The pressed control itself is read **while the key is down, before the rebuild**: `held_look_is_drawn` says in which cases
//! the press is visible today (a fill that differs) and in which it is not (the ring will show it; that is not this unit's).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia). A wgpu run must use `--test-threads=1`.

#![cfg(all(feature = "widgets", feature = "design"))]

mod common;
use common::removal::{Rig, backend};
use common::removal_scenes::{Case, Msg, cases, names};
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Event as KeyEvent, Key, Location, Modifiers};
use iced_runtime::core::Event;

fn space_up() -> Event {
    Event::Keyboard(KeyEvent::KeyReleased {
        key: Key::Named(Named::Space),
        modified_key: Key::Named(Named::Space),
        physical_key: Physical::Code(Code::Space),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
    })
}

fn space_down(rig: &mut Rig<Msg>) {
    let status = rig.press_on(
        Key::Named(Named::Space),
        Physical::Code(Code::Space),
        Modifiers::empty(),
    );
    assert_eq!(
        status,
        iced_runtime::core::event::Status::Captured,
        "premise: the control took the key"
    );
}

/// A page on `ids`, focus on target `at`, nothing held: what a frame must equal where nothing is pressed.
fn clean(case: &Case, ids: &[u8], focused: &[usize]) -> Rig<Msg> {
    let mut rig = Rig::new(case.view(ids, false));
    if let Some(at) = focused.first() {
        rig.focus_at(*at);
    }
    rig.redraw();
    rig
}

/// The removal control's index in Tab order.
fn index_of(case: &Case, pressed: u8) -> usize {
    let view = |ids: &[u8]| case.view(ids, false);
    let removal = (case.removal)(pressed);
    names(view, case.ids)
        .iter()
        .position(|n| *n == removal.0)
        .unwrap_or_else(|| panic!("{}: no control publishes {removal:?}", case.name))
}

/// What the held key does, in every case and for every pressed control.
#[test]
fn the_control_that_takes_a_removed_ones_place_never_shows_its_held_key() {
    println!("\n## held key press through the page ({})\n", backend());
    println!("| case | pressed | drawn while held |");
    println!("|---|---|---|");
    for case in cases() {
        for pressed in case.pressed {
            let index = index_of(&case, *pressed);
            let press = || {
                let mut rig = Rig::new(case.view(case.ids, false));
                for _ in 0..=index {
                    rig.tab(false);
                }
                assert_eq!(
                    rig.focused(),
                    [index],
                    "{} {pressed}: premise: Tab found it",
                    case.name
                );
                rig.redraw();
                rig
            };

            // First, what the press looks like while the key is down, with the page as it was.
            let mut rig = press();
            let at_rest = rig.frame();
            space_down(&mut rig);
            assert_eq!(
                rig.messages,
                [(case.removal)(*pressed)],
                "{} {pressed}: premise: the key pressed it",
                case.name
            );
            rig.redraw();
            let held = rig.frame();
            // **Which presses draw a fill today is stated, not read back:** a toast's close draws no pressed state of
            // its own (its look is the ring's, which is another unit's), and every other control here does.
            assert_eq!(
                held != at_rest,
                !case.name.starts_with("toast"),
                "{} {pressed}: whether a key press changes the frame today",
                case.name
            );
            println!(
                "| {} | {pressed} | {} |",
                case.name,
                if held == at_rest {
                    "nothing: waits for the ring"
                } else {
                    "a pressed fill"
                }
            );

            // Then as the runtime does it: the application rebuilds **before** the next frame, without what the press
            // removed, and the key is still down. (A frame in between would let the tracker settle the press first, on
            // the tree as it was.)
            let mut rig = press();
            space_down(&mut rig);
            rig.messages.clear();
            let left = (case.after)(case.ids, *pressed);
            let mut rig = rig.rebuilt(case.view(&left, false));
            rig.redraw();
            let focused = rig.focused();
            for stage in ["key still down", "key released"] {
                if stage == "key released" {
                    let _ = rig.batch(&[space_up()]);
                    rig.redraw();
                }
                let mut plain = clean(&case, &left, &focused);
                assert!(
                    rig.frame() == plain.frame(),
                    "{} (pressed {pressed}), {stage}: the page is not drawn as one with focus on {focused:?} and nothing held: \
                     a control shows a press it was never given",
                    case.name
                );
            }
        }
    }
}
