//! Laying out toasts stays roughly linear in their number (RFC-105 R-4), and so does a `snora::list`'s diff in its rows
//! (RFC-149 part 2).
//!
//! # Why this test is `#[ignore]`d and run in release
//!
//! It is a timing ratio, and a timing ratio in a debug build under a
//! parallel test runner measures the machine more than the code. One CI
//! step runs it on its own, in release:
//!
//! ```text
//! cargo test --release -p snora --test bounded_work -- --ignored
//! ```
//!
//! # What it asserts, and what it deliberately does not
//!
//! It asserts a **bound**, not a number: laying out ten times as many
//! toasts must take less than twenty times as long. Linear work lands
//! near ten. The bound has that much room because the quantity being
//! measured is noisy by nature, and the failure it exists to catch is a
//! change in *complexity* — an accidental quadratic — which overshoots
//! by orders of magnitude rather than by a factor of two. Measured with
//! a deliberate quadratic in place, the ratio was far outside it (see
//! the RFC-105 review package).
//!
//! It is not a performance budget: it says nothing about whether the
//! absolute time is acceptable. The absolute numbers, and the machine
//! they came from, are reported in the RFC's review package for the
//! performance-envelope document.
//!
//! Each size is measured as the **minimum of several runs**, because the
//! minimum is the run least disturbed by whatever else the machine was
//! doing; an average would fold that noise in.
//!
//! # RFC-155 batch B1: what else is held here, and what is not
//!
//! **One bound for the whole file: 20** (`MAX_RATIO`; it was 30 for the first two tests until RFC-155 B1). Linear is about 10, `n^1.3`
//! is 20, a quadratic about 100, an `n^1.5` 32; an `n log n` (about 13 at these sizes) passes. 30 let an `n^1.4` pass against a page
//! that says "linear". The tests here that time: the toast layout (1,000 to 10,000 items, and over two decades), a list's diff, a
//! `LogicalRow` of N children, a layout with every surface populated plus N toasts, and an open menu of N items (the last four measured
//! 11 to 12x in RFC-155 Unit 0, request C). **The tests take turns** (`alone`): run on every core at once, the 1,000-toast time of a
//! case read 9.6 to 62 ms against 7 ms alone, and the menu's ratio went from 10 to 24 and back, with no change in the code; taking
//! turns, thirty ratios in six runs were 9.4 to 13.2. **The side bar, the tab bar and the header's
//! menu titles are here too** (RFC-157 Unit 2, R-4): they were not, because 10x their items took 68x, 76x and 75x the time (each item
//! named every other item of its bar, 0.69 to 0.74; RFC-155 request C, D-5; RFC-157 F-2); a bar now names its items once, and 10x the
//! items takes about 11x. Each is timed at 1,000 and 10,000 items, building and laying out the bar.
//!
//! **One test here is not a timing**: `prefabs_draw_every_item_they_are_given` counts what is drawn (the performance page's "prefabs
//! render every item"), and runs in every build; the others are `#[ignore]`d timings and run in release.
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed
#![cfg(feature = "widgets")]

mod common;

use std::time::{Duration, Instant};

use iced::{Element, Size};
use iced_test::Simulator;

use snora::{AppLayout, Toast, ToastIntent, render};

/// The smaller size. Large enough that one run is stable — at a hundred
/// the whole measurement is a few hundred microseconds and dominated by
/// setup — and small enough that ten times it stays quick.
const N: usize = 1_000;

/// The one bound of the file: linear is about 10, `n^1.3` is 20, a quadratic about 100. See the module doc for what it is for and
/// why it is no tighter and no looser.
const MAX_RATIO: f64 = 20.0;

/// Runs per size; the minimum of these is taken.
const RUNS: usize = 5;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Dismiss(u64),
    Go,
}

/// Build and lay out `count` toasts, and return how long that took.
///
/// The timed region is the part that scales: composing the layer stack
/// and laying it out. Building the toast vector is done first, outside
/// the clock.
fn layout_time(count: usize) -> Duration {
    let toasts: Vec<Toast<Msg>> = (0..count)
        .map(|i| {
            Toast::new(
                i as u64,
                ToastIntent::Info,
                "Saved",
                "All good.",
                Msg::Dismiss(i as u64),
            )
        })
        .collect();
    let body: Element<'_, Msg> = iced::widget::text("body").into();
    let layout = AppLayout::new(body).toasts(toasts);

    let start = Instant::now();
    let element = render(layout);
    let ui = Simulator::with_size(iced::Settings::default(), Size::new(1024.0, 768.0), element);
    let elapsed = start.elapsed();
    drop(ui);
    elapsed
}

fn best_of(count: usize) -> Duration {
    (0..RUNS)
        .map(|_| layout_time(count))
        .min()
        .expect("RUNS is non-zero")
}

#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn laying_out_toasts_is_not_quadratic() {
    let _alone = alone();
    // One untimed pass, so neither size pays for first-touch costs the
    // other does not.
    let _ = layout_time(N);

    let small = best_of(N);
    let large = best_of(N * 10);
    let ratio = large.as_secs_f64() / small.as_secs_f64();

    println!(
        "bounded_work: {N} toasts {:.1}ms, {} toasts {:.1}ms, ratio {ratio:.2} (linear is ~10)",
        small.as_secs_f64() * 1e3,
        N * 10,
        large.as_secs_f64() * 1e3,
    );

    assert!(
        ratio < MAX_RATIO,
        "laying out {} toasts took {ratio:.2}x as long as {N} ({:.1}ms against {:.1}ms). Linear \
         is about 10 and the bound is {MAX_RATIO}; a ratio past it means the work per toast grows \
         with the number of toasts",
        N * 10,
        large.as_secs_f64() * 1e3,
        small.as_secs_f64() * 1e3,
    );
}

/// How long the diff of a `snora::list` of `count` rows takes when the rows are re-sorted (the worst change: every key moves), the
/// new page against the old one's tree. Building the elements and the first tree are outside the clock.
fn list_diff_time(count: usize) -> Duration {
    use iced_runtime::core::widget::Tree;
    let page = |keys: &[u64]| -> Element<'static, Msg> {
        snora::list(
            keys.to_vec(),
            |&k| k,
            |k| iced::widget::text(k.to_string()).into(),
        )
        .into()
    };
    let before: Vec<u64> = (0..count as u64).collect();
    let after: Vec<u64> = before.iter().rev().copied().collect();
    let old = page(&before);
    let mut tree = Tree::new(old.as_widget());
    let new = page(&after);
    let start = Instant::now();
    new.as_widget().diff(&mut tree);
    let elapsed = start.elapsed();
    std::hint::black_box(&tree);
    elapsed
}

#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn diffing_a_list_is_not_quadratic() {
    let _alone = alone();
    // The two sizes alternate, `DECADE_RUNS` times each, and the minimum of each is taken: a diff of 1,000 rows is about 0.06 ms, so
    // five runs one after the other fit inside one burst of noise and the minimum of all five is the burst (measured: 0.11 ms against
    // 3.06 ms, a ratio of 27 with no change in the code). Alternating puts a burst on both sizes.
    let _ = list_diff_time(N);
    let (mut small, mut large) = (Duration::MAX, Duration::MAX);
    for _ in 0..DECADE_RUNS {
        small = small.min(list_diff_time(N));
        large = large.min(list_diff_time(N * 10));
    }
    let ratio = large.as_secs_f64() / small.as_secs_f64();

    println!(
        "bounded_work: a re-sorted list of {N} rows diffs in {:.2}ms, {} rows in {:.2}ms, ratio {ratio:.2} (linear is ~10)",
        small.as_secs_f64() * 1e3,
        N * 10,
        large.as_secs_f64() * 1e3,
    );

    assert!(
        ratio < MAX_RATIO,
        "diffing a re-sorted list of {} rows took {ratio:.2}x as long as {N} ({:.2}ms against {:.2}ms). Linear is about 10 and \
         the bound is {MAX_RATIO}; a ratio past it means the work per row grows with the number of rows",
        N * 10,
        large.as_secs_f64() * 1e3,
        small.as_secs_f64() * 1e3,
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// RFC-155 batch B1: more cases under the same bound, for what is linear today
// ---------------------------------------------------------------------------------------------------------------------------

/// One timing test at a time. The default test harness runs the tests of a binary on every core, and a ratio of two small timings
/// is not meaningful while another test is building ten thousand items beside it: measured in release, the 1,000-toast time of a
/// two-decade case read 26 to 62 ms against 7 ms when it ran alone (RFC-155 batch B1).
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Runs per size for the two-size ratios below (the minimum is taken): more than `RUNS`, because one noisy burst on a shared runner is enough to lift a minimum of five.
const DECADE_RUNS: usize = 15;

/// What a case times: given the size, the data is made **outside** the clock (the returned closure is what is timed: the element
/// built from it, and its layout in the simulator).
type Prep = dyn Fn(usize) -> Box<dyn FnOnce() -> Element<'static, Msg>>;

fn time_of(prep: &Prep, count: usize) -> Duration {
    (0..DECADE_RUNS)
        .map(|_| {
            let build = prep(count);
            let start = Instant::now();
            let element = build();
            let ui =
                Simulator::with_size(iced::Settings::default(), Size::new(1024.0, 768.0), element);
            let elapsed = start.elapsed();
            drop(ui);
            elapsed
        })
        .min()
        .expect("RUNS is non-zero")
}

/// The time at `small` items, at ten times as many, and their ratio (after one untimed pass).
fn decade(what: &str, prep: &Prep, small: usize) -> f64 {
    let _ = time_of(prep, small);
    let (a, b) = (time_of(prep, small), time_of(prep, small * 10));
    let ratio = b.as_secs_f64() / a.as_secs_f64();
    println!(
        "bounded_work: {what}: {small} in {:.2}ms, {} in {:.2}ms, ratio {ratio:.2} (linear is ~10, the bound is {MAX_RATIO})",
        a.as_secs_f64() * 1e3,
        small * 10,
        b.as_secs_f64() * 1e3,
    );
    ratio
}

fn assert_near_linear(what: &str, growth: f64, small: usize) {
    assert!(
        growth < MAX_RATIO,
        "{what}: {} items took {growth:.2}x as long as {small}. Linear is about 10 and the bound is {MAX_RATIO}; a growth \
         past it means the work per item grows with the number of items",
        small * 10,
    );
}

static ON_MENU: fn(snora::MenuAction<u8, u32>) -> Msg = |_| Msg::Go;
static ON_MENU_8: fn(snora::MenuAction<u8, u8>) -> Msg = |_| Msg::Go;

fn menu_of(count: usize) -> snora::Menu<u8, u32> {
    snora::Menu {
        id: 0u8,
        label: "File".into(),
        icon: None,
        items: (0..count)
            .map(|i| snora::MenuItem {
                menu_id: 0u8,
                id: i as u32,
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    }
}

/// **C3-P-04, "Toast rendering: linear in toast count"** (`performance-envelope.md`), at two decades: 100
/// to 1,000 and 1,000 to 10,000 toasts each take less than 20x as long. The test above holds one decade, 1,000 to 10,000;
/// this adds the 100 to 1,000 decade. **Would not catch** an `n log n`, or a cost that only grows past 10,000 toasts.
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn laying_out_toasts_is_near_linear_over_two_decades() {
    let _alone = alone();
    let prep: &Prep = &|count| {
        let toasts: Vec<Toast<Msg>> = (0..count)
            .map(|i| {
                Toast::new(
                    i as u64,
                    ToastIntent::Info,
                    "Saved",
                    "All good.",
                    Msg::Dismiss(i as u64),
                )
            })
            .collect();
        Box::new(move || {
            let body: Element<'static, Msg> = iced::widget::text("body").into();
            render(AppLayout::new(body).toasts(toasts))
        })
    };
    assert_near_linear("toasts, 100 to 1,000", decade("toasts", prep, 100), 100);
    assert_near_linear("toasts, 1,000 to 10,000", decade("toasts", prep, N), N);
}

/// **C3-P-05, "the direction helpers (`row_dir`) are constant or linear in the child count"**: a `LogicalRow` of N pushed children
/// takes under 20x as long at 10x the children. `horizontal_align` is a constant `match` and is not timed.
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn a_logical_row_is_linear_in_its_children() {
    let _alone = alone();
    let prep: &Prep = &|count| {
        let labels: Vec<String> = (0..count).map(|i| format!("c{i}")).collect();
        Box::new(move || {
            let mut row = snora::direction::LogicalRow::new(snora::LayoutDirection::Ltr);
            for label in labels {
                row = row.push(iced::widget::text(label));
            }
            iced::widget::container(row).into()
        })
    };
    assert_near_linear("a LogicalRow", decade("a LogicalRow", prep, N), N);
}

/// **C3-P-03, "`render(AppLayout)` is linear in the populated surfaces and toasts"**: a layout with a header, a side bar, a footer,
/// a dialog and a sheet, plus N toasts, takes under 20x as long at 10x the toasts. **Would not catch** a surface whose cost grows
/// with something this layout does not vary (it has five side bar items and no menu items: the menu has its own test).
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn laying_out_every_surface_plus_toasts_is_linear_in_the_toasts() {
    let _alone = alone();
    let prep: &Prep = &|count| {
        let toasts: Vec<Toast<Msg>> = (0..count)
            .map(|i| {
                Toast::new(
                    i as u64,
                    ToastIntent::Info,
                    "Saved",
                    "All good.",
                    Msg::Dismiss(i as u64),
                )
            })
            .collect();
        Box::new(move || {
            let menus = vec![snora::Menu {
                id: 0u8,
                label: "File".into(),
                icon: None,
                items: vec![snora::MenuItem {
                    menu_id: 0u8,
                    id: 0u8,
                    label: "Open".into(),
                    icon: None,
                }],
            }];
            let header = snora::widget::app_header(
                "App",
                menus,
                &ON_MENU_8,
                Some(&0u8),
                None,
                snora::LayoutDirection::Ltr,
            );
            let bar = snora::SideBar {
                items: (0..5u8)
                    .map(|i| snora::SideBarItem {
                        view_id: i,
                        icon: snora::Icon::Text("S".into()),
                        tooltip: format!("Item {i}"),
                        on_press: Msg::Go,
                    })
                    .collect(),
                active: 0u8,
            };
            let body: Element<'static, Msg> = iced::widget::text("body").into();
            render(
                AppLayout::new(body)
                    .header(header)
                    .side_bar(snora::widget::app_side_bar(
                        bar,
                        snora::LayoutDirection::Ltr,
                    ))
                    .footer(iced::widget::text("footer").into())
                    .dialog(
                        snora::Dialog::new(iced::widget::text("dialog").into()),
                        snora::Closes::OutsideOrEscape(Msg::Go),
                    )
                    .sheet(
                        snora::Sheet::new(iced::widget::text("sheet").into()),
                        snora::Closes::OutsideOrEscape(Msg::Go),
                    )
                    .toasts(toasts)
                    .on_close_menus(Msg::Go),
            )
        })
    };
    assert_near_linear(
        "every surface populated plus toasts",
        decade("every surface plus toasts", prep, N),
        N,
    );
}

/// **C3-P-08 and D3-58 (the menu half): an open menu of N items is linear in N** (10x the items under 20x the time). The side bar and
/// the tab bar are **not** held here: they are superlinear today (the module documentation).
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn an_open_menu_is_linear_in_its_items() {
    let _alone = alone();
    let prep: &Prep = &|count| {
        let menu = menu_of(count);
        Box::new(move || {
            snora::widget::render_menu(menu, &ON_MENU, true, snora::LayoutDirection::Ltr)
        })
    };
    assert_near_linear("an open menu", decade("an open menu", prep, N), N);
}

// ---------------------------------------------------------------------------------------------------------------------------
// RFC-157 Unit 2 (F-2, R-3, R-4): the three bars name their items once
// ---------------------------------------------------------------------------------------------------------------------------

static ON_TAB_32: fn(snora::TabAction<u32>) -> Msg = |_| Msg::Go;
static ON_MENU_32: fn(snora::MenuAction<u32, u8>) -> Msg = |_| Msg::Go;

/// The side bar of `count` items, built for the clock (the bar's own build and layout are what is timed).
fn side_bar_prep() -> Box<Prep> {
    Box::new(|count| {
        let bar = snora::SideBar {
            items: (0..count)
                .map(|i| snora::SideBarItem {
                    view_id: i as u32,
                    icon: snora::Icon::Text("S".into()),
                    tooltip: format!("Item {i}"),
                    on_press: Msg::Go,
                })
                .collect(),
            active: 0u32,
        };
        Box::new(move || snora::widget::app_side_bar(bar, snora::LayoutDirection::Ltr))
    })
}

/// The tab bar of `count` tabs.
fn tab_bar_prep() -> Box<Prep> {
    Box::new(|count| {
        let bar = snora::TabBar {
            tabs: (0..count)
                .map(|i| snora::Tab {
                    id: i as u32,
                    label: format!("Tab {i}"),
                    icon: None,
                })
                .collect(),
            active: 0u32,
        };
        Box::new(move || snora::widget::app_tab_bar(bar, &ON_TAB_32, snora::LayoutDirection::Ltr))
    })
}

/// The header with `count` menus (no items in them: it is the titles that are timed).
fn header_prep() -> Box<Prep> {
    Box::new(|count| {
        let menus: Vec<snora::Menu<u32, u8>> = (0..count)
            .map(|i| snora::Menu {
                id: i as u32,
                label: format!("Menu {i}"),
                icon: None,
                items: vec![],
            })
            .collect();
        Box::new(move || {
            snora::widget::app_header(
                "App",
                menus,
                &ON_MENU_32,
                None,
                None,
                snora::LayoutDirection::Ltr,
            )
        })
    })
}

/// **RFC-157 R-4, "a bar names its items once": the side bar is linear in its items.** 1,000 to 10,000 items take under 20x as long.
/// Before RFC-157 each item named every other item of its bar (0.69), so n items said n names, n times: 68x (F-2; 0.041 ms
/// at 10 items, 11 ms at 1,000, 755 ms at 10,000). **Would not catch** an `n log n`, a cost that only grows past 10,000 items, or a
/// cost in the first press after the build (the build and the layout are timed, not an event). The tab bar and the header's titles
/// are the next two tests, each its own so that a failure says which bar.
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn a_side_bar_is_linear_in_its_items() {
    let _alone = alone();
    let prep = side_bar_prep();
    assert_near_linear("a side bar", decade("a side bar", &*prep, N), N);
}

/// **RFC-157 R-4, the tab bar** (76x before RFC-157): as the side bar's test above, with 1,000 to 10,000 tabs.
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn a_tab_bar_is_linear_in_its_tabs() {
    let _alone = alone();
    let prep = tab_bar_prep();
    assert_near_linear("a tab bar", decade("a tab bar", &*prep, N), N);
}

/// **RFC-157 R-4, the header's menu titles** (75x before RFC-157; the book named two bars and the header was not timed until RFC-157):
/// as the side bar's test above, with 1,000 to 10,000 menus.
#[test]
#[ignore = "timing ratio: run in release, on its own — see the module documentation"]
fn the_headers_menu_titles_are_linear_in_their_number() {
    let _alone = alone();
    let prep = header_prep();
    assert_near_linear(
        "a header's menu titles",
        decade("a header's menu titles", &*prep, N),
        N,
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// D3-58: a prefab draws every item the caller passes
// ---------------------------------------------------------------------------------------------------------------------------

/// **D3-58, "prefabs render every item the caller passes; capping is the caller's job"**: a side bar, a tab bar and an open menu
/// given 10, 100 and 1,000 items each lay out **every one** of them (the side bar's focus targets, the tab bar's and the menu's text
/// runs are counted, and the last item is found by its label). **Would not catch** an item that is laid out but drawn empty, or a
/// cap above 1,000; and it counts the unstyled path (the design path builds the same lists, `design_chrome_drawn.rs` reads its
/// padding).
///
/// The control inside it: a run whose label does not start with the prefix is not counted, so the count would not equal the
/// number of runs by accident.
#[test]
fn prefabs_draw_every_item_they_are_given() {
    use common::removal::Rig;
    static ON_TAB: fn(snora::TabAction<u32>) -> Msg = |_| Msg::Go;

    for count in [10usize, 100, 1_000] {
        let bar = snora::SideBar {
            items: (0..count)
                .map(|i| snora::SideBarItem {
                    view_id: i as u32,
                    icon: snora::Icon::Text("S".into()),
                    tooltip: format!("Item {i}"),
                    on_press: Msg::Go,
                })
                .collect(),
            active: 0u32,
        };
        let mut rig = Rig::sized(
            snora::widget::app_side_bar(bar, snora::LayoutDirection::Ltr),
            Size::new(800.0, 600.0),
        );
        assert_eq!(
            rig.targets().len(),
            count,
            "a side bar given {count} items has a focus target for each"
        );

        let tabs = snora::TabBar {
            tabs: (0..count)
                .map(|i| snora::Tab {
                    id: i as u32,
                    label: format!("Tab {i}"),
                    icon: None,
                })
                .collect(),
            active: 0u32,
        };
        let mut rig = Rig::sized(
            snora::widget::app_tab_bar(tabs, &ON_TAB, snora::LayoutDirection::Ltr),
            Size::new(800.0, 600.0),
        );
        let runs: Vec<String> = rig.text_runs().into_iter().map(|(t, _)| t).collect();
        assert_eq!(
            runs.iter().filter(|t| t.starts_with("Tab ")).count(),
            count,
            "a tab bar given {count} tabs draws a label for each"
        );
        assert!(
            runs.contains(&format!("Tab {}", count - 1)),
            "the last of {count} tabs is found by its label"
        );

        let mut rig = Rig::sized(
            snora::widget::render_menu(menu_of(count), &ON_MENU, true, snora::LayoutDirection::Ltr),
            Size::new(800.0, 600.0),
        );
        let runs: Vec<String> = rig.text_runs().into_iter().map(|(t, _)| t).collect();
        assert_eq!(
            runs.iter().filter(|t| t.starts_with("Item ")).count(),
            count,
            "an open menu given {count} items draws a label for each"
        );
        assert!(
            runs.contains(&format!("Item {}", count - 1)),
            "the last of {count} menu items is found by its label"
        );
        // The control: the menu's own title is a run that is not an item.
        assert!(
            runs.iter().any(|t| !t.starts_with("Item ")),
            "the count has something to tell apart from (the menu's own label)"
        );
    }
}
