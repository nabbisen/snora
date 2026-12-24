//! The tab bar continues on a further row when its tabs do not fit (RFC-144 step 2, Unit 1 section 3, clip A).
//!
//! Unit 0 drew a four-tab bar at 200 % text in a 480 px window: three tabs, and nothing showing that a fourth existed. A reader
//! who cannot see that a tab exists cannot know it is missing, so none is squeezed, scrolled out of sight or cut: the tabs
//! continue on a further row, each row starting at the start edge (the right edge under RTL), the active tab's mark drawn
//! wherever it is, and Tab going row by row, start to end.
//!
//! Both paths are measured: `snora::widget::app_tab_bar` (host text size) and `snora::design::widget::app_tab_bar`
//! (token sizes, at the text scale). Renderer follows `ICED_TEST_BACKEND`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::{Element, Rectangle, Size};
use iced_runtime::core::widget::operation::Focusable;
use iced_runtime::core::widget::{Id, Operation};
use snora::design::{TextScale, Tokens};
use snora::{LayoutDirection, Tab, TabAction, TabBar};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Tab(TabAction<u8>),
}
static ON_ACTION: fn(TabAction<u8>) -> Msg = Msg::Tab;

const WINDOW: Size = Size::new(480.0, 640.0);
const NAMES: [&str; 8] = [
    "Overview", "Activity", "Members", "Billing", "Settings", "Reports", "Archive", "Help",
];

fn bar(n: usize, active: u8) -> TabBar<u8> {
    TabBar {
        tabs: NAMES
            .iter()
            .take(n)
            .enumerate()
            .map(|(i, l)| Tab {
                id: i as u8,
                label: (*l).to_owned(),
                icon: None,
            })
            .collect(),
        active,
    }
}

fn designed(tokens: &Tokens, n: usize, active: u8, dir: LayoutDirection) -> Element<'static, Msg> {
    let tokens: &'static Tokens = Box::leak(Box::new(tokens.clone()));
    snora::design::widget::app_tab_bar(tokens, bar(n, active), &ON_ACTION, dir)
}

fn plain(n: usize, active: u8, dir: LayoutDirection) -> Element<'static, Msg> {
    snora::widget::app_tab_bar(bar(n, active), &ON_ACTION, dir)
}

/// The focus targets' bounds in the order the tree reports them, which is the order Tab visits them.
fn focus_order(rig: &mut Rig<Msg>) -> Vec<Rectangle> {
    struct Collect(Arc<Mutex<Vec<Rectangle>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
            self.0.lock().unwrap().push(bounds);
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    out.lock().unwrap().clone()
}

/// Rows, as the distinct tops of the tabs, in order.
fn rows(tabs: &[Rectangle]) -> Vec<f32> {
    let mut tops: Vec<f32> = Vec::new();
    for t in tabs {
        if !tops.iter().any(|y| (y - t.y).abs() < 1.0) {
            tops.push(t.y);
        }
    }
    tops
}

fn check_wrapped(label: &str, tabs: &[Rectangle], n: usize, dir: LayoutDirection, pad: f32) {
    assert_eq!(tabs.len(), n, "{label}: every tab is a focus target");
    for (i, t) in tabs.iter().enumerate() {
        assert!(
            t.width > 0.0 && t.height > 0.0,
            "{label}: tab {i} has no size: {t:?}"
        );
        assert!(
            t.x >= -0.5 && t.x + t.width <= WINDOW.width + 0.5,
            "{label}: tab {i} is cut by the window's edge: {t:?}"
        );
    }
    // Reading order is the tree order: row by row, start to end.
    for pair in tabs.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let same_row = (a.y - b.y).abs() < 1.0;
        if same_row {
            match dir {
                LayoutDirection::Ltr => {
                    assert!(b.x > a.x, "{label}: LTR order within a row {a:?} {b:?}")
                }
                LayoutDirection::Rtl => {
                    assert!(b.x < a.x, "{label}: RTL order within a row {a:?} {b:?}")
                }
            }
        } else {
            assert!(
                b.y > a.y,
                "{label}: the next tab is on a later row {a:?} {b:?}"
            );
        }
    }
    // Each row starts at the start edge.
    for top in rows(tabs) {
        let row: Vec<&Rectangle> = tabs.iter().filter(|t| (t.y - top).abs() < 1.0).collect();
        let first = row[0];
        match dir {
            LayoutDirection::Ltr => {
                assert!(
                    (first.x - pad).abs() < 0.5,
                    "{label}: row at {top} starts at {} not {pad}",
                    first.x
                )
            }
            LayoutDirection::Rtl => assert!(
                (first.x + first.width - (WINDOW.width - pad)).abs() < 0.5,
                "{label}: row at {top} starts at right edge {} not {}",
                first.x + first.width,
                WINDOW.width - pad
            ),
        }
    }
}

/// Where the active tab's mark is drawn, read from pixels: the frame with tab `k` active against the frame with none active.
fn mark_is_on(tokens: &Tokens, n: usize, k: u8, dir: LayoutDirection, tab: Rectangle) -> bool {
    let theme = common::sweep::design_theme(Box::leak(Box::new(tokens.clone())));
    let mut with = Rig::sized(designed(tokens, n, k, dir), WINDOW);
    let mut without = Rig::sized(designed(tokens, n, 99, dir), WINDOW);
    let (a, b) = (
        with.frame_scaled(&theme, 1.0),
        without.frame_scaled(&theme, 1.0),
    );
    let w = WINDOW.width as usize;
    let mut inside = 0usize;
    let mut outside = 0usize;
    for (i, (p, q)) in a
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .enumerate()
    {
        if p != q {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            if x >= tab.x - 1.0
                && x <= tab.x + tab.width + 1.0
                && y >= tab.y - 1.0
                && y <= tab.y + tab.height + 4.0
            {
                inside += 1;
            } else {
                outside += 1;
            }
        }
    }
    inside > 0 && outside == 0
}

#[test]
fn at_200_percent_in_480_the_tabs_continue_on_a_further_row_and_none_is_lost() {
    let tokens = Tokens::light().with_text_scale(TextScale::Percent200);
    let pad = tokens.spacing.md;
    for n in [4usize, 8] {
        for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            let mut rig = Rig::sized(designed(&tokens, n, 0, dir), WINDOW);
            let tabs = focus_order(&mut rig);
            let label = format!("design, {n} tabs, {dir:?}");
            assert!(
                rows(&tabs).len() >= 2,
                "{label}: expected the bar to wrap, rows {:?}",
                rows(&tabs)
            );
            check_wrapped(&label, &tabs, n, dir, pad);
        }
    }
}

#[test]
fn the_active_tabs_mark_is_drawn_on_the_first_row_and_on_the_last() {
    let tokens = Tokens::light().with_text_scale(TextScale::Percent200);
    for n in [4usize, 8] {
        for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            let mut rig = Rig::sized(designed(&tokens, n, 0, dir), WINDOW);
            let tabs = focus_order(&mut rig);
            for k in [0usize, n - 1] {
                assert!(
                    mark_is_on(&tokens, n, k as u8, dir, tabs[k]),
                    "{n} tabs, {dir:?}: tab {k}'s mark is not drawn at its place {:?}",
                    tabs[k]
                );
            }
            let first_row = rows(&tabs)[0];
            let last_row = *rows(&tabs).last().unwrap();
            assert!(
                last_row > first_row,
                "{n} tabs, {dir:?}: the last tab is on a later row"
            );
            assert!((tabs[0].y - first_row).abs() < 1.0 && (tabs[n - 1].y - last_row).abs() < 1.0);
        }
    }
}

/// The engine path takes the host's `default_text_size` (32 px is 200 % of the standard 16): its bar wraps too, in both
/// directions, and every tab's label stays inside the window.
#[test]
fn the_unstyled_bar_wraps_too_at_the_hosts_larger_text() {
    use iced_test::Simulator;
    for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let settings = iced::Settings {
            default_text_size: 32.0.into(),
            ..iced::Settings::default()
        };
        let mut ui = Simulator::with_size(settings, WINDOW, plain(8, 0, dir));
        let mut tops: Vec<f32> = Vec::new();
        let mut order: Vec<(f32, f32)> = Vec::new();
        for name in NAMES {
            let b = ui
                .find(name)
                .expect("every tab's label is drawn")
                .visible_bounds()
                .expect("and visible");
            assert!(
                b.x >= 0.0 && b.x + b.width <= WINDOW.width,
                "{dir:?} {name}: cut by the window: {b:?}"
            );
            if !tops.iter().any(|y| (y - b.y).abs() < 2.0) {
                tops.push(b.y);
            }
            order.push((b.y, b.x));
        }
        assert!(
            tops.len() >= 2,
            "{dir:?}: eight tabs at 32 px do not fit one row of 480: rows {tops:?}"
        );
        for w in order.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a.0 - b.0).abs() < 2.0 {
                match dir {
                    LayoutDirection::Ltr => assert!(b.1 > a.1, "{dir:?}: order {a:?} {b:?}"),
                    LayoutDirection::Rtl => assert!(b.1 < a.1, "{dir:?}: order {a:?} {b:?}"),
                }
            } else {
                assert!(b.0 > a.0, "{dir:?}: later tab on a later row {a:?} {b:?}");
            }
        }
    }
}

/// **The gaps are the bar's gap, on a row and between rows** (RFC-158 R-2: the tab bar is built on the one wrapping row, `FlowRow`, and
/// keeps the pixels it had). Tabs follow each other one gap apart, in a row of a wrapped bar and in a bar that fits, and the next row
/// starts one gap below the one before: the design bar's gap is `Spacing::xs`, the unstyled bar's is 2 px.
#[test]
fn tabs_are_one_gap_apart_on_a_row_and_rows_are_one_gap_apart() {
    let tokens = Tokens::light().with_text_scale(TextScale::Percent200);
    let wrapped = tokens.spacing.xs;
    for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        for (label, el, gap) in [
            ("design", designed(&tokens, 8, 0, dir), wrapped),
            (
                "design, fits",
                designed(&Tokens::light(), 4, 0, dir),
                Tokens::light().spacing.xs,
            ),
            ("unstyled", plain(4, 0, dir), 2.0),
        ] {
            let mut rig = Rig::sized(el, WINDOW);
            let tabs = focus_order(&mut rig);
            let mut seen_next_row = false;
            let mut seen_same_row = false;
            for pair in tabs.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if (a.y - b.y).abs() < 1.0 {
                    let between = match dir {
                        LayoutDirection::Ltr => b.x - (a.x + a.width),
                        LayoutDirection::Rtl => a.x - (b.x + b.width),
                    };
                    assert!(
                        (between - gap).abs() < 0.5,
                        "{label} {dir:?}: tabs {a:?} {b:?} are {between} apart, not {gap}"
                    );
                    seen_same_row = true;
                } else {
                    let below = b.y - (a.y + a.height);
                    assert!(
                        (below - gap).abs() < 0.5,
                        "{label} {dir:?}: the next row is {below} below, not {gap}"
                    );
                    seen_next_row = true;
                }
            }
            // The wrapped bar must show both gaps, or the test read nothing about the second.
            assert!(
                seen_same_row && (seen_next_row == (label == "design")),
                "{label} {dir:?}: expected {} (rows {:?})",
                if label == "design" {
                    "a wrapped bar"
                } else {
                    "one row"
                },
                rows(&tabs)
            );
        }
    }
}

/// A bar that fits is one row, tabs in order from the start edge.
#[test]
fn a_bar_that_fits_is_one_row() {
    let tokens = Tokens::light();
    for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let mut rig = Rig::sized(designed(&tokens, 4, 0, dir), WINDOW);
        let tabs = focus_order(&mut rig);
        assert_eq!(
            rows(&tabs).len(),
            1,
            "{dir:?}: four tabs at 100 % fit on one row"
        );
        check_wrapped("fits", &tabs, 4, dir, tokens.spacing.md);
    }
}

fn write_png(path: &std::path::Path, rgba: &[u8], w: u32, h: u32) {
    let file = std::fs::File::create(path).expect("the frame file is created");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}

/// The README's frames: `SNORA_FRAMES_DIR=<dir> cargo test ... -- --ignored dump_tab_frames`.
#[test]
#[ignore = "writes the README's frames"]
fn dump_tab_frames() {
    let dir =
        std::path::PathBuf::from(std::env::var("SNORA_FRAMES_DIR").expect("SNORA_FRAMES_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let tokens = Tokens::light().with_text_scale(TextScale::Percent200);
    let theme = common::sweep::design_theme(Box::leak(Box::new(tokens.clone())));
    for n in [4usize, 8] {
        for (d, dir_name) in [(LayoutDirection::Ltr, "ltr"), (LayoutDirection::Rtl, "rtl")] {
            for (k, which) in [(0u8, "first"), ((n - 1) as u8, "last")] {
                let mut rig = Rig::sized(designed(&tokens, n, k, d), WINDOW);
                let frame = rig.frame_scaled(&theme, 1.0);
                // Crop to the bar: the top 200 px, to keep the files small.
                let (w, h) = (WINDOW.width as u32, 200u32);
                write_png(
                    &dir.join(format!("tabs{n}-{dir_name}-active-{which}.png")),
                    &frame[..(w * h * 4) as usize],
                    w,
                    h,
                );
            }
        }
    }
}
