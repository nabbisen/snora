//! The warning of RFC-149 R-5. **Debug builds only: a release build compiles none of this.**
//!
//! Where focus is on a control that has no id that stays the same, and the controls around it
//! changed, snora cannot tell whether it is still the one the reader chose. In a debug build it
//! says so once per control, and how to fix it.
//!
//! - **What "around it" reads:** the controls from the first to the focused one, each as its words (a
//!   [`Control`](crate::Control)'s text) or as "an input". Ids are not read: one made in `view`
//!   differs at every build and says nothing about the rows. A change after the focused control
//!   cannot move focus onto another, so it is not read.
//! - **Not for snora's own chrome:** a tab, a side bar item or a header menu title follows the chrome
//!   rule (RFC-137), and says what it is. It is never warned about. **Nor is any control an
//!   application cannot give an id** ([`unwarned`](crate::unwarned)): a breadcrumb's crumbs, a menu's
//!   items, a toast's close mark, a notice's buttons. The warning names a fix; it is never about a
//!   control that cannot take it. `every_control_names_its_fix.rs` holds that for every control in the
//!   inventory.
//! - **Twins first:** a control whose words another focus target shares is the destructive case
//!   (Delete on every row), and the message says so.
//! - **An id made in `view` is not an id that stays the same:** it is gone at every frame, so it is
//!   warned about as one with no id.
//! - The warning reads the page once per frame while focus is on such a control, in debug builds.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use iced::Rectangle;
use iced_core::widget::Id;
use iced_core::widget::operation::{Focusable, Operation};

use crate::into_view::{FocusReport, Focused};

/// One focus target, as the warning reads it.
struct Entry {
    /// What it reads as: its words, or "an input".
    read: u64,
    words: String,
    control: bool,
    focused: bool,
}

#[derive(Default)]
struct Look {
    entries: Vec<Entry>,
    /// The last target is a control whose content is walked next.
    open: bool,
    /// The controls whose content is being walked.
    inside: Vec<usize>,
}

fn hash(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

impl Operation for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if std::mem::take(&mut self.open) {
            self.inside.push(self.entries.len() - 1);
            operate(self);
            self.inside.pop();
        } else {
            operate(self);
        }
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.entries.push(Entry {
            read: hash("input"),
            words: String::new(),
            control: false,
            focused: state.is_focused(),
        });
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if state.is::<FocusReport>()
            && let Some(last) = self.entries.last_mut()
        {
            last.control = true;
            self.open = true;
        }
    }

    fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, text: &str) {
        if let Some(&at) = self.inside.last() {
            self.entries[at].words.push_str(text);
            self.entries[at].words.push(' ');
        }
    }
}

/// What the warning remembers.
#[derive(Default)]
pub(crate) struct Memory {
    /// The focused control's state, and what the controls up to it read as at the last frame.
    prefix: Option<((usize, Option<u64>), u64)>,
    /// The controls already warned about.
    warned: HashSet<(usize, Option<u64>)>,
}

/// What to say at a frame.
pub(crate) struct Said {
    pub(crate) message: String,
}

/// At a frame where focus is on `focused`, which has no id that stays the same: the warning, if its
/// time has come. `unstable` is that its id was made in `view`.
pub(crate) fn observe<Message>(
    memory: &mut Memory,
    focused: &Focused,
    unstable: bool,
    content: &mut iced::Element<'_, Message>,
    tree: &mut iced_core::widget::Tree,
    layout: iced_core::layout::Layout<'_>,
    renderer: &iced::Renderer,
) -> Option<Said> {
    if focused.chrome || (focused.named.is_some() && !unstable) {
        memory.prefix = None;
        return None;
    }
    let mut look = Look::default();
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut look);
    let at = look.entries.iter().position(|e| e.focused)?;
    for entry in &mut look.entries {
        if entry.control {
            entry.read = hash(("words", &entry.words));
        }
    }
    let key = focused.identity.key();
    let digest = hash(
        look.entries[..=at]
            .iter()
            .map(|e| e.read)
            .collect::<Vec<_>>(),
    );
    let changed = matches!(memory.prefix, Some((was, then)) if was == key && then != digest);
    memory.prefix = Some((key, digest));
    if !changed || !memory.warned.insert(key) {
        return None;
    }
    // Never grow without bound in a long session.
    if memory.warned.len() > 4096 {
        memory.warned.clear();
    }
    let me = &look.entries[at];
    let twins = me.control
        && !me.words.is_empty()
        && look
            .entries
            .iter()
            .enumerate()
            .any(|(i, e)| i != at && e.control && e.words == me.words);
    let what = if me.control {
        "a control"
    } else {
        "an input or editor"
    };
    let mut message = format!(
        "snora: focus is on {what} without a stable id, and the controls around it changed: snora \
         cannot tell whether it is the one the reader chose."
    );
    if twins {
        message.push_str(&format!(
            " Another control says the same (\"{}\"): a press could land on the wrong row.",
            me.words.trim()
        ));
    }
    message.push_str(if unstable {
        " Its id is made again at every build: make it once, in your state, and give it an id that \
         stays the same."
    } else {
        " Give it an id that stays the same."
    });
    message.push_str(
        " For rows, `snora::list` keeps each row's state with its key and needs no id on any \
         control.",
    );
    Some(Said { message })
}

/// RFC-159 R-3: a control laid out with no width or no height, which is no target and does nothing.
#[cfg(debug_assertions)]
pub(crate) fn no_size(name: &str, bounds: Rectangle) -> Said {
    Said {
        message: format!(
            "snora: a {name} is laid out {} x {} px, so it cannot be seen, takes no focus and cannot be used. \
             It has no room: give it some (a larger window, a scroll area, or a row that wraps).",
            bounds.width, bounds.height
        ),
    }
}

/// RFC-161: Tab was pressed, nothing took it, and `render` is not the whole window, so snora does not answer it.
#[cfg(debug_assertions)]
pub(crate) fn not_the_whole_window() -> Said {
    Said {
        message: "snora: Tab was pressed and nothing took it, and `render` is not the whole of this window, so snora left the key to \
                  the application: it does not move focus here. Wrap the window's whole view in \
                  `snora::keyboard::answer_tab(..)`, so that Tab reaches every control in it."
            .to_owned(),
    }
}

/// Where the warnings go: standard error, and, in this crate's own tests, a list to read back.
pub(crate) fn say(said: &Said) {
    eprintln!("{}", said.message);
    #[cfg(test)]
    LOG.with(|log| log.borrow_mut().push(said.message.clone()));
}

#[cfg(test)]
thread_local! {
    /// What was said on this thread, for the tests to read.
    pub(crate) static LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}
