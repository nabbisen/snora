//! The public list: [`List`], and the function that makes one. The documentation is on the type and the function, because this
//! module is private.

use std::hash::Hash;

use iced::{Element, Length, Padding, Pixels, alignment};

/// **Rows that keep their own state at every change** (RFC-149 part 2). Each row keeps its own state (focus, caret, scroll, open or
/// shut) at every change. `keyed_column` keeps it only when rows are put in at the start or taken out.
///
/// iced keeps a widget's state, and so which control has focus, by its **place**. Put rows in above the focused one and the focus
/// stays in its place, which is now another row: the next Enter presses a control the reader did not choose. A `List` names each
/// row by a key you give, and pairs the row's state with its key, so the state follows the row at every insert, removal, move and
/// swap, in every kind of control, with no id on any of them.
///
/// Made by [`list()`](fn@list); convert it with `.into()` or use it where an `Element` is expected.
///
/// # What you get
///
/// - **Focus, a caret, a selection, a scroll offset and an open or shut state stay with their row.** A key that is new gets fresh
///   state; a key that is gone takes its state with it.
/// - **A dialog that closes** gives focus back to the row that held it, by its key, wherever the row went. (Without a list the
///   place is the only thing to go on, and a page that changed under the dialog gives focus back to another row, or to none.)
/// - **The keyboard route is a column's:** the list takes no focus of its own, and Tab moves through its rows' controls in row
///   order.
///
/// # What to know
///
/// - **Build the list always; an empty list is fine.** A list that appears together with its first row cannot keep that row's
///   state: the row is new, and so is the list.
/// - **A row that moves between two lists starts afresh.** A key belongs to one list; in the other it is new. A control with an id
///   follows it (`.id(..)`, [the book](https://nabbisen.github.io/snora/guides/keyboard.html#rows-that-arrive)).
/// - **Give every row its own key.** Two rows with one key are told apart by nothing, so both start with fresh state at every
///   change (nothing is focused, no state moves to the wrong row), and **a debug build says so once per list**, naming the rows by
///   position.
/// - **`keyed_column` gets an append wrong.** It keeps a row's state when rows are put in at the start or taken out, and gets
///   rows put in in the middle or at the end, a re-sort and a swap wrong; a plain `column` gets every one of those wrong but an
///   append. Use the list for rows that change.
///
/// ```
/// # use iced::widget::{text, text_input};
/// # #[derive(Clone)] enum Event { Open(u32), Typed(String) }
/// # struct Message { id: u32, words: String }
/// // One key type for the items and for the rows that no item gives.
/// #[derive(Clone, PartialEq, Eq, Hash)]
/// enum Key { Message(u32), Input }
///
/// fn view<'a>(messages: &'a [Message], draft: &'a str) -> iced::Element<'a, Event> {
///     snora::list(
///         messages,
///         |message| Key::Message(message.id),
///         |message| {
///             snora::control(text(&message.words), snora::LayoutDirection::Ltr)
///                 .on_press(Event::Open(message.id))
///                 .into()
///         },
///     )
///     // The input is the last row, and keeps its caret when messages arrive above it.
///     .push(Key::Input, text_input("Say something", draft).on_input(Event::Typed))
///     .into()
/// }
/// # let _ = view;
/// ```
#[must_use = "a list does nothing until it is added to a view"]
pub struct List<'a, K, Message> {
    inner: snora_interaction::List<'a, K, Message>,
}

/// The rows of `items`, each made by `view` and each named by `key`: **each row keeps its own state (focus, caret, scroll, open or
/// shut) at every change.** `keyed_column` keeps it only when rows are put in at the start or taken out.
///
/// The key is `Hash + Eq + Clone + 'static`. It comes from the item with the row, so a row cannot be given another's key, and a
/// missing key is a compile error. For a row that no item gives (a header, an input as the last row) use
/// [`List::push`], with the same key type (an enum, as in the example). See [`List`] for what you get and what to know.
pub fn list<'a, T, K, Message>(
    items: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
    view: impl Fn(T) -> Element<'a, Message>,
) -> List<'a, K, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    List {
        inner: snora_interaction::list(items, key, view),
    }
}

impl<'a, K, Message> List<'a, K, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    /// A row that no item gives (a header, an input as the last row), named `key`. The key is of the type of the items' keys, and
    /// must differ from theirs.
    pub fn push(mut self, key: K, row: impl Into<Element<'a, Message>>) -> Self {
        self.inner = self.inner.push(key, row);
        self
    }
}

impl<K, Message> List<'_, K, Message> {
    /// The spacing between rows.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.inner = self.inner.spacing(spacing);
        self
    }

    /// The padding around the rows.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.inner = self.inner.padding(padding);
        self
    }

    /// The width of the list.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    /// The height of the list.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    /// The maximum width of the list.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.inner = self.inner.max_width(width);
        self
    }

    /// How rows narrower than the list sit in it.
    pub fn align_x(mut self, align: impl Into<alignment::Horizontal>) -> Self {
        self.inner = self.inner.align_x(align);
        self
    }
}

impl<'a, K, Message> From<List<'a, K, Message>> for Element<'a, Message>
where
    K: Hash + Eq + Clone + 'static,
    Message: 'a,
{
    fn from(list: List<'a, K, Message>) -> Self {
        list.inner.into()
    }
}
