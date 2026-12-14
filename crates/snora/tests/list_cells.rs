//! **Rows of a `snora::list` keep their own state at every change** (RFC-149 part 2).
//!
//! > Each row keeps its own state (focus, caret, scroll, open or shut) at every change. `keyed_column` keeps it only when rows are put in at the start or taken out.
//!
//! This is the unit's inventory (Unit 0 and 0b of `.git-exclude/review-request/rfc149-*`), with the list as the layout: **324
//! cells**, nine kinds of control in three list layouts (a list, a list with every row in a container, two lists in a column)
//! under twelve changes, each read by what Enter publishes; and the chat's **84**, a message arriving with every key. Nothing is
//! counted: every cell that is not right is written out below, with the cause, and a cell that changes either way fails here.
//!
//! * `the_list_is_right_in_every_cell_but_the_written_out_few` is the guard of the sentence above.
//! * The three causes of a cell that is not right are tests of their own, so that each is held by one claim.
//!
//! # What it would not catch
//!
//! That a real window draws it (the same tests run on wgpu in CI: `ICED_TEST_BACKEND=wgpu`). A layout the inventory does not
//! have (a list in a `responsive`, in a `tooltip`). A key type other than `u32`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::rows_arrive::{
    CHANGES, CHOSEN, Change, Feed, Field, KINDS, Kind, LIST_LAYOUTS, Layout, Rows, cell, has_id,
    typing,
};

/// What it is called when a cell was not right.
fn name(at: Option<u32>) -> String {
    at.map_or_else(|| "nothing".to_owned(), |n| format!("item {n}"))
}

/// **The cause of every cell that is not right, written out** (cause 2 of the three: a row that moves between two lists). A key
/// belongs to one list; in the other it is new. `Resort` and `Swap` take the chosen row from the second of `ListNested`'s two lists
/// into the first, and `CoveredSwap` is the same with a dialog open over the page while it happens. **Nothing is focused, never
/// another row.** A control with an id follows it (part 1): these five kinds have none.
fn is_lost(kind: Kind, layout: Layout, change: Change) -> bool {
    layout == Layout::ListNested
        && matches!(change, Change::Resort | Change::Swap | Change::CoveredSwap)
        && !has_id(kind)
}

/// What Enter should press in a cell: `None` where the chosen row is gone (`Replaced`, `Gone`) or has left its list.
fn expected(kind: Kind, layout: Layout, change: Change) -> Option<u32> {
    if matches!(change, Change::Replaced | Change::Gone) || is_lost(kind, layout, change) {
        None
    } else {
        Some(CHOSEN)
    }
}

#[test]
fn the_list_is_right_in_every_cell_but_the_written_out_few() {
    let (mut cells, mut lost) = (0, 0);
    let mut wrong = Vec::new();
    for kind in KINDS {
        for layout in LIST_LAYOUTS {
            for change in CHANGES {
                let Some(got) = cell(kind, layout, change) else {
                    continue;
                };
                cells += 1;
                lost += usize::from(is_lost(kind, layout, change));
                if got != expected(kind, layout, change) {
                    wrong.push(format!(
                        "{kind:?} {layout:?} {change:?}: Enter presses {}, expected {}",
                        name(got),
                        name(expected(kind, layout, change))
                    ));
                }
            }
        }
    }
    assert_eq!(
        (cells, lost),
        (324, 15),
        "premise: the inventory ran in full, and its written-out few are the five kinds with no id \
         × three changes in `ListNested`"
    );
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **The cover** (cause 1, the one the list needed `Inert` for). A dialog that closes over the page gives focus back to the row that
/// held it, by its key, wherever the row went: in today's plain column the same cells give item 2 (`CoveredSwap`) and nothing
/// (`CoveredInAbove`), because `Inert` puts focus back by position.
#[test]
fn a_dialog_that_closes_gives_focus_back_to_the_row_by_its_key() {
    let mut wrong = Vec::new();
    for kind in KINDS.into_iter().filter(|kind| *kind != Kind::Chrome) {
        for layout in [Layout::List, Layout::ListWrapped] {
            for change in [Change::CoveredInAbove, Change::CoveredSwap] {
                let Some(got) = cell(kind, layout, change) else {
                    continue;
                };
                if got != Some(CHOSEN) {
                    wrong.push(format!(
                        "{kind:?} {layout:?} {change:?}: Enter presses {}",
                        name(got)
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} cells:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A row that moves between two lists starts afresh, and an id follows it** (cause 2), in the two lists of `ListNested`.
#[test]
fn a_row_that_moves_between_two_lists_loses_focus_and_an_id_follows_it() {
    for change in [Change::Resort, Change::Swap, Change::CoveredSwap] {
        for kind in KINDS.into_iter().filter(|kind| *kind != Kind::Chrome) {
            let got = cell(kind, Layout::ListNested, change).expect("the cell applies");
            if has_id(kind) {
                assert_eq!(
                    got,
                    Some(CHOSEN),
                    "{kind:?} {change:?}: an id follows the row between lists"
                );
            } else {
                assert_eq!(
                    got, None,
                    "{kind:?} {change:?}: a key belongs to one list: nothing is focused, never another row"
                );
            }
        }
    }
}

/// How many of five keys arrive in a chat where a message arrives with each key, for the whole table: the list is **always built**
/// (`ListThere`), or holds the input as a row of its own (`ListFlat`, `ListInputFirst`), or sits in a scrollable, a container
/// or a column, and every key arrives: `5`. **The one written-out exception (cause 3):** a list that appears with its first row
/// (`ListNew`, starting from no message) cannot keep that row's state, so an input without an id loses the first key. Written out,
/// not counted.
fn expected_keys(feed: Feed, field: Field, start: u32) -> u32 {
    if matches!(feed, Feed::ListNew) && start == 0 && matches!(field, Field::Input | Field::Editor)
    {
        1
    } else {
        5
    }
}

#[test]
fn every_key_of_a_chat_arrives_wherever_the_list_is_built() {
    let feeds = [
        Feed::ListThere,
        Feed::ListNew,
        Feed::ListFlat,
        Feed::ListScrolled,
        Feed::ListInputFirst,
        Feed::ListWrapped,
        Feed::ListNested,
    ];
    let (mut cells, mut short) = (0, 0);
    let mut wrong = Vec::new();
    for feed in feeds {
        for rows in [Rows::Text, Rows::Controls] {
            for field in [Field::InputId, Field::Input, Field::Editor] {
                for start in [0, 2] {
                    let got = typing(feed, rows, field, start);
                    cells += 1;
                    short += usize::from(expected_keys(feed, field, start) != 5);
                    if got != expected_keys(feed, field, start) {
                        wrong.push(format!(
                            "{feed:?} {rows:?} {field:?} from {start}: {got} of 5 keys, expected {}",
                            expected_keys(feed, field, start)
                        ));
                    }
                }
            }
        }
    }
    assert_eq!((cells, short), (84, 4), "premise: the chat ran in full");
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
