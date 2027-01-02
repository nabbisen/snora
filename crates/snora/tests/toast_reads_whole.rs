//! **A toast shows its whole message** (RFC-160 R-1, R-2, R-4).
//!
//! > A toast's width grows with the text, as a sheet's does; what still does not fit scrolls, with the mark and the close control in
//! > place; the stack answers Page Up, Page Down, Home and End for the toast that has focus.
//!
//! Before 0.77 a toast was 340 px wide (360 with its mark) **at every text size**, and one taller than the window was cut at the bottom of its
//! box with nothing to say so (F-1): at 200 % text the longest message that was whole, under a title of five words, was 20 words in 800 x 600
//! and **5 in 320 x 480**.
//!
//! What each test says, one claim to a test:
//!
//! 1. at 100 % text a toast that fits is the size it was (and the probe is shown able to see a different one);
//! 2. a toast's width is in proportion to the body text and never more than the window less its margins;
//! 3. **the longest message of five kinds (English, Japanese, one long word, a title of two lines, the mark off) is read to its last line by
//!    the keys**, on both paths, in both directions, at the five text steps, in three windows; and **by the wheel** for a long error;
//! 4. the mark and the close control stay whole while the text scrolls;
//! 5. the keys: Page Down on a toast that scrolls, with focus on its close control, scrolls it and is taken; on a page control it is the page's;
//!    on a toast that fits it goes on to the page;
//! 6. the wheel: over a toast that scrolls it is the toast's at every place, at the ends too, and the page beneath does not move;
//! 7. a toast the reader is on does not expire while it scrolls;
//! 8. the scroll bar is there when, and only when, there is more.
//!
//! **The probe is validated first** (`the_reading_sees_a_cut_message`): the same reading is made of a message laid out in a window too small
//! for it and reports a cut, and of one in a window that holds it and reports none.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::time::{Duration, Instant};

use common::crowded::{El, STEPS, rig_for, tokens};
use common::removal::Rig;
use common::sweep::Msg;
use common::toasts::{
    DIRS, KINDS, Kind, TALL, WINDOWS, bare_page, cut, first_box, focused_id, frame_of, look,
    message, one_long_error, read_by_the_keys, read_by_the_wheel, region, text_is_cut, toast_page,
};
use iced::keyboard::key::Named;
use iced::widget::{column, scrollable, text};
use iced::{Length, Point, Size};
use iced_runtime::core::event::Status;
use snora::{AppLayout, LayoutDirection, Toast, ToastIntent, ToastLifetime, ToastPosition};

const PATHS: [bool; 2] = [false, true];

fn path(engine: bool) -> &'static str {
    if engine { "engine" } else { "design" }
}

/// A page that scrolls, to see whether a wheel over a toast moves it.
fn scrolling_page() -> El {
    scrollable(column((0..60).map(|i| text(format!("Page line {i}")).into())).spacing(6))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn page_offset(r: &mut Rig<Msg>) -> f32 {
    look(r).page().map_or(f32::NAN, |s| s.offset.y)
}

// ---- 0. the probe ---------------------------------------------------------------------------------------------------------------

/// **The reading is validated first.** `text_is_cut` compares a text as it is laid out with the same text in a window that is `TALL` high.
/// It says **cut** of a text in a box too short for it (a container of 100 px, which cuts it as a toast of 0.76 did), and **whole** of the
/// same text where it fits. (Without this, "nothing is cut" could be a reading that sees nothing, which is how the first measurement of this
/// RFC reported every toast as whole: the laid-out height alone was already clipped.) The toast's own reading, `read_by_the_keys`, is shown
/// failing on the code of 0.76 in the README of the unit.
#[test]
fn the_reading_sees_a_cut_message() {
    let make = |high: Option<f32>| {
        move |_: common::crowded::T, _: LayoutDirection| -> El {
            let words: El = text(message(Kind::English, 120))
                .width(Length::Fixed(300.0))
                .into();
            match high {
                Some(h) => iced::widget::container(words)
                    .height(Length::Fixed(h))
                    .into(),
                None => words,
            }
        }
    };
    let size = Size::new(480.0, 600.0);
    let mut cut_box = rig_for(&make(Some(100.0)), false, 1.0, LayoutDirection::Ltr, size);
    let mut roomy = rig_for(&make(Some(5000.0)), false, 1.0, LayoutDirection::Ltr, size);
    let mut tall = rig_for(
        &make(None),
        false,
        1.0,
        LayoutDirection::Ltr,
        Size::new(size.width, TALL),
    );
    assert!(
        text_is_cut(&mut cut_box, &mut tall, "The"),
        "a text in a box of 100 px is not reported cut"
    );
    // A window too short does the same: the container is as tall as the window.
    let mut short = rig_for(
        &make(Some(5000.0)),
        false,
        1.0,
        LayoutDirection::Ltr,
        Size::new(size.width, 100.0),
    );
    assert!(
        text_is_cut(&mut short, &mut tall, "The"),
        "a text in a window of 100 px is not reported cut"
    );
    assert!(
        !text_is_cut(&mut roomy, &mut tall, "The"),
        "a text in a box that holds it is reported cut"
    );
    // And a toast with five words is whole.
    assert!(
        !cut(
            Kind::English,
            false,
            LayoutDirection::Ltr,
            1.0,
            Size::new(800.0, 600.0),
            5
        ),
        "a message of five words is reported cut in 800 x 600"
    );
}

// ---- 1. a toast that fits is as it was ------------------------------------------------------------------------------------------

/// The toast of 0.76 at 100 % text: 340 px wide, 360 with the mark, and as tall as its text needs.
fn is_as_it_was(engine: bool, d: LayoutDirection, kind: Kind, n: usize) -> Result<(), String> {
    let size = Size::new(800.0, 600.0);
    let mut r = one_long_error(kind, engine, d, 1.0, size, n);
    let mut tall = one_long_error(kind, engine, d, 1.0, Size::new(size.width, TALL), n);
    let (Some(b), Some(natural)) = (first_box(&mut r), first_box(&mut tall)) else {
        return Err("no toast".into());
    };
    let width = if kind == Kind::MarkOff { 340.0 } else { 360.0 };
    let more = look(&mut r).scroll_in(b).is_some_and(|s| s.more());
    if (b.width - width).abs() > 0.6 {
        return Err(format!("{} px wide, not {width}", b.width));
    }
    if (b.height - natural.height).abs() > 0.6 {
        return Err(format!(
            "{} px tall, and {} px in a tall window",
            b.height, natural.height
        ));
    }
    if more {
        return Err("it has a scroll area with more to show".into());
    }
    Ok(())
}

#[test]
fn at_100_percent_a_toast_that_fits_is_the_size_it_was() {
    let mut faults = Vec::new();
    for engine in PATHS {
        for d in DIRS {
            for kind in [Kind::English, Kind::MarkOff, Kind::TwoLineTitle] {
                for n in [1, 5, 12] {
                    if let Err(f) = is_as_it_was(engine, d, kind, n) {
                        faults.push(format!("{} {d:?} {kind:?} {n}: {f}", path(engine)));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// ---- 2. the width ---------------------------------------------------------------------------------------------------------------

/// The body text a toast is measured with, on each path: the design path's `Typography::body`, the engine path's host text.
fn body_of(engine: bool, step: f32) -> f32 {
    if engine {
        16.0 * step
    } else {
        tokens(step).typography.body.size
    }
}

fn width_at(engine: bool, step: f32, size: Size) -> f32 {
    let mut r = one_long_error(Kind::English, engine, LayoutDirection::Ltr, step, size, 12);
    first_box(&mut r).expect("a toast").width
}

#[test]
fn a_toast_is_as_wide_as_the_body_text_asks_up_to_the_window_less_its_margins() {
    let mut faults = Vec::new();
    for engine in PATHS {
        for size in WINDOWS {
            let room = size.width - 48.0;
            for step in STEPS {
                let w = width_at(engine, step, size);
                // 360 at 16 px body text, in proportion above that, never narrower, never more than the room.
                let want = (360.0 * (body_of(engine, step) / 16.0).max(1.0)).min(room);
                if (w - want).abs() > 0.6 {
                    faults.push(format!(
                        "{} {size:?} {}%: {w} px wide, wanted {want}",
                        path(engine),
                        step * 100.0
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Larger text makes the toast wider where there is room: the claim of the test above, said in words so that it cannot be a formula that is
/// right for a wrong reason. In 800 x 600 at 200 % the toast is at least 1.5 times as wide as at 100 %.
#[test]
fn a_toast_is_wider_at_200_percent_text_than_at_100_where_there_is_room() {
    for engine in PATHS {
        let size = Size::new(800.0, 600.0);
        let (small, large) = (width_at(engine, 1.0, size), width_at(engine, 2.0, size));
        assert!(
            large >= 1.5 * small,
            "{}: {small} px at 100 % and {large} px at 200 %",
            path(engine)
        );
    }
}

// ---- 3. the end of the message --------------------------------------------------------------------------------------------------

fn read_cells<F: Fn(Kind, bool, LayoutDirection, f32, Size) -> common::toasts::Read>(
    kinds: &[Kind],
    windows: &[Size],
    read: F,
) -> Vec<String> {
    let mut found = Vec::new();
    for &kind in kinds {
        for engine in PATHS {
            for d in DIRS {
                for step in STEPS {
                    for &size in windows {
                        let read = read(kind, engine, d, step, size);
                        for fault in read.faults() {
                            found.push(format!(
                                "{kind:?} | {} | {d:?} | {}x{} | {} %: {fault}",
                                path(engine),
                                size.width,
                                size.height,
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
fn the_longest_message_is_read_to_its_last_line_by_the_keys() {
    let found = read_cells(&KINDS, &WINDOWS, read_by_the_keys);
    assert!(
        found.is_empty(),
        "{} cells where the end of a message cannot be read:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// A long error: 60 words, 150 characters of Japanese, read to the end with the wheel.
#[test]
fn a_long_error_is_read_to_its_last_line_by_the_wheel() {
    let mut found = Vec::new();
    for (kind, n) in [(Kind::English, 60), (Kind::Japanese, 150)] {
        for engine in PATHS {
            for d in DIRS {
                for step in STEPS {
                    for size in [WINDOWS[0], WINDOWS[2]] {
                        let read = read_by_the_wheel(kind, engine, d, step, size, n);
                        for fault in read.faults() {
                            found.push(format!(
                                "{kind:?} {n} | {} | {d:?} | {}x{} | {} %: {fault}",
                                path(engine),
                                size.width,
                                size.height,
                                (step * 100.0).round()
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "{} cells where the end of a long error cannot be read with the wheel:\n{}",
        found.len(),
        found.join("\n")
    );
}

// ---- 4. the mark and the close control stay -------------------------------------------------------------------------------------

/// While the text scrolls, the corner of the toast where its mark is does not change, and the message's area does (so the reading can see a
/// change). The mark is **not** in the scroll area.
#[test]
fn the_mark_stays_where_it_is_while_the_text_scrolls() {
    let size = WINDOWS[1];
    for engine in PATHS {
        for d in DIRS {
            for step in [1.0f32, 2.0] {
                let mut r = rig_for(
                    &move |t, d| {
                        toast_page(
                            t,
                            d,
                            Kind::English,
                            300,
                            1,
                            ToastPosition::TopEnd,
                            bare_page(),
                        )
                    },
                    engine,
                    step,
                    d,
                    size,
                );
                let b = first_box(&mut r).expect("a toast");
                let top = frame_of(&mut r);
                r.tab(false);
                r.redraw();
                r.key(Named::PageDown);
                r.key(Named::PageDown);
                let later = frame_of(&mut r);
                let scrolled = look(&mut r).scroll_in(b).map_or(0.0, |s| s.offset.y);
                assert!(
                    scrolled > 100.0,
                    "{} {d:?} {step}: the text scrolled by only {scrolled} px",
                    path(engine)
                );
                let em = body_of(engine, step);
                let w = size.width as u32;
                let mark_x = if d == LayoutDirection::Ltr {
                    b.x + 12.0
                } else {
                    b.x + b.width - 12.0 - em
                };
                let mark = iced::Rectangle {
                    x: mark_x,
                    y: b.y + 12.0,
                    width: em,
                    height: em,
                };
                let message = iced::Rectangle {
                    x: b.x + 12.0 + em + 4.0,
                    y: b.y + 12.0 + 3.0 * em,
                    width: b.width - 2.0 * (12.0 + em + 4.0),
                    height: 2.0 * em,
                };
                let message = if d == LayoutDirection::Ltr {
                    message
                } else {
                    iced::Rectangle {
                        x: b.x + 12.0 + 24.0 + em,
                        ..message
                    }
                };
                let (m0, m1) = (region(&top, w, mark), region(&later, w, mark));
                let (t0, t1) = (region(&top, w, message), region(&later, w, message));
                let blank = m0.chunks(4).all(|p| p == &m0[..4]);
                assert!(
                    !blank,
                    "{} {d:?} {step}: the mark's corner is blank: the reading sees nothing",
                    path(engine)
                );
                assert_eq!(
                    m0,
                    m1,
                    "{} {d:?} {step}: the mark moved or changed while the text scrolled",
                    path(engine)
                );
                assert_ne!(
                    t0,
                    t1,
                    "{} {d:?} {step}: the message's area did not change while the text scrolled",
                    path(engine)
                );
            }
        }
    }
}

// ---- 5. the keys ----------------------------------------------------------------------------------------------------------------

/// A page with one control, and a long error: Tab 1 is the page's control (the header has none here), Tab 2 the close control.
fn page_with_a_control_and_a_long_error(
    n: usize,
) -> impl Fn(common::crowded::T, LayoutDirection) -> El {
    move |t, d| {
        let control: El = match t {
            Some(t) => snora::design::button::primary(t, "A page control", Msg::Go).into(),
            None => snora::control(text("A page control"), d)
                .on_press(Msg::Go)
                .into(),
        };
        let body: El = column![control].padding(12).into();
        let layout = AppLayout::new(body).direction(d).toasts(vec![
            Toast::new(
                0,
                ToastIntent::Error,
                "Could not save the report",
                message(Kind::English, n),
                Msg::Go,
            )
            .persistent(),
        ]);
        match t {
            Some(t) => snora::design::render(layout, t),
            None => snora::render(layout),
        }
    }
}

fn toast_offset(r: &mut Rig<Msg>) -> f32 {
    let toast = first_box(r).expect("a toast");
    look(r).scroll_in(toast).map_or(0.0, |s| s.offset.y)
}

#[test]
fn page_down_with_focus_on_the_close_control_scrolls_the_toast_and_is_taken() {
    for engine in PATHS {
        let mut r = rig_for(
            &page_with_a_control_and_a_long_error(200),
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        r.tab(false);
        r.tab(false);
        r.redraw();
        let on = focused_id(&mut r).unwrap_or_default();
        assert!(
            on.contains("-close"),
            "{}: focus is on {on}, not a close control",
            path(engine)
        );
        let status = r.named(Named::PageDown, false);
        r.redraw();
        let after = toast_offset(&mut r);
        assert!(
            after > 50.0,
            "{}: Page Down moved the toast by {after} px",
            path(engine)
        );
        assert_eq!(
            status,
            Status::Captured,
            "{}: the key was not taken",
            path(engine)
        );
        // Home brings it back, and End takes it to the last line.
        r.named(Named::Home, false);
        r.redraw();
        assert!(
            toast_offset(&mut r) < 1.0,
            "{}: Home did not return to the start",
            path(engine)
        );
        r.named(Named::End, false);
        r.redraw();
        let toast = first_box(&mut r).unwrap();
        assert!(
            look(&mut r).scroll_in(toast).unwrap().at_end(),
            "{}: End did not reach the end",
            path(engine)
        );
        // Page Up goes back by a page, and keeps some of what was read in view.
        let at_end = toast_offset(&mut r);
        r.named(Named::PageUp, false);
        r.redraw();
        let up = toast_offset(&mut r);
        let view = look(&mut r).scroll_in(toast).unwrap().view.height;
        assert!(
            up < at_end && at_end - up < view,
            "{}: Page Up went from {at_end} to {up} in a view of {view}",
            path(engine)
        );
    }
}

#[test]
fn page_down_with_focus_on_a_page_control_is_not_the_toasts() {
    for engine in PATHS {
        let mut r = rig_for(
            &page_with_a_control_and_a_long_error(200),
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        r.tab(false);
        r.redraw();
        let on = focused_id(&mut r);
        assert!(
            !on.unwrap_or_default().contains("-close"),
            "{}: Tab 1 is the toast's",
            path(engine)
        );
        r.named(Named::PageDown, false);
        r.redraw();
        assert!(
            toast_offset(&mut r) < 1.0,
            "{}: the toast scrolled for a key meant for a control of the page",
            path(engine)
        );
    }
}

#[test]
fn page_down_on_a_toast_that_fits_goes_on_to_the_page() {
    for engine in PATHS {
        let mut r = rig_for(
            &page_with_a_control_and_a_long_error(5),
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        r.tab(false);
        r.tab(false);
        r.redraw();
        assert!(focused_id(&mut r).unwrap_or_default().contains("-close"));
        let status = r.named(Named::PageDown, false);
        assert_eq!(
            status,
            Status::Ignored,
            "{}: a toast with nothing to scroll took Page Down from the page",
            path(engine)
        );
    }
}

// ---- 6. the wheel ---------------------------------------------------------------------------------------------------------------

/// Over a toast that scrolls the wheel is the toast's: at every step, at the end too, and the page under it does not move. The page is a long
/// list, so that a wheel that reached it would scroll it.
#[test]
fn the_wheel_over_a_toast_that_scrolls_is_the_toasts_at_every_step_and_the_page_does_not_move() {
    for engine in PATHS {
        let mut r = rig_for(
            &move |t, d| {
                toast_page(
                    t,
                    d,
                    Kind::English,
                    300,
                    1,
                    ToastPosition::TopEnd,
                    scrolling_page(),
                )
            },
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        let b = first_box(&mut r).unwrap();
        let at = Point::new(b.center().x, b.y + 20.0);
        assert!(page_offset(&mut r) < 1.0);
        let mut ended = false;
        for i in 0..40 {
            let statuses = r.wheel(at, 1);
            r.redraw();
            assert_eq!(
                statuses[0],
                Status::Captured,
                "{}: step {i}: the wheel over a toast that scrolls was not taken",
                path(engine)
            );
            assert!(
                page_offset(&mut r) < 1.0,
                "{}: step {i}: the page under the toast scrolled",
                path(engine)
            );
            ended |= look(&mut r).scroll_in(b).is_some_and(|s| s.at_end());
        }
        assert!(
            ended,
            "{}: forty steps did not reach the end of 300 words",
            path(engine)
        );
        // The page does scroll off the toast, so the reading could see it move.
        r.wheel(Point::new(60.0, 300.0), 1);
        r.redraw();
        assert!(
            page_offset(&mut r) > 1.0,
            "{}: the page does not scroll even off the toast: the reading sees nothing",
            path(engine)
        );
    }
}

/// Up from the start of a toast that scrolls: the page under it, which has been scrolled, does not move.
#[test]
fn the_wheel_up_at_the_start_of_a_toast_does_not_scroll_the_page_under_it() {
    for engine in PATHS {
        let mut r = rig_for(
            &move |t, d| {
                toast_page(
                    t,
                    d,
                    Kind::English,
                    300,
                    1,
                    ToastPosition::TopEnd,
                    scrolling_page(),
                )
            },
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        // Scroll the page by wheeling off the toast, then wheel up over the toast.
        r.wheel(Point::new(60.0, 300.0), 3);
        r.redraw();
        let before = page_offset(&mut r);
        assert!(before > 1.0);
        let b = first_box(&mut r).unwrap();
        let at = Point::new(b.center().x, b.y + 20.0);
        r.point_at(Some(at));
        for _ in 0..3 {
            let _ = r.batch(&[iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
            })]);
            r.redraw();
        }
        assert!(
            (page_offset(&mut r) - before).abs() < 0.5,
            "{}: the page under the toast moved from {before} to {}",
            path(engine),
            page_offset(&mut r)
        );
    }
}

/// Over a toast that does **not** scroll the wheel goes where it went: the page under it is not scrolled by it either, because the toast
/// is a surface of its own (Unit 0 measured that the toast ignores the event and a page under it that was scrolled stayed).
#[test]
fn the_wheel_over_a_toast_that_fits_does_not_scroll_the_page_under_it() {
    for engine in PATHS {
        let mut r = rig_for(
            &move |t, d| {
                toast_page(
                    t,
                    d,
                    Kind::English,
                    5,
                    1,
                    ToastPosition::TopEnd,
                    scrolling_page(),
                )
            },
            engine,
            1.0,
            LayoutDirection::Ltr,
            WINDOWS[0],
        );
        let b = first_box(&mut r).unwrap();
        let at = Point::new(b.center().x, b.y + 20.0);
        for _ in 0..5 {
            r.wheel(at, 1);
            r.redraw();
        }
        assert!(
            page_offset(&mut r) < 1.0,
            "{}: the wheel over a toast that fits scrolled the page under it by {}",
            path(engine),
            page_offset(&mut r)
        );
        // The page does scroll off the toast, so that the reading could see it move.
        r.wheel(Point::new(60.0, 300.0), 1);
        r.redraw();
        assert!(
            page_offset(&mut r) > 1.0,
            "{}: the page does not scroll even off the toast: the reading sees nothing",
            path(engine)
        );
    }
}

// ---- 7. the time ----------------------------------------------------------------------------------------------------------------

/// A toast that expires and scrolls: its time does not run while the pointer is on it or focus is on its close control, and runs again, whole,
/// when they are gone.
#[test]
fn a_toast_the_reader_is_on_does_not_expire_while_it_scrolls() {
    let base = Instant::now() + Duration::from_secs(3600);
    let at = |ms: u64| base + Duration::from_millis(ms);
    let size = WINDOWS[0];
    let make = || -> El {
        snora::render(
            AppLayout::new(scrolling_page())
                .toasts(vec![
                    Toast::new(
                        0,
                        ToastIntent::Info,
                        "Saved",
                        message(Kind::English, 300),
                        Msg::Go,
                    )
                    .with_lifetime(ToastLifetime::seconds(5)),
                ])
                .toast_position(ToastPosition::TopEnd),
        )
    };
    for (label, how) in [
        ("nobody on it", 0),
        ("the pointer on it, the wheel scrolling it", 1),
        ("focus on its close control, End pressed", 2),
        ("the pointer on it, then gone", 3),
    ] {
        let mut r = Rig::at(make(), size, at(0));
        let b = first_box(&mut r).unwrap();
        match how {
            1 | 3 => {
                r.point_at(Some(b.center()));
                r.redraw_at(at(100));
                r.wheel(b.center(), 3);
            }
            2 => {
                // The first stop here is the page's text (`scrolling_page` scrolls, and has no control), not the toast: Tab on until a control
                // has focus, which is the toast's close control.
                for _ in 0..3 {
                    if !r.focused().is_empty() {
                        break;
                    }
                    r.tab(false);
                    r.redraw_at(at(100));
                }
                assert!(
                    !r.focused().is_empty(),
                    "premise: Tab reached the close control"
                );
                r.key(Named::End);
            }
            _ => {}
        }
        r.redraw_at(at(200));
        r.redraw_at(at(4_000));
        let before_the_time = r.messages.len();
        r.redraw_at(at(6_000));
        let after_the_time = r.messages.len();
        r.redraw_at(at(30_000));
        let much_later = r.messages.len();
        match how {
            0 => assert_eq!((before_the_time, after_the_time), (0, 1), "{label}"),
            1 | 2 => assert_eq!(
                much_later, 0,
                "{label}: it expired while the reader was on it"
            ),
            _ => {
                assert_eq!(much_later, 0, "{label}");
                r.point_at(None);
                r.redraw_at(at(31_000));
                r.redraw_at(at(35_000));
                assert_eq!(
                    r.messages.len(),
                    0,
                    "{label}: its time did not start again, whole, when the pointer left"
                );
                r.redraw_at(at(37_000));
                assert_eq!(
                    r.messages.len(),
                    1,
                    "{label}: it never expired once the pointer had left"
                );
            }
        }
    }
}

// ---- 8. the scroll bar ----------------------------------------------------------------------------------------------------------

/// The scroll bar is the only sign that there is more: a toast that scrolls draws it, and one that fits draws none. Read as the pixels at the
/// toast's end edge, where the bar is, between a toast that scrolls and the same toast with a short message.
#[test]
fn a_toast_that_scrolls_draws_a_scroll_bar_and_one_that_fits_does_not() {
    let size = WINDOWS[0];
    for engine in PATHS {
        let drawn = |n: usize| {
            let mut r = rig_for(
                &move |t, d| {
                    toast_page(
                        t,
                        d,
                        Kind::English,
                        n,
                        1,
                        ToastPosition::TopEnd,
                        bare_page(),
                    )
                },
                engine,
                1.0,
                LayoutDirection::Ltr,
                Size::new(size.width, 200.0),
            );
            let b = first_box(&mut r).unwrap();
            let scroll = look(&mut r)
                .scroll_in(b)
                .expect("the text is in a scroll area");
            let frame = frame_of(&mut r);
            // The pixels along the scroll area's end edge, where the bar is: do they differ from the toast's fill?
            let x = (scroll.view.x + scroll.view.width - 3.0) as u32;
            let fill = region(
                &frame,
                size.width as u32,
                iced::Rectangle {
                    x: b.x + 5.0,
                    y: b.y + b.height / 2.0,
                    width: 1.0,
                    height: 1.0,
                },
            );
            let strip = region(
                &frame,
                size.width as u32,
                iced::Rectangle {
                    x: x as f32,
                    y: scroll.view.y + 2.0,
                    width: 1.0,
                    height: (scroll.view.height - 4.0).max(1.0),
                },
            );
            (scroll.more(), strip.chunks(4).any(|p| p[..3] != fill[..3]))
        };
        let (scrolls, bar) = drawn(300);
        assert!(
            scrolls && bar,
            "{}: a toast that scrolls draws no bar (scrolls {scrolls}, a mark at the edge {bar})",
            path(engine)
        );
        let (scrolls, bar) = drawn(2);
        assert!(
            !scrolls && !bar,
            "{}: a toast that fits draws a bar or scrolls (scrolls {scrolls}, a mark at the edge {bar})",
            path(engine)
        );
    }
}
