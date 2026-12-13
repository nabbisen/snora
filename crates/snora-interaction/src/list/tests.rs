//! The list's own mechanics: how the rows' trees are paired by key, the fast path, the duplicate-key warning.
//!
//! **What this would not catch:** that focus, a caret or a cover's restore actually stay with a row on a real page: that is
//! `crates/snora/tests/list_cells.rs` (the 324 inventory cells, the chat's 84, the 14 state cells) and `inert/tests.rs`.

use super::*;
use iced::widget::text;
use iced_core::widget::tree::State as TreeState;

/// A tree that carries a label in its state, so a test can read which row's tree it is.
fn labelled(label: u32) -> Tree {
    let mut tree = Tree::empty();
    tree.state = TreeState::new(label);
    tree
}

fn label(tree: &Tree) -> Option<u32> {
    match &tree.state {
        TreeState::Some(_) => Some(*tree.state.downcast_ref::<u32>()),
        TreeState::None => None,
    }
}

/// The labels of `children`, `None` for a tree that is fresh.
fn labels(children: &[Tree]) -> Vec<Option<u32>> {
    children.iter().map(label).collect()
}

/// Pairs the trees of `old` (labelled by the key itself) for `new`, and reads what each new row got.
fn paired(old: &[u32], new: &[u32]) -> Vec<Option<u32>> {
    let mut children: Vec<Tree> = old.iter().map(|&k| labelled(k)).collect();
    let repeated = pair_by_key(old, new, &mut children);
    assert_eq!(
        repeated,
        !duplicate_groups(new).is_empty(),
        "it says whether the new keys have a repeat"
    );
    assert_eq!(children.len(), new.len(), "one tree for each new row");
    labels(&children)
}

#[test]
fn a_row_keeps_its_own_tree_at_every_kind_of_change() {
    // Each expected list is written out: the tree of the key in that place, or fresh (None) for a key the list did not have.
    let old = [10, 11, 12, 13, 14];
    // rows put in above, in the middle and below
    assert_eq!(
        paired(&old, &[1, 2, 10, 11, 12, 13, 14]),
        [None, None, Some(10), Some(11), Some(12), Some(13), Some(14)]
    );
    assert_eq!(
        paired(&old, &[10, 11, 5, 12, 13, 14]),
        [Some(10), Some(11), None, Some(12), Some(13), Some(14)]
    );
    assert_eq!(
        paired(&old, &[10, 11, 12, 13, 14, 99]),
        [Some(10), Some(11), Some(12), Some(13), Some(14), None]
    );
    // rows out above, a filter
    assert_eq!(paired(&old, &[12, 13, 14]), [Some(12), Some(13), Some(14)]);
    assert_eq!(paired(&old, &[11, 13]), [Some(11), Some(13)]);
    // a re-sort, a swap
    assert_eq!(
        paired(&old, &[14, 13, 12, 11, 10]),
        [Some(14), Some(13), Some(12), Some(11), Some(10)]
    );
    assert_eq!(
        paired(&old, &[10, 13, 12, 11, 14]),
        [Some(10), Some(13), Some(12), Some(11), Some(14)]
    );
    // a row replaced in its place by another key: fresh
    assert_eq!(
        paired(&old, &[10, 11, 77, 13, 14]),
        [Some(10), Some(11), None, Some(13), Some(14)]
    );
    // everything gone, and from nothing
    assert_eq!(paired(&old, &[]), Vec::<Option<u32>>::new());
    assert_eq!(paired(&[], &[1, 2]), [None, None]);
}

#[test]
fn a_key_that_occurs_twice_gives_and_takes_no_tree() {
    // In the old list: neither row has a tree to give, so both new rows with that key are fresh, and the others keep theirs.
    assert_eq!(
        paired(&[1, 2, 2, 3], &[3, 2, 1]),
        [Some(3), None, Some(1)],
        "the key that was twice has no owner"
    );
    // In the new list: the one tree of the key goes to neither.
    assert_eq!(
        paired(&[1, 2, 3], &[1, 2, 2, 3]),
        [Some(1), None, None, Some(3)],
        "the key that is twice now takes none"
    );
    // Beside a duplicate, a unique row is unaffected, above or below.
    assert_eq!(
        paired(&[5, 7, 7], &[9, 5, 7, 7]),
        [None, Some(5), None, None]
    );
    assert_eq!(
        paired(&[7, 7, 5], &[7, 7, 5, 9]),
        [None, None, Some(5), None]
    );
}

#[test]
fn trees_that_do_not_match_the_keys_they_were_made_for_start_every_row_afresh() {
    // A state whose keys say three rows and whose tree has two: nothing can be paired.
    let mut children = vec![labelled(1), labelled(2)];
    assert!(!pair_by_key(&[1, 2, 3], &[1, 2, 3], &mut children));
    assert_eq!(labels(&children), [None, None, None]);
    let mut children = vec![labelled(1)];
    assert!(
        pair_by_key(&[1, 2], &[5, 5], &mut children),
        "a repeat is still said"
    );
}

#[test]
fn the_groups_of_duplicate_keys_are_by_position_in_the_order_the_keys_first_occur() {
    assert!(duplicate_groups(&[1, 2, 3]).is_empty());
    assert_eq!(duplicate_groups(&[1, 2, 1]), vec![vec![0, 2]]);
    assert_eq!(
        duplicate_groups(&["b", "a", "b", "c", "a", "b"]),
        vec![vec![0, 2, 5], vec![1, 4]]
    );
}

#[cfg(debug_assertions)]
mod warning {
    use super::*;
    use crate::follow::warn::LOG;

    fn said() -> Vec<String> {
        LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn rows<'a>(keys: &[u32]) -> List<'a, u32, ()> {
        list(keys.iter().copied(), |k| *k, |k| text(k.to_string()).into())
    }

    #[test]
    fn the_message_names_the_rows_by_position_and_says_what_to_do() {
        let message = duplicate_message(&[vec![2, 5], vec![7, 9, 11]]).expect("duplicates");
        assert!(
            message.starts_with("snora::list: rows share a key"),
            "{message}"
        );
        assert!(
            message.contains("by position: 2 and 5; 7 and 9 and 11"),
            "{message}"
        );
        assert!(message.contains("Give every row its own key"), "{message}");
        // Past three groups the rest are counted, not listed.
        let many = duplicate_message(&[vec![0, 1], vec![2, 3], vec![4, 5], vec![6, 7], vec![8, 9]])
            .expect("duplicates");
        assert!(many.contains("0 and 1; 2 and 3; 4 and 5; 2 more"), "{many}");
        assert_eq!(duplicate_message(&[]), None);
    }

    #[test]
    fn no_warning_for_keys_that_differ() {
        said();
        let element: Element<'_, ()> = rows(&[1, 2, 3]).into();
        let mut tree = Tree::new(&element);
        tree.diff(&element);
        assert_eq!(said(), Vec::<String>::new());
    }

    #[test]
    fn the_warning_is_given_once_per_list_however_many_frames_follow() {
        said();
        // First build: the state is made, and says.
        let element: Element<'_, ()> = rows(&[1, 2, 2, 4]).into();
        let mut tree = Tree::new(&element);
        let first = said();
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(first[0].contains("by position: 1 and 2"), "{}", first[0]);
        // Later frames, the same duplicate, then a different one: the same list says nothing more.
        for keys in [&[1, 2, 2, 4][..], &[1, 2, 3, 3], &[4, 4]] {
            let next: Element<'_, ()> = rows(keys).into();
            tree.diff(&next);
        }
        assert_eq!(said(), Vec::<String>::new());
        // Another list, another warning.
        let other: Element<'_, ()> = rows(&[8, 8]).into();
        let _ = Tree::new(&other);
        assert_eq!(said().len(), 1);
    }

    #[test]
    fn a_duplicate_that_arrives_later_is_said_when_it_arrives() {
        said();
        let element: Element<'_, ()> = rows(&[1, 2, 3]).into();
        let mut tree = Tree::new(&element);
        assert_eq!(said(), Vec::<String>::new());
        let next: Element<'_, ()> = rows(&[1, 2, 3, 2]).into();
        tree.diff(&next);
        let got = said();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("by position: 1 and 3"), "{}", got[0]);
    }
}

#[test]
fn an_unchanged_list_leaves_each_rows_tree_where_it_was() {
    // The fast path: equal keys do not pair; the column's own diff pairs by place, which is right when the keys did not change.
    let element: Element<'_, ()> =
        list([1u32, 2, 3], |k| *k, |k| text(k.to_string()).into()).into();
    let mut tree = Tree::new(&element);
    for (index, child) in tree.children.iter_mut().enumerate() {
        child.state = TreeState::new(index as u32 + 100);
    }
    tree.diff(&element);
    assert_eq!(labels(&tree.children), [Some(100), Some(101), Some(102)]);
}

#[test]
fn a_changed_list_pairs_by_key_through_the_widget() {
    let old: Element<'_, ()> = list([1u32, 2, 3], |k| *k, |k| text(k.to_string()).into()).into();
    let mut tree = Tree::new(&old);
    for (index, child) in tree.children.iter_mut().enumerate() {
        child.state = TreeState::new(index as u32 + 100);
    }
    // 9 in above, 2 out: the rows 1 and 3 keep what they had; 9 is fresh (a `Row` is stateless, so its own state is `None`).
    let new: Element<'_, ()> = list([9u32, 1, 3], |k| *k, |k| text(k.to_string()).into()).into();
    tree.diff(&new);
    assert_eq!(tree.children.len(), 3);
    assert_eq!(label(&tree.children[1]), Some(100), "key 1 kept its tree");
    assert_eq!(label(&tree.children[2]), Some(102), "key 3 kept its tree");
    assert_eq!(label(&tree.children[0]), None, "key 9 is new");
}
