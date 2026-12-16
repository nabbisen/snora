//! **A stated limit, pinned** (`keyboard.md`, "Where focus goes"): rows that arrive above the focused control without a
//! press can leave focus on another row, because iced keeps widget state by position. This is not a guard of anything
//! snora does well. It holds the book's list of where focus stays and where it moves, so that a change in either (in
//! iced, or the fix) fails here and the sentence is rewritten with it.
//!
//! Twenty rows arrive above "item 6", which has focus, in six layouts.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::Element;
use iced::widget::{Column, column, keyed_column, scrollable, text};
use snora::AppLayout;

#[derive(Debug, Clone, PartialEq)]
struct Press;

#[derive(Debug, Clone, Copy)]
enum Layout {
    /// One column, the rows inserted at its start.
    Column,
    /// One column, inserted after its first row.
    ColumnMiddle,
    /// A `keyed_column`, inserted at its start.
    Keyed,
    /// A `keyed_column`, inserted after its first row.
    KeyedMiddle,
    /// A column of their own, there (empty) before they arrive.
    OwnColumn,
    /// A column of their own that appears with them.
    NewColumn,
}

fn row(n: u32) -> Element<'static, Press> {
    snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
        .on_press(Press)
        .into()
}

fn page(layout: Layout, arrived: u32) -> Element<'static, Press> {
    let base: Vec<u32> = (0..10).collect();
    let new: Vec<u32> = (100..100 + arrived).collect();
    let spliced = |at: usize| {
        let mut all = base.clone();
        all.splice(at..at, new.iter().copied());
        all
    };
    let plain = |ids: Vec<u32>| -> Column<'static, Press> { column(ids.into_iter().map(row)) };
    let keyed = |ids: Vec<u32>| -> Element<'static, Press> {
        keyed_column(ids.into_iter().map(|n| (n, row(n)))).into()
    };
    let body: Element<'static, Press> = match layout {
        Layout::Column => plain(spliced(0)).into(),
        Layout::ColumnMiddle => plain(spliced(1)).into(),
        Layout::Keyed => keyed(spliced(0)),
        Layout::KeyedMiddle => keyed(spliced(1)),
        Layout::OwnColumn => column![plain(new.clone()), plain(base.clone())].into(),
        Layout::NewColumn => {
            let mut all = Column::new();
            if arrived > 0 {
                all = all.push(plain(new.clone()));
            }
            all.push(plain(base.clone())).into()
        }
    };
    snora::render(AppLayout::new(scrollable(body).into()))
}

fn focused(rig: &mut Rig<Press>) -> String {
    let targets = rig.targets();
    let runs = rig.text_runs();
    targets
        .iter()
        .filter(|t| t.focused)
        .flat_map(|t| {
            runs.iter()
                .filter(|(_, b)| t.bounds.contains(b.center()))
                .map(|(s, _)| s.clone())
        })
        .collect()
}

#[test]
fn focus_stays_on_its_row_only_in_the_layouts_the_book_names() {
    use Layout::*;
    let mut off = Vec::new();
    for (layout, stays) in [
        (Column, false),
        (ColumnMiddle, false),
        (Keyed, true),
        (KeyedMiddle, false),
        (OwnColumn, true),
        (NewColumn, false),
    ] {
        let mut rig = Rig::new(page(layout, 0));
        for _ in 0..7 {
            rig.tab(false);
            rig.redraw();
        }
        assert_eq!(focused(&mut rig), "item 6", "{layout:?}: premise");
        let mut rig = rig.rebuilt(page(layout, 20));
        let now = focused(&mut rig);
        assert!(!now.is_empty(), "{layout:?}: nothing is focused");
        if (now == "item 6") != stays {
            off.push(format!("{layout:?}: focus is on {now}"));
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}
