//! A bar names its items **once** (RFC-157 R-3): one value per bar, made in one pass, and one place per item handed out in order.
//!
//! The side bar, the tab bar and the header's menu titles are bars whose items keep focus after a press, and are found again by
//! what the items are called ([`ItemPlace`]). Until 0.75 each item was given the whole bar and its own index,
//! and named every other item of the bar: n names, n times, so 10x the items took 68x the time (RFC-157 F-2). Here the bar's items are named
//! once, in linear time, and **an item takes its place and nothing else: no bar and no index** (A-2), so there is no number to get wrong
//! and nothing here can panic on one.
//!
//! **Not for applications**, and in no re-export of `snora`: an item that moves, which an application's own control may, would lose its
//! focus whenever it did. An application's own navigation declares [`Control::keeps_focus`](crate::Control::keeps_focus).
//!
//! ```
//! use snora_interaction::Places;
//!
//! // What every tab of the bar shows, in order: named once.
//! let tabs = ["Files", "Search", "Settings"];
//! let mut places = Places::new(&tabs);
//! assert_eq!(places.len(), 3);
//!
//! // Each tab takes the next place, and keeps its control with `place.keep(control)`; there is no index to give.
//! for _tab in &tabs {
//!     let _place = places.next().expect("one place per item");
//! }
//! assert!(places.next().is_none());
//! ```

use crate::control::{Control, Place, chain, name_hash};

/// What one item of a bar is, for finding it again: what it is called, where it is, and what comes before it and after it.
///
/// **Not for applications:** public because `snora-widgets` gives each item of its side bar, tab bar and header its place with it.
///
/// Made by [`Places`], one per item, in the bar's order; given to the item's control with [`ItemPlace::keep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemPlace(Place);

impl ItemPlace {
    /// Declares that `control` keeps focus after what it does, **for a control whose place does not move**: an item of snora's
    /// own tab bar or side bar, or a header menu's title. **Not for applications**, whose own navigation declares
    /// [`Control::keeps_focus`].
    ///
    /// After a press from the keyboard, and when a menu or a modal it led to closes, focus is on the control that now holds this
    /// one's state, however many controls the page added or removed meanwhile, **if that control is still this item:** it shows the
    /// same name, or it is at the same place and every other item shows what it did. Otherwise (the bar or the header is gone, an
    /// item was put in or taken out before it, the bar was reshaped) nothing is focused: a state slot is a position, so the names
    /// are what tell one item from the next.
    #[must_use]
    pub fn keep<'a, Message>(self, control: Control<'a, Message>) -> Control<'a, Message> {
        control.keeping_place(self.0)
    }

    /// Is `now` still this item? It is if it has the same name, or if it is at the same place and every other item is named as before:
    /// the item alone was renamed. Otherwise the bar was reshaped and it cannot be told. **Items that share a name cannot be told
    /// apart by their names**: one of them is still the other.
    #[must_use]
    pub fn is_still(self, now: Self) -> bool {
        self.0.is_still(now.0)
    }
}

/// The places of every item of a bar, handed out in order: **one value per bar, made in linear time** (RFC-157 R-3).
///
/// **Not for applications:** public because `snora-widgets` makes one for each of its three bars.
///
/// `Places::new(&names)` takes what every item of the bar shows, in order. It is an [`Iterator`]: the first call to `next` is the
/// first item's place, and so on; it ends after the last item. An item that takes the next place cannot take another item's, and a
/// bar of n items names its items n times and not n times n.
#[derive(Debug, Clone)]
pub struct Places {
    places: std::vec::IntoIter<ItemPlace>,
}

impl Places {
    /// The places of a bar whose items are called `bar`, in order.
    #[must_use]
    pub fn new(bar: &[impl AsRef<str>]) -> Self {
        // What comes after each item, read from the end: `after[i]` is the run of names from item `i` to the last.
        let mut after = vec![0_u64; bar.len() + 1];
        for (i, item) in bar.iter().enumerate().rev() {
            after[i] = chain(after[i + 1], item.as_ref());
        }
        let mut before = 0_u64;
        let places: Vec<ItemPlace> = bar
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let place = Place {
                    name: name_hash(item.as_ref()),
                    index,
                    before,
                    after: after[index + 1],
                };
                before = chain(before, item.as_ref());
                ItemPlace(place)
            })
            .collect();
        Self {
            places: places.into_iter(),
        }
    }
}

impl Iterator for Places {
    type Item = ItemPlace;

    fn next(&mut self) -> Option<ItemPlace> {
        self.places.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.places.size_hint()
    }
}

impl ExactSizeIterator for Places {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::PressEffect;
    use crate::{Control, Ring, StyleFn};

    /// Every bar of up to four items over three names, repeated names included, the empty bar too: 1 + 3 + 9 + 27 + 81 = 121 bars.
    fn every_short_bar() -> Vec<Vec<&'static str>> {
        let names = ["a", "b", "c"];
        let mut bars: Vec<Vec<&'static str>> = vec![vec![]];
        let mut last: Vec<Vec<&'static str>> = vec![vec![]];
        for _ in 0..4 {
            let mut next = Vec::new();
            for bar in &last {
                for name in names {
                    let mut longer = bar.clone();
                    longer.push(name);
                    next.push(longer);
                }
            }
            bars.extend(next.iter().cloned());
            last = next;
        }
        bars
    }

    fn places_of(bar: &[&str]) -> Vec<ItemPlace> {
        Places::new(bar).collect()
    }

    /// **The rule for finding an item again is the one 0.69 gave, stated here on the strings and not through the code under
    /// test:** an item is still itself if it is called the same, or if it is at the same position and **every other item of its
    /// bar is called what it was, in order** (RFC-157 R-3: "the rule does not change"). The statement is the one in
    /// `Place::is_still`'s own doc.
    fn still_by_the_rule(old: &[&str], i: usize, new: &[&str], j: usize) -> bool {
        let others = |bar: &[&str], at: usize| -> Vec<String> {
            bar.iter()
                .enumerate()
                .filter(|(k, _)| *k != at)
                .map(|(_, name)| (*name).to_owned())
                .collect()
        };
        old[i] == new[j] || (i == j && others(old, i) == others(new, j))
    }

    /// **RFC-157 R-3, "the same answer as the old rule": for every pair of short bars and every position in each, the places say
    /// what the rule says.** The bars are every bar of up to four items over three names, repeated names included (121 of them),
    /// the old one against the new one, every position against every position (the test prints how many questions that is, and how
    /// many answer "still this item"), against the rule stated on the strings above. **Would not catch** a difference that needs a longer bar or a
    /// fourth name, or two different bars whose 64-bit hashes collide.
    #[test]
    fn a_place_says_what_the_rule_says_for_every_pair_of_short_bars() {
        let bars = every_short_bar();
        assert_eq!(bars.len(), 121, "premise: the bars listed are all of them");
        let (mut asked, mut same) = (0_usize, 0_usize);
        for old in &bars {
            let old_places = places_of(old);
            assert_eq!(old_places.len(), old.len(), "one place per item");
            for new in &bars {
                let new_places = places_of(new);
                for (i, before) in old_places.iter().enumerate() {
                    for (j, now) in new_places.iter().enumerate() {
                        let wanted = still_by_the_rule(old, i, new, j);
                        asked += 1;
                        same += usize::from(wanted);
                        assert_eq!(
                            before.0.is_still(now.0),
                            wanted,
                            "item {i} of {old:?} against item {j} of {new:?}"
                        );
                    }
                }
            }
        }
        // The probe sees both answers, and enough of them: a rule that said "yes" or "no" to everything would not pass.
        assert!(same > 1_000 && asked - same > 1_000, "{same} of {asked}");
        println!("places: {asked} questions, {same} of them 'still this item'");
    }

    /// **Places are handed out in order and end with the bar:** n items give n places, each at its own position, and then none.
    #[test]
    fn a_bar_hands_out_one_place_per_item_in_order_and_then_none() {
        let mut places = Places::new(&["a", "b", "c"]);
        assert_eq!(places.len(), 3);
        for index in 0..3 {
            assert_eq!(places.next().map(|p| p.0.index), Some(index));
        }
        assert!(places.next().is_none());
        assert!(places.next().is_none(), "and stays ended");
        assert_eq!(
            Places::new(&[] as &[&str]).count(),
            0,
            "an empty bar has no place"
        );
    }

    fn control(name: &'static str) -> Control<'static, ()> {
        let style: StyleFn<'static> = Box::new(|_, _| iced::widget::button::Style::default());
        let ring = Ring {
            color: Box::new(|_| iced::Color::BLACK),
            width: 2.0,
            offset: 2.0,
        };
        Control::new(iced::widget::text(name), style, ring)
    }

    /// **`ItemPlace::keep` gives the control the place of the item it was made for, and no other item's:** for every item of every
    /// short bar (121 bars), the control declares exactly that item's place, and no two items of one bar declare the same. A `keep`
    /// that gave every item one place, or the next item's, would find the wrong control again after a rebuild (RFC-157 R-3). **Would
    /// not catch** a fault that only shows in a bar of more than four items, or in how the engine reads the place after a press
    /// (`inert`'s tests do that).
    #[test]
    fn keep_declares_the_place_of_its_own_item_and_no_other() {
        for bar in every_short_bar() {
            let places = places_of(&bar);
            let declared: Vec<PressEffect> = places
                .iter()
                .enumerate()
                .map(|(index, place)| place.keep(control(bar[index])).press_effect())
                .collect();
            for (index, place) in places.iter().enumerate() {
                assert_eq!(
                    declared[index],
                    PressEffect::KeepsPlace(place.0),
                    "item {index} of {bar:?} declares its own place"
                );
                for (other, effect) in declared.iter().enumerate() {
                    if other != index {
                        assert_ne!(
                            declared[index], *effect,
                            "items {index} and {other} of {bar:?} declare one place"
                        );
                    }
                }
            }
        }
    }

    /// An item's own name changing, nothing else, is the case the rule is for (an item its own press renamed): found again.
    /// An item put in before it, or the bar reshaped, is not.
    #[test]
    fn an_item_its_own_press_renamed_is_found_and_a_reshaped_bar_is_not() {
        let old = places_of(&["Files", "Search", "Settings"]);
        let renamed = places_of(&["Files", "Find", "Settings"]);
        assert!(old[1].0.is_still(renamed[1].0), "renamed alone, same place");
        let put_in_before = places_of(&["New", "Files", "Search", "Settings"]);
        assert!(
            old[1].0.is_still(put_in_before[2].0),
            "same name wherever it moved"
        );
        assert!(
            !old[1].0.is_still(put_in_before[1].0),
            "another item at the old position, the bar reshaped"
        );
        let two_renamed = places_of(&["Files", "Find", "Options"]);
        assert!(
            !old[1].0.is_still(two_renamed[1].0),
            "two renamed: cannot be told"
        );
    }
}
