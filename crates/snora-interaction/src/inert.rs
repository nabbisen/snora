//! [`Inert`]: a layer the keyboard cannot reach (RFC-119).
//!
//! # What it is for
//!
//! A modal stops the pointer (its dim captures the press) and not the
//! keyboard: `focus_next` walks every focusable in the window's tree, and a
//! key press reaches every layer of a `stack` that nobody captured. So with a
//! dialog open, Tab lands on a control the dim is covering and Enter presses
//! it. `Inert` wraps a layer the pointer cannot reach and, while it is inert:
//!
//! - reports **no focus target** from its content (`operate` hides
//!   `focusable`; `container`, `text`, `scrollable` and the rest still pass, so
//!   selectors and tests still find the content), **except the trigger of an open
//!   list** (see [`beneath_menus`](Inert::beneath_menus));
//! - delivers **no keyboard or input-method event** to its content;
//! - gives its content **no pointer** (RFC-125): whatever the keyboard cannot
//!   reach, the pointer cannot reach either, so a covered layer shows no hover
//!   and no pointer shape, a drag that began before it was covered does not move
//!   anything, and a tooltip on it is not drawn. A wheel that falls through to it
//!   is **captured and does nothing** (it does not close what is open, it does
//!   not scroll the page). What covers it is a surface: a press on it and Escape
//!   close what is open (Law 7), and the backdrops publish that, not `Inert`
//!   (except for a menu's own cover, see
//!   [`beneath_menus`](Inert::beneath_menus));
//! - leaves drawing and layout alone, and **still delivers window events and
//!   redraws**, so an animation beneath keeps running.
//!
//! # Its public surface
//!
//! `Inert` and [`OnEscape`](crate::OnEscape) are public because the engine
//! (`snora`) builds them. They are not for applications: an application gets
//! their behaviour from `snora::render`.
//!
//! # Always in the tree
//!
//! The runtime keeps a widget's state by its place in the tree, so wrapping a
//! layer **only while a modal is open** would reshape the tree twice (on open
//! and on close) and reset the page each time: scroll offsets, a text input's
//! cursor, focus. `Inert` is therefore built around the layer **always**, and
//! switched by a flag.
//!
//! # The opener's focus
//!
//! When it becomes inert, the control that held focus in its content loses it
//! (so no ring is drawn under the dim) and `Inert` remembers which it was; when
//! it becomes reachable again, that control gets its focus back.
//!
//! **How the control is identified: by its position among the content's focus
//! targets, with their count.** Not by `widget::Id`: a `Control`'s id is made
//! when it is built, and every `view` builds again. The position survives a
//! rebuild because `Inert`'s own state does (it is always in the tree), and it
//! is checked against the count: if the layer's focus targets changed while
//! covered, nothing is restored, and focus is simply nowhere, which is what a
//! user can predict.
//!
//! **The application's own choice wins.** If anything in the layer has focus
//! when it becomes reachable again (the application closed the modal and moved
//! focus itself, say to a search field, with a focus task), nothing is
//! restored: two targets would otherwise hold focus, and the explicit choice
//! would be overridden.
//!
//! > **When a modal closes, focus returns to the control that had it, unless
//! > the page now has a different number of controls, or the application has
//! > focused something itself. Then focus is wherever the application put it,
//! > or nowhere.**
//!
//! **A control that had focus and is disabled while the page is covered, or as the cover goes** (RFC-157 A-6: *Save*, confirmed in a
//! dialog, disabled while it saves) **is Tab's starting point when the cover is gone.** The park flags whichever control has focus;
//! a flagged control that is disabled makes itself the starting point (in its own state, so nothing here reads it), and enabled again
//! under the cover it takes that back, since then the cover gives focus back as above. Under the cover it gives none.
//!
//! **snora's own bar items and header menu titles** ([`ItemPlace::keep`](crate::ItemPlace::keep)) do not
//! move when the page changes, so for them the count is not read: the cover flags the control's own
//! state on the way in, and on the way out focus goes to the control that holds the flag, if it is
//! still that item: the same name, or the same place with every other item of the bar named as
//! before (the item alone was renamed). Otherwise nothing. The count rule stays for every other
//! control: an opener inside the page may be gone.
//!
//! # After a press (RFC-120, RFC-137)
//!
//! `Inert` is also the **tracker** for where focus goes after the focused control is pressed and the
//! application rebuilds: when it goes away (RFC-120), and when it stays while others come or go
//! (RFC-137). It is always in the tree, keeps its state across the application's rebuilds, and can
//! run an operation over its content in `update`. Nothing else can: a control's own `update` sees no
//! sibling, and a `Shell` cannot run an operation.
//!
//! > **When the focused control goes away, focus moves to its nearest neighbour in the same group:
//! > the next one, or else the previous one. Otherwise, nothing is focused.**
//! >
//! > **A control that declared [`keeps_focus`](Control::keeps_focus) keeps focus after a press from
//! > the keyboard, whatever else the press adds or removes.**
//!
//! - **After a press** of the focused control ([`Control`](crate::Control) marks itself when it
//!   publishes), `Inert` surveys its content's focus targets in Tab order, with the containers each
//!   sits in and each one's `Id`, and remembers the survey. (iced keeps state by position: 0.55.0 left
//!   focus on whichever control moved into the removed one's place, and one more Enter pressed it.)
//!   Only a press **of the focused control** is surveyed, which is a press from the keyboard: a click
//!   focuses nothing, so it is left alone, and Tab carries on from the clicked control (RFC-121).
//! - **At the next `RedrawRequested`**, before anything is drawn, or before an operation if one comes
//!   first: if focus is anywhere **but** the pressed control's position (where the position left it),
//!   the application put it there and it wins. **"Inherited" is recognised by the state, not by Tab
//!   index:** iced keeps a control's state by its place in the *tree*, so when a press also changes how
//!   many controls come before the pressed one, the focus its state carried can sit on another
//!   control, at another place in Tab order. The press leaves a flag on the pressed control's own
//!   state ([`PressMark`](crate::control)), the rebuild reads it with each target, and a focused target
//!   that carries it holds the inherited focus (RFC-137 review, B-1). That focus is taken off, and then
//!   one of two rules decides:
//!   - **The control declared `keeps_focus`** (RFC-137): focus goes to the one target whose `Id` is
//!     the pressed control's, wherever it now is in Tab order. **The count is not read.** If no target
//!     has the id (the control went away against its declaration), or more than one has it, nothing is
//!     focused: never the position, which would be the neighbour that moved into the place.
//!   - **Otherwise** (RFC-120): if the count is unchanged, nothing went and focus returns to the same
//!     position; if not, the targets that went are the span the control declared
//!     ([`Control::removes`]), and focus goes to the next target in the same group, or the previous.
//!   - **The pressed control is still there, disabled** (RFC-157 A-1): it did not go away, so this rule does not apply, whatever it
//!     declared. Nothing is focused, and Tab carries on from it (it became Tab's starting point when it was rebuilt, in `Control::diff`,
//!     which is where a control that is disabled lets go of focus: at the rebuild, not at an event). A disabled control reports its
//!     mark with no focus target before it, which is how the tracker reads it.
//!   - **An item of snora's tab bar or side bar, or a header menu's title**
//!     ([`ItemPlace::keep`](crate::ItemPlace::keep)): focus goes to the target that holds the pressed one's
//!     **state**, if it is still that item: the same name, or the same place with every other item
//!     of the bar named as before. A bar's items do not move when the page under them changes, so
//!     the count is not read, and there is no id to double. A state slot is a position, so without
//!     the names a press that reshaped the bar would hand focus to another item.
//! - **A control declares one** (`PressEffect`): it goes, with a span, or it stays, by its id or by
//!   its place. No two can be said of one control.
//! - **The group** is the innermost container that held the control and is still there, and **never
//!   wider than this layer**: `Inert` surveys only its own content. With no target left in the group,
//!   or if the counts do not add up to exactly the declared removal, nothing is focused.
//!
//! If your container is left with no control in it, snora cannot tell that it is still there, and
//! treats it as gone: focus moves to the nearest control in the container around it.
//!
//! **Not covered (a stated limit, RFC-116 L-7):** a removal *elsewhere* in an application's list can
//! still move focus, because nothing says which control went. A control that **replaces itself**
//! (a "Show more" that goes and leaves new items in its place) is not a disclosure; the application
//! focuses the first new item by its id in the same `update`.
//!
//! # Focus that moved (RFC-147)
//!
//! > **Focus that moves without the pointer is scrolled into view.**
//!
//! At each redraw `Inert` reads which widget **state** holds focus in its content: its address, and
//! the serial a `Control`'s state carries, or else the id it registers with. Another one than at the
//! last redraw is a move, whoever made it (Tab, F6, a removal, a cover closing, a menu's arrows, an
//! application's own focus task), and the scrollables around it move by the least distance that
//! shows the control and its ring. The same state is not a move, wherever the rows around it went: a
//! reader who scrolled away is not pulled back.
//!
//! - **A pointer press never scrolls:** what holds focus right after a left or touch press is taken
//!   as seen, and so is where a pointer press of the focused control leaves it.
//! - **A keyboard press** of a control that keeps focus, and one that removed controls, scroll to
//!   where focus is afterwards even if its state is the same one (iced hands a removed row's state
//!   to the row that moves up).
//! - **A cover closing is a move:** what is covered is not read, so what is restored is new.
//!
//! # Focus that stays (RFC-149)
//!
//! > **Focus stays on a control with the same id, wherever it moved.**
//!
//! iced keeps the focus flag in a widget's state, and a state by its place, so rows that arrive above the
//! focused control leave focus on whatever row took the place. `Inert` notes which control was **chosen**
//! (by an operation it sees go through, by a pointer press, or by where a press left focus: `chosen`), and
//! at each redraw, and before an operation or a key that comes after a rebuild, [`follow_id`](Inert::follow_id)
//! puts focus back on the control with that id if it is now elsewhere. Only an id the application gave counts;
//! one that is gone counts as none; two controls with it focus nothing. **Letting go is read from the key**
//! (`escaped`), never from a state's address, which can be reused. **It never scrolls**: what it does is
//! settled, so RFC-147 sees no move. The rules, and what is not followed (twins, and controls with no id), are
//! in [`follow`](crate::follow).
//!
//! # Overlays
//!
//! iced draws overlays above every layer and delivers events to them first. A
//! tooltip or a `pick_list`'s dropdown that was open on the page when a modal
//! opened would therefore stay **above the dim** and keep taking the pointer and
//! the keys. While inert, `Inert` reports **no overlay**; the content's state is
//! untouched, so the overlay returns if it is still open when the layer is
//! uncovered. **The one exception is the overlay of a menu that covers the layer
//! itself** (RFC-124): see [`beneath_menus`](Inert::beneath_menus).
//!
//! **When it runs: on the `RedrawRequested` event,** which the runtime sends
//! before every draw (`iced_winit` loops `update(RedrawRequested)` and then
//! `draw`; `Simulator::snapshot` does the same). `diff` has no layout and no
//! renderer, and `update` has both, so it can run the focus operation on its
//! own content directly. No frame is drawn with the ring under the dim.

use iced::{Element, Length, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Shell, Widget, keyboard, mouse, overlay, renderer, touch, window,
};

use crate::control::{Place, PressEffect};
use crate::list::StateKept;
use crate::{follow, into_view};

/// What `Inert` remembers while its layer is covered.
#[derive(Default)]
struct State {
    /// Has the layer been made inert (and its focus parked) already?
    engaged: bool,
    /// What held focus.
    parked: Option<Parked>,
    /// The cover it was made inert by let the trigger of an open list keep its focus (RFC-164 F-6).
    trigger_kept: bool,
    /// A modal came over a page that an open list covered, while the trigger held focus: its number among the open lists' triggers. The
    /// trigger has focus again when the modal goes and the list's cover is back, and the number says which.
    trigger_let_go: Option<usize>,
    /// A press of the focused control, waiting for the application's rebuild
    /// (RFC-120).
    pending: Option<Pending>,
    /// What the last survey for an open menu found (RFC-124).
    menu: menu_cover::Seen,
    /// Which focus target held focus at the last redraw or pointer press (RFC-147). `None` while
    /// covered.
    focus_seen: Option<into_view::Identity>,
    /// The next redraw shows the focused control even if its state is the one last seen.
    show: bool,
    /// The control the reader or the application chose last (RFC-149): by an operation, a pointer
    /// press, or where a press left focus. `None`: nothing was focused then.
    chosen: Option<follow::Chosen>,
    /// Escape was pressed since focus was last judged: an input that let go did so on purpose.
    escaped: bool,
    /// What the debug warning remembers (RFC-149 R-5).
    #[cfg(debug_assertions)]
    warn: follow::warn::Memory,
}

/// What [`Inert::follow_id`] leaves for RFC-147's scroll.
enum Walked {
    /// Nothing was read: the layer is covered.
    No,
    /// The walk that found what holds focus, and focus was left alone.
    Found(Option<into_view::Focused>),
    /// Focus was moved to the chosen control and settled: there is nothing to scroll to.
    Settled,
}

/// Which target of which row of which [`list`](crate::list) a focus target is: the list's serial, the row's key (as a hash), and
/// the target's number among the row's own targets (RFC-149 part 2, R-8).
type InRow = (u64, u64, usize);

/// The position of the one target that is `row`, or `None` where there is none, or more than one: a key that two rows share (or two
/// keys that hash alike) cannot say which row held focus, so nothing is focused rather than another row.
fn only(rows: &[Option<InRow>], row: InRow) -> Option<usize> {
    let mut found = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| **r == Some(row))
        .map(|(at, _)| at);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// The focus target that held focus when the layer was covered.
#[derive(Clone, Copy)]
struct Parked {
    /// Of a target in a row of a list that keeps state by key: found again by that row, wherever it went, and neither the position
    /// nor the count is read.
    row: Option<InRow>,
    /// Its position among the layer's focus targets, and their count.
    at: usize,
    count: usize,
    /// Of an item that keeps its place ([`crate::ItemPlace::keep`]): it is found by its flagged state
    /// and this, and neither the position nor the count is read.
    place: Option<Place>,
}

/// What `observe` remembers across the application's rebuild.
struct Pending {
    before: Vec<Seen>,
    /// The pressed control's position in `before`.
    at: usize,
    /// What it declared about its press: how many targets go with it, or that focus stays on it.
    effect: PressEffect,
    /// The pressed control's `Id`, which is how a control that keeps focus is found again.
    id: Option<Id>,
    /// The containers that were groups which stay ([`crate::Group`]).
    stays: Vec<usize>,
    /// The press came from the keyboard, so where it leaves focus is to be seen (RFC-147).
    by_key: bool,
}

/// One focus target, the containers it sits in (outermost first), and what the
/// control said about its press.
#[derive(Clone)]
struct Seen {
    focused: bool,
    /// The target carries the flag of a press that is waiting for the rebuild
    /// ([`PressMark::pending`](crate::control::PressMark)): if it is also `focused`, that focus is
    /// **inherited** from the pressed control, because iced keeps a control's state by its place in
    /// the tree and not by its place in Tab order. Only read at the rebuild.
    inherited: bool,
    scopes: Vec<usize>,
    /// The target's `Id`: made afresh each build unless the application chose one, so it
    /// identifies a control across a rebuild only when `keeps_focus` (which always sets it) says so.
    id: Option<Id>,
    acted: bool,
    effect: PressEffect,
}

/// Lists the focus targets in Tab order. A container is numbered by the order
/// `traverse` meets it, so a container that begins before a removal keeps its
/// number across it. Reads and **clears** each control's press mark.
#[derive(Default)]
struct Track {
    seen: Vec<Seen>,
    stack: Vec<usize>,
    next: usize,
    /// The next container opened is a [`crate::Group`], which stays.
    group_next: bool,
    /// The containers that are groups which stay (by their number).
    stays: Vec<usize>,
    /// `true` at the press (`observe`): mark the pressed control's state, and clear the mark on every
    /// other. `false` at the rebuild (`resolve`): read the mark, and clear it.
    marking: bool,
    /// At the rebuild: the pressed control is **still there, disabled** (RFC-157 A-1). It did not go away, so RFC-120's removal
    /// rule does not apply to it.
    pressed_disabled: bool,
}

impl Operation for Track {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if std::mem::take(&mut self.group_next) {
            self.stays.push(self.next);
        }
        self.stack.push(self.next);
        self.next += 1;
        operate(self);
        self.stack.pop();
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.seen.push(Seen {
            focused: state.is_focused(),
            inherited: false,
            scopes: self.stack.clone(),
            id: id.cloned(),
            acted: false,
            effect: PressEffect::default(),
        });
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if state.is::<crate::group::GroupMark>() {
            self.group_next = true;
            return;
        }
        // A disabled control reports its mark with no focus target before it: it belongs to no target, and tells only that a press of
        // it was waiting (RFC-157 A-1).
        if let Some(mark) = state.downcast_mut::<crate::control::PressMark>()
            && mark.disabled
        {
            if !self.marking && (mark.pending || mark.went_disabled) {
                self.pressed_disabled = true;
            }
            mark.pending = false;
            mark.went_disabled = false;
            mark.acted = false;
            return;
        }
        // A control reports its mark right after its focus target.
        if let (Some(mark), Some(last)) = (
            state.downcast_mut::<crate::control::PressMark>(),
            self.seen.last_mut(),
        ) {
            // Disabled and enabled again before the tracker looked: the press was waiting, and the control did not go away.
            if !self.marking && std::mem::take(&mut mark.went_disabled) {
                self.pressed_disabled = true;
            }
            last.acted = mark.acted;
            last.effect = mark.effect;
            if self.marking {
                // The pressed control, and only it, is waiting for the rebuild.
                mark.pending = last.focused && mark.acted;
            } else {
                last.inherited = mark.pending;
                mark.pending = false;
            }
            mark.acted = false;
        }
    }
}

/// A layer that the keyboard cannot reach while `inert` is set.
///
/// **Not for applications:** public because `snora::render` builds it.
pub struct Inert<'a, Message> {
    content: Element<'a, Message>,
    inert: bool,
    /// The cover an open menu in the content puts over it, if this layer has one
    /// (RFC-124): see [`beneath_menus`](Self::beneath_menus).
    menu: Option<menu_cover::Cover<Message>>,
    /// The layer reads from the right (RFC-147).
    right_to_left: bool,
}

impl<'a, Message> Inert<'a, Message> {
    /// `content`, unreachable by the keyboard while `inert` is true.
    pub fn new(content: impl Into<Element<'a, Message>>, inert: bool) -> Self {
        Self {
            content: content.into(),
            inert,
            menu: None,
            right_to_left: false,
        }
    }

    /// The layer reads from the right: a control too wide for its scrollable is shown from its
    /// right-hand end (RFC-147).
    #[must_use]
    pub fn right_to_left(mut self, right_to_left: bool) -> Self {
        self.right_to_left = right_to_left;
        self
    }
}

/// An operation that does not see focus targets.
///
/// The second field is whether a menu's **dropdown** is still offered to it (RFC-123): a layer
/// whose menu cover is on (`true`; the engine passes none under a modal) leaves the menu
/// answerable to the arrows' walk, whose dropdown is an overlay and so is not in this layer's
/// `operate`; any other covered layer (`false`) answers nothing, so the menu is silent under a
/// dialog.
///
/// **The one focus target it lets through** (RFC-164 F-6), where the menu cover is on (`true`): the trigger of an open list, which
/// keeps its focus and its ring. The third field says whether the walk is inside one.
struct Hide<'a>(&'a mut dyn Operation, bool, &'a trigger::Inside);

impl Operation for Hide<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let (reach, inside) = (self.1, self.2);
        self.0.traverse(&mut |inner| {
            let mut hidden = Hide(inner, reach, inside);
            operate(&mut hidden);
        });
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn iced_core::widget::operation::Scrollable,
    ) {
        // RFC-169 R-4: an operation that asks is not given the areas of a covered layer, and is told that they are there.
        // Any other (an application's own `scroll_to`, the scroll that brings a focused control into view) is given them as before.
        let mut ask = crate::tab_keys::HidesCovered(false);
        self.0.custom(None, bounds, &mut ask);
        if ask.0 {
            if !crate::tab_keys::own(id) {
                let ptr = crate::tab_keys::address(state);
                self.0
                    .custom(None, bounds, &mut crate::tab_keys::Covered(ptr));
            }
            return;
        }
        self.0
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    // `focusable` is the one thing not forwarded, **but the trigger of an open list** under the menu cover (RFC-164 F-6). It is
    // said to be one first, so that an operation that must not land on it (F6) can tell.
    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if self.1 && self.2.get() {
            self.0.custom(None, bounds, &mut trigger::CoveredTrigger);
            self.0.focusable(id, bounds, state);
        }
    }

    fn text_input(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn iced_core::widget::operation::TextInput,
    ) {
        self.0.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        self.2.note(state);
        if !self.1 && state.is::<crate::menu_keys::Reach>() {
            return;
        }
        // A covered control gives no starting point (RFC-119). One that is clicked has a focus target to hide it by; **a disabled
        // one has none, so it is hidden here.**
        if state
            .downcast_ref::<crate::sequence::Start>()
            .is_some_and(|start| start.gap)
        {
            return;
        }
        self.0.custom(id, bounds, state);
    }
}

/// Counts the focus targets and finds the focused one; and, of an item that keeps its place,
/// flags its state on the way into a cover and finds the flag on the way out.
#[derive(Default)]
struct Survey {
    seen: usize,
    focused: Option<usize>,
    /// `true` on the way in: flag the focused control if it keeps its place. `false` on the way
    /// out: look for the flag. The flag is cleared on every control either way.
    parking: bool,
    /// The position of the focused (in) or flagged (out) item, and which item it says it is.
    place: Option<(usize, Place)>,
    /// The lists the walk is inside (the innermost last): the list's serial, the key of the row it is in, and how many targets that
    /// row has had so far.
    lists: Vec<(u64, Option<(u64, usize)>)>,
    /// Each target's row, where it is in a list.
    rows: Vec<Option<InRow>>,
}

impl Survey {
    /// The row of the target about to be counted, if it is in a list.
    fn row_of_next(&mut self) -> Option<InRow> {
        let (serial, row) = self.lists.last_mut()?;
        let (hash, number) = row.as_mut()?;
        let found = (*serial, *hash, *number);
        *number += 1;
        Some(found)
    }
}

impl Operation for Survey {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let row = self.row_of_next();
        self.rows.push(row);
        if state.is_focused() && self.focused.is_none() {
            self.focused = Some(self.seen);
        }
        self.seen += 1;
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(kept) = state.downcast_ref::<StateKept>() {
            match kept {
                StateKept::List(serial) => self.lists.push((*serial, None)),
                StateKept::ListEnd => {
                    self.lists.pop();
                }
                StateKept::Row(hash) => {
                    if let Some((_, row)) = self.lists.last_mut() {
                        *row = Some((*hash, 0));
                    }
                }
                StateKept::RowEnd => {
                    if let Some((_, row)) = self.lists.last_mut() {
                        *row = None;
                    }
                }
            }
            return;
        }
        // A control reports its mark right after its focus target.
        let (Some(mark), Some(at)) = (
            state.downcast_mut::<crate::control::PressMark>(),
            self.seen.checked_sub(1),
        ) else {
            return;
        };
        // A disabled control's mark is no target's: it is not the previous one's. On the way out its flag is read by the control (it is
        // where Tab carries on from, RFC-157 A-6), and cleared here.
        if mark.disabled {
            if !self.parking {
                mark.parked = false;
            }
            return;
        }
        let flagged = std::mem::take(&mut mark.parked);
        // **Whichever control has focus is flagged** on the way in (RFC-157 A-6): a control that is disabled while it is covered says so.
        if self.parking && self.focused == Some(at) {
            mark.parked = true;
        }
        let PressEffect::KeepsPlace(item) = mark.effect else {
            return;
        };
        if self.parking {
            if self.focused == Some(at) {
                self.place = Some((at, item));
            }
        } else if flagged {
            self.place = Some((at, item));
        }
    }
}

/// Takes focus from every target (so none is left focused under the dim).
///
/// **A held key press ends with the focus it was held on** (RFC-151 Unit 2), so this clears it, **except** where the
/// tracker takes focus off only to give it straight back to the control the press was made on: `keep_hold`, which
/// the tracker sets only when the state is the pressed control's own (the effect keeps it, or the count is unchanged).
/// What this leaves held on a control that does not get focus back is cleared by the very next operation over it:
/// the [`Refocus`] that follows, as any other.
pub(crate) struct Unfocus {
    pub(crate) keep_hold: bool,
}

impl Unfocus {
    /// Focus goes, and so does the hold.
    pub(crate) fn ending() -> Self {
        Self { keep_hold: false }
    }
}

impl Operation for Unfocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        state.unfocus();
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        // A control reports its mark right after its focus target: this is how it is told that
        // the focus it just lost is on its way back.
        if let Some(mark) = state.downcast_mut::<crate::control::PressMark>() {
            mark.keeps_hold = self.keep_hold;
        }
    }
}

/// Gives focus to the target at one position.
pub(crate) struct Refocus {
    pub(crate) at: usize,
    pub(crate) seen: usize,
}

impl Operation for Refocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.seen == self.at {
            state.focus();
        }
        self.seen += 1;
    }
}

/// The nearest neighbour **in the same group**: the target after the removed
/// span if there is one, else the one before. `None` is "nothing is focused".
///
/// The group is the innermost container of the pressed control that is not
/// wholly inside what went; it is never widened. If its targets do not add up
/// to exactly the declared removal, snora cannot tell what went, and nothing is
/// focused.
fn nearest_in_group(
    before: &[Seen],
    stays: &[usize],
    span: std::ops::Range<usize>,
    after: &[Seen],
) -> Option<usize> {
    let mut scopes = before.get(span.start)?.scopes.clone();
    scopes.reverse();
    for group in scopes {
        let held = |seen: &[Seen]| -> Vec<usize> {
            (0..seen.len())
                .filter(|i| seen[*i].scopes.contains(&group))
                .collect()
        };
        let was = held(before);
        // A container that sat wholly inside what went is not there to look in
        // **unless it is a group that stays** (the breadcrumb bar): that one is
        // still on the page, and with nothing left in it, nothing is focused.
        if was.iter().all(|i| span.contains(i)) && !stays.contains(&group) {
            continue;
        }
        let now = held(after);
        let gone = was.iter().filter(|i| span.contains(i)).count();
        if now.len() + gone != was.len() {
            return None;
        }
        let first = was.iter().filter(|i| **i < span.start).count();
        return if first < now.len() {
            Some(now[first])
        } else if first > 0 {
            Some(now[first - 1])
        } else {
            None
        };
    }
    None
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Inert<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<State>().menu.current = false;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        // Called by path: `scripts/check-literal-sizes.sh` reads a zero-argument
        // call of the accessor's name as a text size.
        Widget::size(self.content.as_widget())
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    /// The content's own node: `Inert` has no box of its own.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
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
        // An operation (a Tab, a focus task) can arrive after the rebuild and
        // before the redraw that would resolve a pending removal, if the key
        // events came in one batch. It must see where focus has gone, not the
        // gap, so the pending removal is resolved first (RFC-120).
        self.refresh_menu(tree, layout, renderer);
        self.resolve(tree, layout, renderer);

        if self.covered(tree) {
            // A layer with a menu cover on (the engine switches it off under a modal) leaves the
            // menu's dropdown reachable to the arrows; one without it answers nothing.
            let inside = trigger::Inside::default();
            let mut hidden = Hide(operation, self.menu.is_some(), &inside);
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut hidden,
            );
        } else {
            // An operation can arrive after the rebuild and before the redraw that follows the
            // chosen control, and a Tab would then start from the wrong control (RFC-149).
            self.follow_before(tree, layout, renderer);
            // Every operation is seen from here, an application's own `focus(id)` included: what
            // it focuses, or takes focus from, is the new choice (RFC-149 R-3).
            let mut touched = false;
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut follow::Watch {
                    inner: operation,
                    touched: &mut touched,
                },
            );
            if touched {
                self.record(tree, layout, renderer);
            }
        }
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
        self.refresh_menu(tree, layout, renderer);
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && !self.covered(tree)
        {
            // A key can arrive after the rebuild and before the redraw (RFC-149).
            self.follow_before(tree, layout, renderer);
            if matches!(key, keyboard::Key::Named(keyboard::key::Named::Escape)) {
                // An input that lets go does it on its own: that is read from the key.
                tree.state.downcast_mut::<State>().escaped = true;
            }
        }
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.sync(tree, layout, renderer);
            self.resolve(tree, layout, renderer);
            let walked = self.follow_id(tree, layout, renderer, true);
            self.follow(tree, layout, renderer, shell, walked);
        }

        // Covered by an open menu: the menu's own overlay was offered the event first
        // (the runtime does that), so what reaches here is outside it.
        if self.answer_menu(tree, event, shell) {
            return;
        }
        // No message of the application's, and the list has one of its own (RFC-164): the press is handed to it.
        if self.press_is_the_lists(tree, event) {
            self.hand_over(tree, layout, renderer);
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                shell,
                viewport,
            );
            shell.capture_event();
            return;
        }

        // A wheel that falls through to a covered layer does nothing (RFC-125 R-2).
        if self.swallow_wheel(tree, event, shell) {
            return;
        }

        // The keyboard does not reach a covered layer, and neither does text
        // input. Window events and redraws do reach it, and so does the pointer,
        // but without a cursor (RFC-125 R-1); a wheel does not (above).
        if self.covered(tree) && matches!(event, Event::Keyboard(_) | Event::InputMethod(_)) {
            // **The trigger of an open list is the one control still reached** (RFC-164 F-6): Enter or Space, and the release of
            // either, go to the content while that trigger holds focus. Nothing else does: not a character, not a shortcut, not a
            // chord (`press::is_press`).
            if self.menu.is_some()
                && trigger_key(event)
                && self.trigger_is_focused(tree, layout, renderer)
            {
                self.content.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    layout,
                    mouse::Cursor::Unavailable,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
            return;
        }

        let cursor = self.cursor_for_content(tree, cursor);

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        // The reader pressed what they could see: focus the press put somewhere is not to be
        // scrolled to (RFC-147).
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && !self.covered(tree)
        {
            self.settle(tree, layout, renderer);
        }

        // Only a press can make a control go away, and only these events
        // publish one: Enter or Space without a chord modifier (not a repeat; `press::is_press`, the
        // control's own predicate), a release, a lift.
        let publishes = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                repeat,
                modifiers,
                ..
            }) => !*repeat && crate::press::is_press(key, *modifiers),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => true,
            _ => false,
        };
        if publishes && !self.covered(tree) {
            self.observe(tree, layout, renderer, matches!(event, Event::Keyboard(_)));
        }
    }

    fn draw(
        &self,
        tree: &tree::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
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
        let cursor = self.cursor_for_content(tree, cursor);
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        // A covered layer has no overlay: it would float above the dim. **Except** the
        // menu that covers it (RFC-124): the cover is its own.
        self.refresh_menu(tree, layout, renderer);
        if self.inert && !self.covered_by_menu(tree) {
            return None;
        }

        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<Message: Clone> Inert<'_, Message> {
    /// After a press: if the **focused** control was the one pressed, remember
    /// the survey (RFC-120). Focus is left alone until the rebuild, so a second
    /// press in the same batch of events still finds its control focused.
    ///
    /// A press of a control that is not focused (a click, which no longer
    /// focuses) is not the focused control going away, and is left alone: that
    /// is the stated limit.
    fn observe(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        by_key: bool,
    ) {
        let mut track = Track {
            marking: true,
            ..Track::default()
        };
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, &mut track);
        let Some(at) = track.seen.iter().position(|s| s.focused && s.acted) else {
            return;
        };
        let effect = track.seen[at].effect;
        let id = track.seen[at].id.clone();
        tree.state.downcast_mut::<State>().pending = Some(Pending {
            before: track.seen,
            at,
            effect,
            id,
            stays: track.stays,
            by_key,
        });
    }

    /// Takes what holds focus now as seen: it is not a move at the next redraw (RFC-147).
    fn settle(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let now = into_view::find(
            None,
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
        );
        let state = tree.state.downcast_mut::<State>();
        state.chosen = now.as_ref().map(follow::Chosen::of);
        state.focus_seen = now.map(|focused| focused.identity);
    }

    /// Takes what holds focus now as the choice (RFC-149), and leaves RFC-147's `focus_seen` alone:
    /// a focus an operation made is still a move to show.
    fn record(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let now = into_view::find(
            None,
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
        );
        tree.state.downcast_mut::<State>().chosen = now.as_ref().map(follow::Chosen::of);
    }

    /// Before an operation or a key: where focus belongs, if a control was chosen by an id.
    fn follow_before(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let state = tree.state.downcast_ref::<State>();
        let by_id = state
            .chosen
            .as_ref()
            .is_some_and(|chosen| chosen.id.is_some());
        // A press that is waiting for its rebuild is resolved first, by the redraw or an operation
        // (RFC-120): where it leaves focus is the choice, and following would pre-empt it.
        if by_id && state.pending.is_none() && !self.covered(tree) {
            let _ = self.follow_id(tree, layout, renderer, false);
        }
    }

    /// Focus stays on the control the reader chose, wherever the rows around it went (RFC-149).
    /// **Never scrolls.** `at_redraw` is the frame's own look, which is also where the debug warning
    /// is made.
    fn follow_id(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        at_redraw: bool,
    ) -> Walked {
        if self.covered(tree) {
            return Walked::No;
        }
        let state = tree.state.downcast_mut::<State>();
        let escaped = std::mem::take(&mut state.escaped);
        let chosen = state.chosen.take();
        let found = into_view::find(
            state.focus_seen.as_ref(),
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
        );
        let judged = follow::judge(chosen.as_ref(), found.as_ref(), escaped, |id| {
            into_view::search(
                id,
                &mut self.content,
                &mut tree.children[0],
                layout,
                renderer,
            )
        });
        match judged.verdict {
            follow::Verdict::Keep => {
                let state = tree.state.downcast_mut::<State>();
                state.chosen = match (chosen, found.as_ref()) {
                    (Some(chosen), Some(found)) if chosen.is(found) => Some(chosen),
                    (_, found) => found.map(follow::Chosen::of),
                };
                #[cfg(debug_assertions)]
                if at_redraw && let Some(found) = found.as_ref() {
                    self.warn(tree, layout, renderer, found, judged.gone);
                }
                #[cfg(not(debug_assertions))]
                let _ = at_redraw;
                Walked::Found(found)
            }
            verdict => {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    &mut Unfocus::ending(),
                );
                if let follow::Verdict::Move(at) = verdict {
                    self.content.as_widget_mut().operate(
                        &mut tree.children[0],
                        layout,
                        renderer,
                        &mut Refocus { at, seen: 0 },
                    );
                }
                tree.state.downcast_mut::<State>().show = false;
                // What it did is the choice now, and it is not a move to show (RFC-147).
                self.settle(tree, layout, renderer);
                Walked::Settled
            }
        }
    }

    /// The warning of RFC-149 R-5: debug builds only.
    #[cfg(debug_assertions)]
    fn warn(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        found: &into_view::Focused,
        unstable: bool,
    ) {
        let mut memory = std::mem::take(&mut tree.state.downcast_mut::<State>().warn);
        if let Some(said) = follow::warn::observe(
            &mut memory,
            found,
            unstable,
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
        ) {
            follow::warn::say(&said);
        }
        tree.state.downcast_mut::<State>().warn = memory;
    }

    /// At a redraw: if focus has moved since the last one, scrolls it into view (RFC-147).
    fn follow(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
        walked: Walked,
    ) {
        // A covered layer is not read, so what is restored when it is uncovered has moved.
        if self.covered(tree) {
            let state = tree.state.downcast_mut::<State>();
            state.focus_seen = None;
            state.show = false;
            return;
        }
        let focused = match walked {
            Walked::Found(found) => found,
            // Focus was put on the chosen control: it is where the reader left it, and not shown.
            Walked::Settled => return,
            Walked::No => into_view::find(
                tree.state.downcast_ref::<State>().focus_seen.as_ref(),
                &mut self.content,
                &mut tree.children[0],
                layout,
                renderer,
            ),
        };
        let state = tree.state.downcast_mut::<State>();
        let moved = std::mem::take(&mut state.show)
            || focused.as_ref().is_some_and(|focused| focused.moved);
        state.focus_seen = focused.as_ref().map(|focused| focused.identity.clone());
        if let Some(focused) = focused.filter(|_| moved)
            && into_view::scroll(
                &focused,
                self.right_to_left,
                &mut self.content,
                &mut tree.children[0],
                layout,
                renderer,
            )
        {
            // What is placed against the scrolled content is placed again.
            shell.request_redraw();
        }
    }

    /// At the redraw after the application's rebuild: where focus goes now
    /// (RFC-120).
    fn resolve(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let Some(pending) = tree.state.downcast_mut::<State>().pending.take() else {
            return;
        };
        if self.covered(tree) {
            return;
        }
        let mut track = Track::default();
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, &mut track);
        let pressed_disabled = track.pressed_disabled;
        let after = track.seen;

        // Focus is either what the pressed control's **state** carried over the rebuild (iced keeps
        // state by place in the tree, so it may now sit on a stranger, at any Tab index: it is
        // recognised by the flag the press left on that state, not by where it is in Tab order),
        // which this replaces, or somewhere else, which only the application can have put there (a
        // focus task, a click into a text input): its choice wins.
        if after.iter().any(|s| s.focused && !s.inherited) {
            return;
        }
        let to = match pending.effect {
            // **The pressed control is still there, disabled** (RFC-157 A-1, Q-3): it did not go away, so nothing is focused, and Tab
            // carries on from it (it became Tab's starting point when it was rebuilt). A declared removal or a declared stay does not
            // matter: the control is the same one.
            _ if pressed_disabled => None,
            // The control declared that it stays (RFC-137): it is found by its id, wherever it
            // now is, and the count is not read. Exactly one target with the id, or nothing: a
            // missing id (the control went after all) or a doubled one is a misuse snora cannot
            // resolve, and "nothing is focused" is the safe answer, never the position.
            PressEffect::KeepsFocus => {
                let mut found = after
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| pending.id.is_some() && s.id == pending.id)
                    .map(|(i, _)| i);
                match (found.next(), found.next()) {
                    (Some(only), None) => Some(only),
                    _ => None,
                }
            }
            // snora's own bar items and menu titles ([`crate::ItemPlace::keep`]): the target that
            // holds the pressed control's state, **if it is still that item**. Neither the count
            // nor an id is read. The names keep focus off whatever took the state over when the
            // bar was reshaped or went.
            PressEffect::KeepsPlace(item) => after.iter().position(|s| {
                s.inherited
                    && matches!(s.effect, PressEffect::KeepsPlace(now) if item.is_still(now))
            }),
            // The count is unchanged: back to where the press was, but only if the pressed control's
            // own state is still at that place in Tab order (the flag says where it went). If a
            // change before it and another after it cancelled out, the place now holds a stranger,
            // and nothing is focused.
            PressEffect::Removes(..) if after.len() == pending.before.len() => after
                .get(pending.at)
                .is_some_and(|s| s.inherited)
                .then_some(pending.at),
            PressEffect::Removes(bef, aft) => pending
                .at
                .checked_sub(bef)
                .and_then(|start| {
                    let end = pending.at + aft + 1;
                    (end <= pending.before.len()).then_some(start..end)
                })
                .and_then(|span| nearest_in_group(&pending.before, &pending.stays, span, &after)),
        };
        // A press from the keyboard shows where it leaves focus even where the state is the same
        // one (RFC-147): a control that keeps focus, and a neighbour that took over the state of
        // what went.
        let show = to.is_some()
            && match pending.effect {
                PressEffect::KeepsFocus => true,
                PressEffect::Removes(..) => after.len() != pending.before.len(),
                PressEffect::KeepsPlace(_) => false,
            };
        // Whatever focus the position inherited goes, then the neighbour gets it.
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout,
            renderer,
            &mut Unfocus {
                // The pressed control's own state stays where it is, so its key is still down on it; a
                // neighbour that took over a removed row's state (the count changed) must show nothing.
                keep_hold: match pending.effect {
                    PressEffect::KeepsFocus | PressEffect::KeepsPlace(_) => true,
                    PressEffect::Removes(..) => after.len() == pending.before.len(),
                },
            },
        );
        if let Some(at) = to {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut Refocus { at, seen: 0 },
            );
        }
        if pending.by_key {
            tree.state.downcast_mut::<State>().show |= show;
            // Where the press left focus is the choice now (RFC-149).
            self.record(tree, layout, renderer);
        } else {
            // A pointer press never scrolls.
            self.settle(tree, layout, renderer);
        }
    }

    /// Brings the content's focus in line with the flag: park it on the way
    /// in, give it back on the way out.
    fn sync(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let inert = self.covered(tree);
        let state = tree.state.downcast_mut::<State>();

        if inert && !state.engaged {
            let mut survey = Survey {
                parking: true,
                ..Survey::default()
            };
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut survey,
            );
            // **Not the trigger of an open list** (RFC-164 F-6): it keeps its focus.
            if self.menu.is_some() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    &mut trigger::UnfocusButTrigger::default(),
                );
            } else {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    &mut Unfocus::ending(),
                );
            }
            let state = tree.state.downcast_mut::<State>();
            state.parked = survey.focused.map(|at| Parked {
                row: survey.rows.get(at).copied().flatten(),
                at,
                count: survey.seen,
                place: survey.place.map(|(_, item)| item),
            });
            state.engaged = true;
            state.trigger_kept = self.menu.is_some();
        } else if inert && state.trigger_kept && self.menu.is_none() {
            // A modal has come over a page that an open list covered already: the trigger lets go too, and remembers that it held focus.
            state.trigger_kept = false;
            let mut look = trigger::TriggerFocused::default();
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut look,
            );
            tree.state.downcast_mut::<State>().trigger_let_go = look.at;
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut Unfocus::ending(),
            );
        } else if inert
            && !state.trigger_kept
            && self.menu.is_some()
            && state.trigger_let_go.is_some()
        {
            // The modal is gone and the list's cover is back: the trigger that held focus when the modal came has it again, unless the
            // application focused something itself meanwhile.
            let at = state.trigger_let_go.take().expect("checked above");
            state.trigger_kept = true;
            let mut survey = Survey::default();
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut survey,
            );
            if survey.focused.is_none() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    &mut trigger::FocusTrigger::new(at),
                );
            }
        } else if !inert && state.engaged {
            let parked = state.parked.take();
            state.engaged = false;
            state.trigger_let_go = None;
            if let Some(Parked {
                row,
                at,
                count,
                place,
            }) = parked
            {
                let mut survey = Survey::default();
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    &mut survey,
                );
                // snora's own bar items and menu titles: the control that holds the
                // flag, if it is still that item. Anything else: the same
                // position, only if the layer still has the same number of focus
                // targets (a position means nothing in a different layer).
                let to = match (place, row) {
                    (Some(item), _) => survey
                        .place
                        .filter(|(_, now)| item.is_still(*now))
                        .map(|(found, _)| found),
                    // In a list that keeps state by key the state IS the row's: found by its row wherever the row went, and
                    // nothing if the row is gone or cannot be told from another (a key that two rows share).
                    (None, Some(row)) => only(&survey.rows, row),
                    (None, None) => (survey.seen == count).then_some(at),
                };
                // And only if the application has not focused something itself.
                if let (Some(at), None) = (to, survey.focused) {
                    self.content.as_widget_mut().operate(
                        &mut tree.children[0],
                        layout,
                        renderer,
                        &mut Refocus { at, seen: 0 },
                    );
                }
            }
        }
    }
}

/// Enter or Space pressed as a press is, or released: what the trigger of an open list is still given under a cover.
fn trigger_key(event: &Event) -> bool {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
            crate::press::is_press(key, *modifiers)
        }
        Event::Keyboard(keyboard::Event::KeyReleased { key, .. }) => {
            crate::press::is_press_key(key)
        }
        _ => false,
    }
}

impl<Message: Clone> Inert<'_, Message> {
    /// Does the trigger of an open list in the content hold focus?
    fn trigger_is_focused(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) -> bool {
        let mut look = trigger::TriggerFocused::default();
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, &mut look);
        look.focused
    }
}

impl<'a, Message: Clone + 'a> From<Inert<'a, Message>> for Element<'a, Message> {
    fn from(inert: Inert<'a, Message>) -> Self {
        Element::new(inert)
    }
}

mod menu_cover;
mod trigger;
pub(crate) use trigger::CoveredTrigger;
#[cfg(test)]
mod tests;
