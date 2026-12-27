//! The rule a pressed bar item or menu title is found again by (`ItemPlace::keep`).

use crate::Places;

/// The item that was `index` of `was`, and the one that is now `at` of `now`.
fn is_still(was: &[&str], index: usize, now: &[&str], at: usize) -> bool {
    let place = |bar: &[&str], at: usize| Places::new(bar).nth(at).expect("the item is in its bar");
    place(was, index).is_still(place(now, at))
}

#[test]
fn an_item_is_still_itself_by_its_name_or_when_it_alone_was_renamed() {
    // The same name, whatever happened around it.
    assert!(is_still(&["a", "b"], 1, &["x", "b", "y"], 1));
    // Renamed alone.
    assert!(is_still(&["a", "b", "c"], 1, &["a", "b (1)", "c"], 1));
    assert!(is_still(&["a"], 0, &["z"], 0));
}

#[test]
fn a_renamed_item_is_not_itself_when_anything_else_differs() {
    // Another item renamed, the others reordered, one more, one fewer.
    assert!(!is_still(&["a", "b", "c"], 1, &["a", "z", "d"], 1));
    assert!(!is_still(&["a", "b", "c"], 1, &["c", "z", "a"], 1));
    assert!(!is_still(&["a", "b"], 1, &["a", "z", "c"], 1));
    assert!(!is_still(&["a", "b", "c"], 1, &["a", "z"], 1));
    // Another place, though the others read the same.
    assert!(!is_still(&["a", "b"], 0, &["b", "z"], 1));
}
