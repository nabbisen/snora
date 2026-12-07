//! **Focus stays on a control with the same id, wherever it moved** (RFC-149, part 1).
//!
//! > Give a control an id that stays the same, and focus stays on it when rows arrive.
//!
//! Every cell is read by what Enter publishes or by whether a key arrives. The inventory is Unit 0's
//! (390 cells, ten kinds of control, six layouts, twelve changes); the chat is Unit 0b's. Cells for a
//! control **without** an id are not asserted here: they are where iced leaves focus, and a stated
//! limit (`rows_arriving.rs` pins it, and the keyed list of RFC-149 part 2 is its answer).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::rows_arrive::{
    CHANGES, CHOSEN, Change, Feed, Field, KINDS, Kind, LAYOUTS, Rows, cell, has_id, typing,
};

/// What it is called when a cell was not right.
fn name(at: Option<u32>) -> String {
    at.map_or_else(|| "nothing".to_owned(), |n| format!("item {n}"))
}

/// An id that stays the same is followed in **every** cell the inventory has for it: a control, an
/// input, an editor, and a "Delete" that every row shares, in six layouts, under every change that
/// leaves the chosen control on the page, and with a modal open and closed around the change.
#[test]
fn an_id_that_stays_the_same_is_followed_in_every_cell() {
    let mut wrong = Vec::new();
    let mut cells = 0;
    for kind in KINDS.into_iter().filter(|kind| has_id(*kind)) {
        for layout in LAYOUTS {
            for change in CHANGES {
                // The chosen control is gone or replaced by another id: see the next two tests.
                if matches!(change, Change::Replaced | Change::Gone) {
                    continue;
                }
                let Some(got) = cell(kind, layout, change) else {
                    continue;
                };
                cells += 1;
                if got != Some(CHOSEN) {
                    wrong.push(format!(
                        "{kind:?} {layout:?} {change:?}: Enter presses {}",
                        name(got)
                    ));
                }
            }
        }
    }
    assert!(cells >= 150, "premise: the inventory ran ({cells} cells)");
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **An id that is gone counts as none** (RFC-149 R-2). The control was replaced by one with another
/// id, or taken out: focus is where iced leaves it, exactly as for a control that never had an id.
/// So a control made with an id and one made without it do the same.
#[test]
fn an_id_that_is_gone_counts_as_none() {
    let mut differ = Vec::new();
    let mut cells = 0;
    for (with, without) in [
        (Kind::ControlId, Kind::Control),
        (Kind::InputId, Kind::Input),
        (Kind::EditorId, Kind::Editor),
        (Kind::TwinId, Kind::Twin),
    ] {
        for layout in LAYOUTS {
            for change in [Change::Replaced, Change::Gone] {
                let (Some(a), Some(b)) =
                    (cell(with, layout, change), cell(without, layout, change))
                else {
                    continue;
                };
                cells += 1;
                if a != b {
                    differ.push(format!(
                        "{with:?} {layout:?} {change:?}: {} (with an id) against {} (without)",
                        name(a),
                        name(b)
                    ));
                }
            }
        }
    }
    assert_eq!(cells, 32, "premise: the inventory ran");
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

/// Unit 0b's ten typing cells for an input **with an id** that today stop at the first key: a message
/// arrives with each key, in a layout whose messages and input are siblings (or whose messages come
/// with a column of their own). Every key must arrive, in every layout, with plain messages and with
/// messages that are controls, starting from none and from two.
#[test]
fn every_key_arrives_while_rows_arrive_for_an_input_with_an_id() {
    let mut short = Vec::new();
    let mut cells = 0;
    for feed in [
        Feed::OwnThere,
        Feed::OwnNew,
        Feed::Flat,
        Feed::Keyed,
        Feed::Scrolled,
        Feed::InputFirstFlat,
        Feed::WrappedFlat,
    ] {
        for rows in [Rows::Text, Rows::Controls] {
            for start in [0, 2] {
                cells += 1;
                let got = typing(feed, rows, Field::InputId, start);
                if got != 5 {
                    short.push(format!(
                        "{feed:?} {rows:?} start {start}: {got} of 5 keys arrive"
                    ));
                }
            }
        }
    }
    assert_eq!(cells, 28, "premise: the cells ran");
    assert!(short.is_empty(), "{}", short.join("\n"));
}

/// The ten cells of those that fail today, by name: the ones where the input's own state is replaced
/// by a message's (a different widget at its place), so focus is dropped and the first key is the
/// last. A reading of the failing list above, kept so the failure names the layout.
#[test]
fn the_ten_typing_cells_unit_0b_found() {
    let cells = [
        (Feed::OwnNew, Rows::Text, 0),
        (Feed::OwnNew, Rows::Controls, 0),
        (Feed::Flat, Rows::Text, 0),
        (Feed::Flat, Rows::Text, 2),
        (Feed::Flat, Rows::Controls, 0),
        (Feed::Flat, Rows::Controls, 2),
        (Feed::WrappedFlat, Rows::Text, 0),
        (Feed::WrappedFlat, Rows::Text, 2),
        (Feed::WrappedFlat, Rows::Controls, 0),
        (Feed::WrappedFlat, Rows::Controls, 2),
    ];
    let mut short = Vec::new();
    for (feed, rows, start) in cells {
        let got = typing(feed, rows, Field::InputId, start);
        if got != 5 {
            short.push(format!("{feed:?} {rows:?} start {start}: {got} of 5"));
        }
    }
    assert!(short.is_empty(), "{}", short.join("\n"));
}
