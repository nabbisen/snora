//! The engine's sheet: how big it is, and what scrolls in it (RFC-144 step 2).
//!
//! **The size.** A sheet's declared size is its size at [`REFERENCE_BODY`] body text; with larger text it grows in proportion,
//! never past the window less one target, which leaves a strip of dim to click. A top or bottom sheet also grows to its content,
//! to the same limit. A declared size is never made smaller.
//!
//! **The scrolling.** Content is first laid out in the sheet as it is, so that a list set to fill the sheet, or a button pushed
//! to its foot, behaves as in any container. Only where a part is given less height than it asks for, and no scroll area of the
//! content's own takes up the shortfall, does the sheet lay the content out at its full height and scroll it. Page Up, Page
//! Down, Home and End scroll it too, where no widget in the sheet took the key and the focused one is not a slider.
//!
//! **Content built from the height it is offered** (iced's `responsive`) cannot be asked how tall it would be: asking offers it a
//! height no window has. It shows itself by another shape, or another height, for another offer; it is then given the sheet's
//! height, as before there was a scroll area, and is not asked again.
//!
//! **Where nothing is cut, the scroll area is not there to the content:** it is given the cursor and the viewport the sheet's
//! layer was given, so that a focus ring or a tooltip at the sheet's edge is drawn past it, as before there was a scroll area.
//!
//! Three widgets, one for each question: the frame (how big, and where), the scroller (the keys), the content (which layout).
//!
//! **A dialog, a side bar and an inline menu scroll in the same way** (RFC-159): [`scrolling_layer`] is the same scroller and the same
//! content, with a scroll area that is as big as its content (up to the room it is given) and no frame of its own.

use std::cell::Cell;
use std::rc::Rc;

use iced::keyboard::{self, Key, key::Named};
use iced::widget::scrollable::{self, Scrollbar};
use iced::{Element, Length, Pixels, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::text::Renderer as _;
use iced_core::widget::operation::{Scrollable, scrollable::AbsoluteOffset};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer, window};

use crate::places::ItemPlace;
use crate::tag::{Tag, TagReport};
use crate::{scrollbar_style, target_floor};

/// The body text a declared sheet size is stated at, in logical pixels: iced's default, and every preset's `body`.
const REFERENCE_BODY: f32 = 16.0;

/// A height no content reaches: "as tall as you ask to be", while staying a number a widget can do arithmetic with.
const UNLIMITED: f32 = 100_000.0;

/// Layout is arithmetic in `f32`: less than this is the same size.
const SLACK: f32 = 0.5;

/// Which side of the window a sheet is against. Built by `snora::render`; not for applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetSide {
    /// Along the top.
    Top,
    /// Along the bottom.
    Bottom,
    /// Down the left side.
    Left,
    /// Down the right side.
    Right,
}

impl SheetSide {
    /// The sheet's declared size is a height.
    fn is_vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// The size the application declared, along the sheet's axis. Built by `snora::render`; not for applications.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetLength {
    /// A share of the window: `sheet` parts of `sheet + spacer`.
    Portions {
        /// The parts left of the window.
        spacer: u16,
        /// The sheet's parts.
        sheet: u16,
    },
    /// Logical pixels.
    Pixels(f32),
}

/// What a sheet's sizes are measured in. Built by `snora::render`; not for applications.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetMeasure {
    /// The body text. `None` is the host's default size.
    pub body: Option<Pixels>,
    /// The smallest target the application asks for.
    pub min_target: f32,
    /// How far outside a control its focus ring is drawn: the room scrolled content keeps around it, so that a ring at an edge
    /// is not clipped.
    pub ring_reach: f32,
}

impl SheetMeasure {
    fn body_of(self, renderer: &iced::Renderer) -> Pixels {
        self.body.unwrap_or_else(|| renderer.default_size())
    }

    pub(crate) fn target(self, renderer: &iced::Renderer) -> f32 {
        target_floor(self.body_of(renderer), self.min_target)
    }
}

/// What the three widgets tell each other during one layout.
#[derive(Default)]
struct Told {
    /// The room the sheet gives its content.
    room: Cell<Size>,
    /// The height the content asks for, where the sheet is too small for it.
    asked: Cell<Option<f32>>,
    /// The content is laid out at its full height, and scrolls.
    scrolls: Cell<bool>,
    /// The cursor and the viewport the sheet's layer was given last.
    cursor: Cell<Option<mouse::Cursor>>,
    viewport: Cell<Option<Rectangle>>,
}

/// A sheet's layer: `content`, drawn on the surface `surface` makes around it, against `side` of the window. Built by
/// `snora::render`; not for applications.
pub fn sheet_layer<'a, Message: 'a>(
    content: Element<'a, Message>,
    surface: impl FnOnce(Element<'a, Message>) -> Element<'a, Message>,
    side: SheetSide,
    length: SheetLength,
    measure: SheetMeasure,
) -> Element<'a, Message> {
    let told = Rc::new(Told::default());
    let fitted = Element::new(Fitted {
        content,
        measure,
        told: Rc::clone(&told),
        as_wide_as_it_asks: false,
    });
    let area = scrollable::Scrollable::with_direction(
        fitted,
        scrollable::Direction::Vertical(Scrollbar::new().spacing(0)),
    )
    .id(iced::widget::Id::new(crate::tab_keys::SURFACE))
    .style(scrollbar_style)
    .width(Length::Fill)
    .height(Length::Fill);
    let scroller = Element::new(Scroller {
        area: area.into(),
        measure,
        told: Rc::clone(&told),
        keys: ScrollKeys::Always,
        keep_in_view: None,
    });
    Element::new(Frame {
        body: surface(scroller),
        side: Some(side),
        length,
        measure,
        told,
    })
}

/// Who answers Page Up, Page Down, Home and End in a scroll area of this crate's (RFC-159).
///
/// **Not for applications:** public because `snora` (the dialog) and `snora-widgets` (the side bar, the inline menu) pass it to
/// [`scrolling_layer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollKeys {
    /// Where no widget in the area took the key: a sheet and a dialog are all there is, while they are up.
    Always,
    /// Only while the focus is inside the area: a side bar is one part of a page, and a key meant for the page is not its.
    WhenFocusInside,
}

/// What does not fit scrolls, and what fits is where it was (RFC-159): `content` on the surface `surface` makes around
/// it, as big as it asks to be up to the room the layer is given, and scrolled where it is more. The layer is **not** a frame: it
/// does not place or size anything; what holds it (a dialog's centering, a rail's container) does.
///
/// **`keep_in_view`** names the control that is shown **when the layer first appears and each time it is another item**, and at no
/// other time: a rebuild that names the same item leaves a layer the reader scrolled where it is. A side bar names its active item.
/// **Which item it is is told by its place** ([`ItemPlace`], as for a pressed item that is found again after a rebuild), not by its
/// index: an item that arrives above it does not make it another item, and every item replaced does, whatever its index.
///
/// **Not for applications:** public because `snora` (the dialog) and `snora-widgets` (the side bar, the inline menu) call it.
pub fn scrolling_layer<'a, Message: 'a>(
    content: Element<'a, Message>,
    surface: impl FnOnce(Element<'a, Message>) -> Element<'a, Message>,
    measure: SheetMeasure,
    keys: ScrollKeys,
    keep_in_view: Option<InView>,
) -> Element<'a, Message> {
    scrolling(content, surface, measure, keys, keep_in_view, None)
}

/// [`scrolling_layer`] for a layer that sits on a surface of its own and not on the theme's page: its scroll bar is drawn by `bar`, and
/// not by [`scrollbar_style`](crate::scrollbar_style), which holds the thumb 3:1 against its track and the theme's page color (RFC-160: a toast, whose fill is
/// its intent's; [`scrollbar_style_on`](crate::scrollbar_style_on) draws a bar for a surface it is given).
///
/// **Not for applications:** public because `snora` (the toast) calls it.
pub fn scrolling_layer_on<'a, Message: 'a>(
    content: Element<'a, Message>,
    surface: impl FnOnce(Element<'a, Message>) -> Element<'a, Message>,
    measure: SheetMeasure,
    keys: ScrollKeys,
    keep_in_view: Option<InView>,
    bar: impl Fn(&Theme, scrollable::Status) -> scrollable::Style + 'a,
) -> Element<'a, Message> {
    scrolling(
        content,
        surface,
        measure,
        keys,
        keep_in_view,
        Some(Box::new(bar)),
    )
}

/// How a scroll area's bar is drawn where it is not the theme's page's.
type Bar<'a> = Box<dyn Fn(&Theme, scrollable::Status) -> scrollable::Style + 'a>;

fn scrolling<'a, Message: 'a>(
    content: Element<'a, Message>,
    surface: impl FnOnce(Element<'a, Message>) -> Element<'a, Message>,
    measure: SheetMeasure,
    keys: ScrollKeys,
    keep_in_view: Option<InView>,
    bar: Option<Bar<'a>>,
) -> Element<'a, Message> {
    let told = Rc::new(Told::default());
    let fitted = Element::new(Fitted {
        content,
        measure,
        told: Rc::clone(&told),
        as_wide_as_it_asks: true,
    });
    let area = scrollable::Scrollable::with_direction(
        fitted,
        scrollable::Direction::Vertical(Scrollbar::new().spacing(0)),
    )
    .id(iced::widget::Id::new(match keys {
        ScrollKeys::Always => crate::tab_keys::SURFACE,
        ScrollKeys::WhenFocusInside => crate::tab_keys::OWN,
    }))
    .style(move |theme: &Theme, status| match &bar {
        Some(bar) => bar(theme, status),
        None => scrollbar_style(theme, status),
    })
    .width(Length::Shrink)
    .height(Length::Shrink);
    let scroller = Element::new(Scroller {
        area: area.into(),
        measure,
        told: Rc::clone(&told),
        keys,
        keep_in_view,
    });
    Element::new(Frame {
        body: surface(scroller),
        side: None,
        length: SheetLength::Pixels(0.0),
        measure,
        told,
    })
}

// ---------------------------------------------------------------------------
// The content: laid out as it is, or at its full height.
// ---------------------------------------------------------------------------

struct Fitted<'a, Message> {
    content: Element<'a, Message>,
    measure: SheetMeasure,
    told: Rc<Told>,
    /// The content scrolls as wide as it asks to be (a dialog's, a rail's), and not as wide as the room (a sheet's).
    as_wide_as_it_asks: bool,
}

/// What has been learnt of the content, kept while the sheet is.
struct Learnt {
    /// It is built from the height it is offered. **Asking again would rebuild it** for a height it is not drawn at, and lose
    /// what its widgets hold, so it is learnt once.
    from_height: bool,
    /// The content this was learnt of.
    of: tree::Tag,
}

impl<Message> Fitted<'_, Message> {
    /// What the content is given: the scroll area's cursor and viewport where it scrolls, the sheet layer's own where not.
    fn seen(&self, cursor: mouse::Cursor, viewport: Rectangle) -> (mouse::Cursor, Rectangle) {
        if self.told.scrolls.get() {
            (cursor, viewport)
        } else {
            (
                self.told.cursor.get().unwrap_or(cursor),
                self.told.viewport.get().unwrap_or(viewport),
            )
        }
    }

    /// The content as tall as it asks to be, where it may take up to `limit`.
    fn natural(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        width: f32,
        limit: f32,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(
            tree,
            renderer,
            &layout::Limits::with_compression(
                Size::ZERO,
                Size::new(width, limit),
                Size::new(false, true),
            ),
        )
    }

    /// The content in a room of this size: what a container gives it.
    fn given(&mut self, tree: &mut Tree, renderer: &iced::Renderer, room: Size) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(tree, renderer, &layout::Limits::new(Size::ZERO, room))
    }

    /// The height the content asks for, if a room of this size would cut part of it.
    fn cut(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        room: Size,
        from_height: &mut bool,
    ) -> Option<f32> {
        if *from_height {
            return None;
        }
        let natural = self.natural(tree, renderer, room.width, UNLIMITED);
        let given = self.given(tree, renderer, room);
        if !same_shape(&given, &natural) {
            *from_height = true;
            return None;
        }
        let wanted = natural.bounds().height;
        if wanted <= room.height + SLACK || !short(&given, &natural, self.measure.target(renderer))
        {
            return None;
        }
        // Offered twice as much, content with a height of its own keeps it.
        let offered_more = self.natural(tree, renderer, room.width, 2.0 * UNLIMITED);
        if (offered_more.bounds().height - wanted).abs() > SLACK {
            *from_height = true;
            return None;
        }
        Some(wanted)
    }
}

/// The same widgets in both layouts, as far as their nodes tell.
fn same_shape(one: &layout::Node, other: &layout::Node) -> bool {
    one.children().len() == other.children().len()
        && one
            .children()
            .iter()
            .zip(other.children())
            .all(|(a, b)| same_shape(a, b))
}

/// Whether some part of `given` has less height than it has in `natural`, and no scroll area takes up the difference.
fn short(given: &layout::Node, natural: &layout::Node, target: f32) -> bool {
    if less(given, natural) && !absorbed(given, natural, target) {
        return true;
    }
    given
        .children()
        .iter()
        .zip(natural.children())
        .any(|(g, n)| short(g, n, target))
}

fn less(given: &layout::Node, natural: &layout::Node) -> bool {
    given.bounds().height + SLACK < natural.bounds().height
}

/// This node's shortfall is a scroll area's: it is one, or a child of it that is short has it absorbed.
///
/// A scroll area shows itself by a single child that is laid out the same either way and is taller than it. One with less than
/// a target of room is not counted: nothing in it can be pressed.
fn absorbed(given: &layout::Node, natural: &layout::Node, target: f32) -> bool {
    let height = given.bounds().height;
    if let ([inner], [whole]) = (given.children(), natural.children())
        && !less(inner, whole)
        && inner.bounds().height > height + SLACK
        && height >= target
    {
        return true;
    }
    given
        .children()
        .iter()
        .zip(natural.children())
        .any(|(g, n)| less(g, n) && absorbed(g, n, target))
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Fitted<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Learnt>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Learnt {
            from_height: false,
            of: self.content.as_widget().tag(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let of = self.content.as_widget().tag();
        let learnt = tree.state.downcast_mut::<Learnt>();
        if learnt.of != of {
            *learnt = Learnt {
                from_height: false,
                of,
            };
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = self.told.room.get();
        let width = limits.max().width;
        let mut from_height = tree.state.downcast_ref::<Learnt>().from_height;
        let learnt = &mut tree.state;
        let tree = &mut tree.children[0];

        // What a taller sheet would need is asked at the sheet's whole width, with no scrollbar beside the content.
        let asked = self.cut(tree, renderer, room, &mut from_height);
        self.told.asked.set(asked);
        let here = Size::new(width, room.height);
        let cut = if width + SLACK < room.width {
            self.cut(tree, renderer, here, &mut from_height)
        } else {
            asked
        };
        learnt.downcast_mut::<Learnt>().from_height = from_height;

        self.told.scrolls.set(cut.is_some());
        let child = if cut.is_none() {
            self.given(tree, renderer, here)
        } else {
            let reach = self.measure.ring_reach;
            self.natural(tree, renderer, (width - 2.0 * reach).max(0.0), UNLIMITED)
                .move_to((reach, reach))
        };
        let size = if cut.is_none() {
            let bounds = child.bounds();
            Size::new(bounds.width, bounds.height)
        } else if self.as_wide_as_it_asks {
            let reach = 2.0 * self.measure.ring_reach;
            Size::new(child.bounds().width + reach, child.bounds().height + reach)
        } else {
            Size::new(width, child.bounds().height + 2.0 * self.measure.ring_reach)
        };
        layout::Node::with_children(size, vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            only(layout),
            renderer,
            operation,
        );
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
        let (cursor, viewport) = self.seen(cursor, *viewport);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            only(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            &viewport,
        );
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
        let (cursor, viewport) = self.seen(cursor, *viewport);
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            only(layout),
            cursor,
            &viewport,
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
        let (cursor, viewport) = self.seen(cursor, *viewport);
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            only(layout),
            cursor,
            &viewport,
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
        let (_, viewport) = self.seen(mouse::Cursor::Unavailable, *viewport);
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            only(layout),
            renderer,
            &viewport,
            translation,
        )
    }
}

/// The one child of a layout these widgets made.
fn only(layout: Layout<'_>) -> Layout<'_> {
    layout
        .children()
        .next()
        .expect("a sheet's widgets lay out one child")
}

// ---------------------------------------------------------------------------
// The scroller: the keys.
// ---------------------------------------------------------------------------

struct Scroller<'a, Message> {
    area: Element<'a, Message>,
    measure: SheetMeasure,
    told: Rc<Told>,
    keys: ScrollKeys,
    keep_in_view: Option<InView>,
}

/// The control a layer keeps in view: **the item** (told by its place, so that the same item is the same item wherever it has gone)
/// and **the tag** its widget gave the control it is now, which finds the control in the tree.
///
/// **Not for applications:** public because `snora-widgets` names its side bar's active item with it.
#[derive(Debug, Clone, Copy)]
pub struct InView {
    tag: Tag,
    place: ItemPlace,
}

impl InView {
    /// The item `place`, whose control is tagged `tag` now.
    #[must_use]
    pub fn new(tag: Tag, place: ItemPlace) -> Self {
        Self { tag, place }
    }
}

/// What the scroller remembers across rebuilds: the item it last brought into view.
#[derive(Debug, Default)]
struct Shown {
    last: Option<ItemPlace>,
}

/// Finds the first scroll area and the control with a tag: the viewport, the content, the offset, and where the control is.
struct Locate {
    want: Tag,
    area: Option<(Rectangle, Vector)>,
    control: Option<Rectangle>,
}

impl Operation for Locate {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if self.area.is_none() {
            self.area = Some((bounds, translation));
        }
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(report) = state.downcast_mut::<TagReport>()
            && report.tag == self.want
        {
            self.control = Some(bounds);
        }
    }
}

/// Scrolls the first scroll area it meets by `delta`.
struct Shift {
    delta: f32,
    met: bool,
}

impl Operation for Shift {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.met {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.met {
            return;
        }
        self.met = true;
        state.scroll_by(
            AbsoluteOffset {
                x: 0.0,
                y: self.delta,
            },
            bounds,
            content_bounds,
        );
    }
}

/// Whether a widget in the area has focus.
struct FocusInside(bool);

impl Operation for FocusInside {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn iced_core::widget::operation::Focusable,
    ) {
        self.0 |= state.is_focused();
    }
}

/// How far a page key moves an area of `height`: the height less `overlap`, which stays on the screen from one page to the next, and never less
/// than half. **One rule for snora's own sheet and for an application's area** (RFC-169), so that a key moves the same distance in both.
pub(crate) fn page_of(height: f32, overlap: f32) -> f32 {
    (height - overlap).max(height / 2.0)
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Motion {
    PageUp,
    PageDown,
    Start,
    End,
}

pub(crate) fn motion(event: &Event) -> Option<Motion> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    if !modifiers.is_empty() {
        return None;
    }
    match key {
        Key::Named(Named::PageUp) => Some(Motion::PageUp),
        Key::Named(Named::PageDown) => Some(Motion::PageDown),
        Key::Named(Named::Home) => Some(Motion::Start),
        Key::Named(Named::End) => Some(Motion::End),
        _ => None,
    }
}

/// Moves the first scroll area it meets, which is the sheet's own, and no area inside it.
pub(crate) struct Move {
    pub(crate) motion: Motion,
    /// Kept on screen from one page to the next.
    pub(crate) overlap: f32,
    pub(crate) met: bool,
    pub(crate) moved: bool,
    /// The area has more to show than it does (RFC-169 R-5): the key is then its own **at its end too**, so that one key never means two
    /// things. An area that fits names no area, and leaves the key to the page.
    pub(crate) scrolls: bool,
}

impl Operation for Move {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.met {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.met {
            return;
        }
        self.met = true;
        let end = (content_bounds.height - bounds.height).max(0.0);
        self.scrolls = end > SLACK;
        let page = page_of(bounds.height, self.overlap);
        let from = translation.y.clamp(0.0, end);
        let to = match self.motion {
            Motion::PageUp => from - page,
            Motion::PageDown => from + page,
            Motion::Start => 0.0,
            Motion::End => end,
        }
        .clamp(0.0, end);
        if (to - from).abs() > SLACK {
            state.scroll_by(
                AbsoluteOffset {
                    x: 0.0,
                    y: to - from,
                },
                bounds,
                content_bounds,
            );
            self.moved = true;
        }
    }
}

impl<Message> Scroller<'_, Message> {
    /// **Shows the control the layer was told to keep in view,** the first time it is laid out and each time that control changes, and
    /// never otherwise: a layer the reader has scrolled stays where it is across rebuilds that name the same control.
    fn bring_into_view(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(InView { tag: want, place }) = self.keep_in_view else {
            tree.state.downcast_mut::<Shown>().last = None;
            return;
        };
        // The same item, wherever it is now: nothing to show (and the place it has now is the one to be compared with next time).
        let shown = tree.state.downcast_mut::<Shown>();
        if shown.last.is_some_and(|was| was.is_still(place)) {
            shown.last = Some(place);
            return;
        }
        shown.last = Some(place);
        let mut find = Locate {
            want,
            area: None,
            control: None,
        };
        self.area
            .as_widget_mut()
            .operate(&mut tree.children[0], only(layout), renderer, &mut find);
        let (Some((view, translation)), Some(control)) = (find.area, find.control) else {
            return;
        };
        let reach = self.measure.ring_reach;
        let (top, bottom) = (
            control.y - translation.y,
            control.y + control.height - translation.y,
        );
        let (near, far) = (view.y + reach, view.y + view.height - reach);
        let delta = if top < near {
            top - near
        } else if bottom > far {
            bottom - far
        } else {
            0.0
        };
        if delta.abs() > SLACK {
            let mut shift = Shift { delta, met: false };
            self.area.as_widget_mut().operate(
                &mut tree.children[0],
                only(layout),
                renderer,
                &mut shift,
            );
            shell.request_redraw();
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Scroller<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Shown::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.area)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.area));
    }

    fn size(&self) -> Size<Length> {
        Widget::size(self.area.as_widget())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.told.room.set(limits.max());
        let child = self
            .area
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let bounds = child.bounds();
        layout::Node::with_children(Size::new(bounds.width, bounds.height), vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.area
            .as_widget_mut()
            .operate(&mut tree.children[0], only(layout), renderer, operation);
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
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.bring_into_view(tree, layout, renderer, shell);
        }
        self.area.as_widget_mut().update(
            &mut tree.children[0],
            event,
            only(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // What the sheet's content took is its own: a field's Home, a slider's Page Up.
        if shell.is_event_captured() {
            return;
        }
        // `TabKeys` answers for a dialog and a sheet, as for every area: it knows which one the reader is in.
        if self.keys == ScrollKeys::Always && crate::tab_keys::answers() {
            return;
        }
        if let Some(motion) = motion(event) {
            if self.keys == ScrollKeys::WhenFocusInside {
                let mut within = FocusInside(false);
                self.area.as_widget_mut().operate(
                    &mut tree.children[0],
                    only(layout),
                    renderer,
                    &mut within,
                );
                if !within.0 {
                    return;
                }
            }
            let mut act = Move {
                motion,
                overlap: self.measure.target(renderer),
                met: false,
                moved: false,
                scrolls: false,
            };
            self.area.as_widget_mut().operate(
                &mut tree.children[0],
                only(layout),
                renderer,
                &mut act,
            );
            // Taken when it moved, and at its end too when there is more to show (R-5): never the application's at one end and its own at the other.
            if act.moved || act.scrolls {
                shell.capture_event();
            }
            if act.moved {
                shell.request_redraw();
            }
        }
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
        self.area.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            only(layout),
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
        self.area.as_widget().mouse_interaction(
            &tree.children[0],
            only(layout),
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
        self.area.as_widget_mut().overlay(
            &mut tree.children[0],
            only(layout),
            renderer,
            viewport,
            translation,
        )
    }
}

// ---------------------------------------------------------------------------
// The frame: how big the sheet is, and where.
// ---------------------------------------------------------------------------

struct Frame<'a, Message> {
    body: Element<'a, Message>,
    /// `None`: no place and no size of its own (RFC-159's layers): it only tells the content what the layer was given.
    side: Option<SheetSide>,
    length: SheetLength,
    measure: SheetMeasure,
    told: Rc<Told>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Frame<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.body)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.body));
    }

    fn size(&self) -> Size<Length> {
        if self.side.is_none() {
            return Widget::size(self.body.as_widget());
        }
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(side) = self.side else {
            // A layer with no place of its own: the body, as big as it asks to be.
            let node = self
                .body
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits);
            let size = layout::Node::size(&node);
            return layout::Node::with_children(size, vec![node]);
        };
        let window = limits.max();
        let vertical = side.is_vertical();
        let axis = if vertical {
            window.height
        } else {
            window.width
        };
        // `spacer` is where a share of the window puts a sheet on the far side: kept, so that a sheet that has not grown is
        // where it always was.
        let (declared, spacer) = match self.length {
            SheetLength::Portions { spacer, sheet } => {
                let total = f32::from(spacer) + f32::from(sheet);
                (
                    axis * f32::from(sheet) / total,
                    Some(axis * f32::from(spacer) / total),
                )
            }
            SheetLength::Pixels(pixels) => (pixels.min(axis).max(0.0), None),
        };
        let text_scale = self.measure.body_of(renderer).0 / REFERENCE_BODY;
        // Growth stops here. The declared size is the least: neither smaller text nor the limit takes from it.
        let limit = axis - self.measure.target(renderer);
        let mut length = declared.max((declared * text_scale).min(limit));

        let body = &mut self.body;
        let tree = &mut tree.children[0];
        let mut lay = |length: f32| {
            let size = if vertical {
                Size::new(window.width, length)
            } else {
                Size::new(length, window.height)
            };
            body.as_widget_mut()
                .layout(tree, renderer, &layout::Limits::new(Size::ZERO, size))
        };
        let mut node = lay(length);
        if vertical && let Some(asked) = self.told.asked.get() {
            let grown = asked.min(limit).max(length);
            if grown > length + SLACK {
                length = grown;
                node = lay(length);
            }
        }

        let far = if length <= declared {
            spacer.unwrap_or(axis - length)
        } else {
            axis - length
        };
        let at = match side {
            SheetSide::Top | SheetSide::Left => (0.0, 0.0),
            SheetSide::Bottom => (0.0, far),
            SheetSide::Right => (far, 0.0),
        };
        layout::Node::with_children(window, vec![node.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.body
            .as_widget_mut()
            .operate(&mut tree.children[0], only(layout), renderer, operation);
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
        self.told.cursor.set(Some(cursor));
        self.told.viewport.set(Some(*viewport));
        self.body.as_widget_mut().update(
            &mut tree.children[0],
            event,
            only(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        self.told.cursor.set(Some(cursor));
        self.told.viewport.set(Some(*viewport));
        self.body.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            only(layout),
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
        self.told.cursor.set(Some(cursor));
        self.told.viewport.set(Some(*viewport));
        self.body.as_widget().mouse_interaction(
            &tree.children[0],
            only(layout),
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
        self.told.viewport.set(Some(*viewport));
        self.body.as_widget_mut().overlay(
            &mut tree.children[0],
            only(layout),
            renderer,
            viewport,
            translation,
        )
    }
}
