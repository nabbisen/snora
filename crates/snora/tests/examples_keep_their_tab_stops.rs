//! **The examples keep every Tab stop** (RFC-159 Unit 3, added 2026-12-24).
//!
//! People copy the examples. In Unit 0, a control laid out with no size lost its Tab stop (R-3), and that took 1 to 5 stops from the
//! workbench, sheet, toast, header menu and breadcrumb examples in a narrow window or with large text: their own rows of controls
//! did not wrap, so the last controls of a row were given no room. The examples' own rows wrap (`Row::wrap`), and this file draws each
//! example's own `view` at **480 x 640 and at 800 x 600, at each of the five text sizes**, and says, for each:
//!
//! 1. **no control is laid out with no size** (read from the targets: on a build without R-3 a squeezed control is still a Tab stop,
//!    and has no size; with R-3 it is no Tab stop, which is what 2 reads);
//! 2. **it has every Tab stop it has when there is room** (the same example, as wide as the window and 4000 px tall): the number of
//!    Tab stops does not change with the room.
//!
//! **At 100 % in their own windows the examples do not change:** nothing here asks them to be different there (the size the examples'
//! windows open at is not among the cells, and 800 x 600 at 100 % is: a cell that passed before and passes now).
//!
//! # How the examples are drawn
//!
//! Each example's `main.rs` is included by path (as `workbench.rs` includes the workbench), so no code is copied: the example and its
//! test cannot drift. The accepted cost is the words `pub(crate)` on the example's `App` and `view`. The example's `fn main`, and
//! what the test does not call, are `dead_code` here; its messages and ids are private, which `private_interfaces` says of a
//! `pub(crate)` method that returns them, and the example is the application, not an interface.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::shown::seen;
use iced::Size;

#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/breadcrumb/src/main.rs"]
mod breadcrumb;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/context_menu/src/main.rs"]
mod context_menu;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/dialog/src/main.rs"]
mod dialog;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/header_menu/src/main.rs"]
mod header_menu;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/hello/src/main.rs"]
mod hello;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/multi_view/src/main.rs"]
mod multi_view;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/responsive/src/main.rs"]
mod responsive;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/rtl/src/main.rs"]
mod rtl;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/sheet/src/main.rs"]
mod sheet;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/skeleton/src/main.rs"]
mod skeleton;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/starter/src/main.rs"]
mod starter;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/tab/src/main.rs"]
mod tab;
#[allow(dead_code, unused, private_interfaces, clippy::all)]
#[path = "../../../examples/toast/src/main.rs"]
mod toast;

const WINDOWS: [Size; 2] = [Size::new(800.0, 600.0), Size::new(480.0, 640.0)];
const STEPS: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

/// Draws the example's own view in every cell and reads it. Every cell is read, and all that is wrong is said at the end.
/// `same_width`: the example arranges itself by width (`responsive`), so the room it is compared with is as wide as the window.
fn keeps_every_stop<M: Clone + 'static>(
    name: &str,
    same_width: bool,
    draw: impl Fn(Size, f32) -> Rig<M>,
) {
    let mut faults = Vec::new();
    for window in WINDOWS {
        for step in STEPS {
            let label = format!(
                "{name} {}x{} at {} %",
                window.width,
                window.height,
                step * 100.0
            );
            let mut rig = draw(window, 16.0 * step);
            let stops = rig.targets().len();
            let squeezed = seen(&mut rig, window)
                .iter()
                .filter(|s| s.no_size())
                .count();
            if squeezed > 0 {
                faults.push(format!(
                    "{label}: {squeezed} controls are laid out with no size"
                ));
            }
            // The same example with room: far larger than the window, or as wide as it for an example that arranges itself by width.
            let room = if same_width {
                Size::new(window.width, 4000.0)
            } else {
                Size::new(3200.0, 4000.0)
            };
            let mut roomy = draw(room, 16.0 * step);
            let all = roomy.targets().len();
            if stops != all {
                // What has no room, by its words: a control's text is laid out as small as the control is.
                let gone: Vec<String> = rig
                    .text_runs()
                    .into_iter()
                    .filter(|(_, r)| r.width < 1.0 || r.height < 1.0)
                    .map(|(t, r)| format!("{t:?} {:.0}x{:.0}", r.width, r.height))
                    .collect();
                faults.push(format!(
                    "{label}: {stops} Tab stops, and {all} when there is room; no room for {gone:?}"
                ));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} cells are wrong:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

macro_rules! sweep {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                keeps_every_stop(stringify!($name), stringify!($name) == "responsive", |size, host| {
                    let app: &'static $name::App = Box::leak(Box::new($name::App::default()));
                    Rig::sized_hosted(app.view(), size, host)
                });
            }
        )*
    };
}

sweep!(
    breadcrumb,
    context_menu,
    dialog,
    header_menu,
    hello,
    multi_view,
    responsive,
    rtl,
    sheet,
    skeleton,
    starter,
    tab,
    toast,
);

/// The workbench is already included by `workbench.rs`; its own file holds its scenes. Its default view is drawn here too, by
/// path again (a second module of the same file, which is what `#[path]` is for).
#[allow(dead_code, unused, clippy::all)]
#[path = "../../../examples/workbench/src/main.rs"]
mod workbench_example;

#[test]
fn workbench() {
    keeps_every_stop("workbench", false, |size, host| {
        let app: &'static workbench_example::Workbench =
            Box::leak(Box::new(workbench_example::Workbench::default()));
        Rig::sized_hosted(app.view(), size, host)
    });
}
