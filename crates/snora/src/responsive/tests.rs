//! Tests for RFC-046's width exposure.
//!
//! - **Width reaches the closure**: a layout built through
//!   [`responsive_render`] receives a plausible width, checked against a
//!   [`Simulator`] constructed at a known, explicit window size.
//! - **Composition matches**: the z-stack produced through
//!   [`responsive_render`] behaves identically to [`crate::render::render`]
//!   for an equivalent layout — proven by exercising the *same*
//!   `render_semantics.rs`-style interaction (a body button click reaches
//!   its message) through the `Responsive`-wrapped path. This is possible
//!   because [`responsive_render`] calls [`crate::render::render`]
//!   directly (see the module documentation) — there is only one z-stack
//!   implementation to test.
//!
//! On coverage: `iced_test`'s simulator can exercise the closure being
//! called with a real width (both tests below prove this), but it cannot
//! exercise an *actual resize event* changing that width mid-session —
//! `Simulator` builds a `UserInterface` once, at a fixed size, and does
//! not simulate `window::Event::Resized`. That property (does the layout
//! actually rebuild when the window resizes) is demonstrated instead by
//! the runnable example under `examples/responsive/`, observable by
//! resizing the window — not asserted here, since asserting it would
//! require a capability this harness does not have. Stated explicitly per
//! the Handoff's coverage-honesty requirement, rather than claimed.

use super::*;
use iced::widget::{button, text};
use iced_test::{Simulator, simulator};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Pressed,
}

/// **P42 (A2-105, A2-107): the closure is given the window's whole width, in logical pixels, exactly.** The book: "`build` is
/// called with the width available to the layout, in logical pixels" (`docs/src/guides/responsive.md`), and the layout is the
/// window. At 800 x 600 the closure is given **800.0** and at 1024 x 768 **1024.0**, compared with `==` (the window sizes are the
/// expected values, written out; before this the assertion was `0.0..=800.0`, which `width - 1.0`, `width / 2.0` and `0.0` all
/// passed).
///
/// **What it would not catch:** a width that is right at these two sizes and wrong at another (a cap above 1024, say), and a
/// width that is right at the first call and wrong when the window is resized: the simulator lays out once and has no resize
/// event (the module documentation says why).
#[test]
fn width_reaches_the_closure() {
    for (window, want) in [
        (Size::new(800.0, 600.0), 800.0_f32),
        (Size::new(1024.0, 768.0), 1024.0),
    ] {
        let captured: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
        let captured_for_closure = Arc::clone(&captured);

        let element = responsive_render(move |width: f32| {
            captured_for_closure.lock().unwrap().push(width);
            AppLayout::new(text("body").into())
        });

        let _sim: Simulator<'_, Msg> =
            Simulator::with_size(iced::Settings::default(), window, element);

        let widths = captured.lock().unwrap().clone();
        assert!(
            !widths.is_empty(),
            "responsive_render's closure must be called during layout"
        );
        for width in widths {
            assert_eq!(
                width, want,
                "in a {} x {} window the closure was given {width}, not the window's width {want}",
                window.width, window.height
            );
        }
    }
}

#[test]
fn composition_matches_render_for_an_equivalent_layout() {
    let btn = |label: &'static str| -> Element<'static, Msg> {
        button(text(label)).on_press(Msg::Pressed).into()
    };

    let element = responsive_render(move |_width| AppLayout::new(btn("body")));

    let mut sim = simulator(element);
    sim.click("body").expect("body button should be reachable through responsive_render, exactly as through render() directly");
    let msgs: Vec<Msg> = sim.into_messages().collect();

    assert_eq!(
        msgs,
        vec![Msg::Pressed],
        "responsive_render must produce the same interactive z-stack as render()"
    );
}
