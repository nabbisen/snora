//! [`List`]: rows that keep their own state with their key (RFC-149 part 2).
//!
//! iced keeps a widget's state, and so which control has focus, by its **place** in the tree: `Tree::diff_children` pairs old and
//! new children by index. Put rows in above the focused one and the focus flag stays in its slot, which now belongs to another row.
//! `keyed_column` searches for one change and pairs by place for every other.
//!
//! A `List` is a column whose `diff` first **reorders the rows' trees by key**, so that iced's own pairing by place then pairs each
//! row with its own tree. Focus, a caret, a selection, a scroll offset and an open or shut state all live in those trees: all of
//! them stay with the row, at every insert, removal, move and swap. A key that is new gets a fresh tree; a key that is gone takes its
//! tree with it. **A key that occurs twice gives its rows fresh trees** (which row the state belongs to cannot be told), and a debug
//! build says so once per list.
//!
//! Every method but `diff` is the wrapped [`iced::widget::Column`]'s.
//!
//! **What the list adds for [`Inert`](crate::Inert):** the list and each of its rows bracket their focus targets with a `custom`
//! mark, so that a dialog that closes over the page finds the row that held focus **by its key**, wherever the row went, and not by
//! its position (RFC-149 part 2, R-8). An operation that does not know the marks ignores them.
//!
//! **Not for applications:** it is `snora::list`'s widget. The application-facing page is `snora::list`; this crate is for snora's
//! own crates.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use iced::{Element, Length, Padding, Pixels, Rectangle, Size, Theme, Vector, alignment};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// Which list is which, for as long as a list lives (and not by a state's address, which can be reused: RFC-149 Unit 0b).
static NEXT_SERIAL: AtomicU64 = AtomicU64::new(1);

/// What a list and its rows report to an operation, around their focus targets: "inside, a target belongs to the row of this key of
/// this list". Read by [`Inert`](crate::Inert)'s survey; every other operation ignores it.
#[derive(Debug)]
pub(crate) enum StateKept {
    /// A list begins: its serial.
    List(u64),
    /// The list ends.
    ListEnd,
    /// A row of the list begins: the hash of its key.
    Row(u64),
    /// The row ends.
    RowEnd,
}

/// The keys the last `diff` saw, which list this is, and whether its duplicate keys were said.
struct State<K> {
    keys: Vec<K>,
    serial: u64,
    /// The debug warning for duplicate keys has been given for this list.
    #[cfg(debug_assertions)]
    said: bool,
}

fn hash_of<K: Hash>(key: &K) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

/// A row: its content, bracketed by the hash of its key.
struct Row<'a, Message> {
    hash: u64,
    inner: Element<'a, Message>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Row<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        Widget::size(self.inner.as_widget())
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(None, layout.bounds(), &mut StateKept::Row(self.hash));
        self.inner
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, layout.bounds(), &mut StateKept::RowEnd);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.inner.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.inner.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.inner.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.inner.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// **Rows that keep their own state at every change.** Each row keeps its own state (focus, caret, scroll, open or shut) at every
/// change. `keyed_column` keeps it only when rows are put in at the start or taken out.
///
/// Made by [`list()`]; `snora::list` is its application-facing page.
///
/// **Not for applications:** `snora` re-exports it as `snora::list`, and builds nothing else on it; depend on `snora`, not on this
/// crate.
pub struct List<'a, K, Message> {
    keys: Vec<K>,
    column: iced::widget::Column<'a, Message, Theme, iced::Renderer>,
}

/// The rows of `items`, each made by `view` and each named by `key`.
///
/// **Not for applications:** the engine's page is `snora::list`, which says what a reader gets and when to build one.
pub fn list<'a, T, K, Message>(
    items: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
    view: impl Fn(T) -> Element<'a, Message>,
) -> List<'a, K, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    let mut rows = List {
        keys: Vec::new(),
        column: iced::widget::Column::new(),
    };
    for item in items {
        let named = key(&item);
        rows.append(named, view(item));
    }
    rows
}

impl<'a, K, Message> List<'a, K, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    /// A row that no item gives (a header, an input as the last row), named `key`. The key is of the type of the items' keys.
    #[must_use]
    pub fn push(mut self, key: K, row: impl Into<Element<'a, Message>>) -> Self {
        self.append(key, row.into());
        self
    }

    fn append(&mut self, key: K, row: Element<'a, Message>) {
        let hash = hash_of(&key);
        self.keys.push(key);
        let column = std::mem::replace(&mut self.column, iced::widget::Column::new());
        self.column = column.push(Element::new(Row { hash, inner: row }));
    }
}

impl<K, Message> List<'_, K, Message> {
    /// The spacing between rows.
    #[must_use]
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.column = self.column.spacing(spacing);
        self
    }

    /// The padding around the rows.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.column = self.column.padding(padding);
        self
    }

    /// The width of the list.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.column = self.column.width(width);
        self
    }

    /// The height of the list.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.column = self.column.height(height);
        self
    }

    /// The maximum width of the list.
    #[must_use]
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.column = self.column.max_width(width);
        self
    }

    /// How rows narrower than the list sit in it.
    #[must_use]
    pub fn align_x(mut self, align: impl Into<alignment::Horizontal>) -> Self {
        self.column = self.column.align_x(align);
        self
    }
}

impl<K: Hash + Eq, Message> List<'_, K, Message> {
    /// The positions of the rows that share a key, a group for each key that occurs more than once, in the order the keys first
    /// occur.
    pub(crate) fn duplicates(&self) -> Vec<Vec<usize>> {
        duplicate_groups(&self.keys)
    }
}

/// The positions of the rows that share a key: a group for each key that occurs more than once, by its first position.
fn duplicate_groups<K: Hash + Eq>(keys: &[K]) -> Vec<Vec<usize>> {
    let mut at: HashMap<&K, Vec<usize>> = HashMap::new();
    for (position, key) in keys.iter().enumerate() {
        at.entry(key).or_default().push(position);
    }
    let mut groups: Vec<Vec<usize>> = at.into_values().filter(|g| g.len() > 1).collect();
    groups.sort_by_key(|g| g[0]);
    groups
}

/// The debug warning for duplicate keys, or `None`. By position, because `K` need not be `Debug`.
#[cfg(debug_assertions)]
fn duplicate_message(groups: &[Vec<usize>]) -> Option<String> {
    if groups.is_empty() {
        return None;
    }
    const SHOWN: usize = 3;
    let mut named: Vec<String> = groups
        .iter()
        .take(SHOWN)
        .map(|group| {
            let places: Vec<String> = group.iter().map(ToString::to_string).collect();
            places.join(" and ")
        })
        .collect();
    if groups.len() > SHOWN {
        named.push(format!("{} more", groups.len() - SHOWN));
    }
    Some(format!(
        "snora::list: rows share a key (by position: {}). Rows with the same key cannot be told apart, so each of them starts with \
         fresh state (focus, caret, scroll) at every change. Give every row its own key.",
        named.join("; ")
    ))
}

#[cfg(debug_assertions)]
fn warn_duplicates(groups: &[Vec<usize>], said: &mut bool) {
    if *said {
        return;
    }
    if let Some(message) = duplicate_message(groups) {
        *said = true;
        crate::follow::warn::say(&crate::follow::warn::Said { message });
    }
}

impl<'a, K, Message> Widget<Message, Theme, iced::Renderer> for List<'a, K, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<K>>()
    }

    fn state(&self) -> tree::State {
        #[cfg(debug_assertions)]
        let mut said = false;
        #[cfg(debug_assertions)]
        warn_duplicates(&self.duplicates(), &mut said);
        tree::State::new(State {
            keys: self.keys.clone(),
            serial: NEXT_SERIAL.fetch_add(1, Ordering::Relaxed),
            #[cfg(debug_assertions)]
            said,
        })
    }

    fn children(&self) -> Vec<Tree> {
        Widget::children(&self.column)
    }

    fn diff(&self, tree: &mut Tree) {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<K>>();
        // An unchanged list: the rows are where the column will look for them, and the work is the column's own.
        if state.keys != self.keys {
            let repeated = pair_by_key(&state.keys, &self.keys, children);
            // Only a list that has a repeated key pays for finding where.
            #[cfg(debug_assertions)]
            if repeated {
                warn_duplicates(&self.duplicates(), &mut state.said);
            }
            #[cfg(not(debug_assertions))]
            let _ = repeated;
        }
        Widget::diff(&self.column, tree);
        tree.state
            .downcast_mut::<State<K>>()
            .keys
            .clone_from(&self.keys);
    }

    fn size(&self) -> Size<Length> {
        Widget::size(&self.column)
    }

    fn size_hint(&self) -> Size<Length> {
        Widget::size_hint(&self.column)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        Widget::layout(&mut self.column, tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let serial = tree.state.downcast_ref::<State<K>>().serial;
        operation.custom(None, bounds, &mut StateKept::List(serial));
        Widget::operate(&mut self.column, tree, layout, renderer, operation);
        operation.custom(None, bounds, &mut StateKept::ListEnd);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        Widget::update(
            &mut self.column,
            tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        Widget::mouse_interaction(&self.column, tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        Widget::draw(
            &self.column,
            tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        Widget::overlay(
            &mut self.column,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, K, Message> From<List<'a, K, Message>> for Element<'a, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    fn from(list: List<'a, K, Message>) -> Self {
        Element::new(list)
    }
}

/// Reorders `children` (the trees of the rows of `old`) to be the trees of the rows of `new`: a key in both keeps its tree; a key
/// only in `new` gets an empty one (which `Column`'s diff turns into a new state); a key only in `old` is dropped. **A key that
/// occurs twice, in either, takes no tree and gives none**: which row the state belongs to cannot be told. Whether `new` has a key
/// that occurs twice (the warning's cue, found in the pass that pairs, so that a list with none pays for nothing more).
pub(crate) fn pair_by_key<K: Hash + Eq>(old: &[K], new: &[K], children: &mut Vec<Tree>) -> bool {
    if children.len() != old.len() {
        // The trees do not match the keys they were made for: start every row afresh.
        *children = new.iter().map(|_| Tree::empty()).collect();
        return !duplicate_groups(new).is_empty();
    }
    // An old key's place, or `None` where it occurs twice.
    let mut at: HashMap<&K, Option<usize>> = HashMap::with_capacity(old.len());
    for (index, key) in old.iter().enumerate() {
        at.entry(key)
            .and_modify(|place| *place = None)
            .or_insert(Some(index));
    }
    let mut count: HashMap<&K, u32> = HashMap::with_capacity(new.len());
    let mut repeated = false;
    for key in new {
        let seen = count.entry(key).or_insert(0);
        *seen += 1;
        repeated |= *seen > 1;
    }
    let mut old_trees: Vec<Option<Tree>> = std::mem::take(children).into_iter().map(Some).collect();
    *children = new
        .iter()
        .map(|key| {
            let tree = match (count[key], at.get(key)) {
                (1, Some(Some(index))) => old_trees[*index].take(),
                _ => None,
            };
            tree.unwrap_or_else(Tree::empty)
        })
        .collect();
    repeated
}

#[cfg(test)]
mod tests;
