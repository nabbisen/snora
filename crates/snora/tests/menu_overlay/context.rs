//! RFC-167: **a control has its context menu**, as a select has its list. A right-click on it, and Shift+F10 or the Menu key with focus
//! in it, ask for the menu; the application answers by giving it; snora places it, whole and in the window, beside the press (beside
//! the content for a key), and closes it by RFC-164's rule.
//!
//! The scenes are run as the runtime runs them: the events go in, every message goes to the application's `update`, and the view is
//! built again (`Run::settle`). Each table row is one input on a fresh scene. **Where a menu is comes from its drawn card** (the last
//! scrollable of the frame), never from a target list, which reads through a cover.

use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::{column, row, scrollable, text};
use iced::{Element, Length, Point, Rectangle, Size};
use iced_runtime::core::window::RedrawRequest;
use iced_runtime::core::{Event, mouse, touch};
use snora::{AppLayout, Closes, Dialog, MenuAction, MenuItem, Sheet, Toast, ToastIntent};
use std::time::{Duration, Instant};

#[cfg(feature = "design")]
use crate::common::crowded::{STEPS, tokens};
use crate::common::removal::{Rig, key_event};

const LTR: snora::LayoutDirection = snora::LayoutDirection::Ltr;
const WINDOW: Size = Size::new(800.0, 600.0);
/// The `menu_id` that every item carries here: **never the row's own id**, so that a menu that published the item's would show.
const ITEMS_MENU_ID: u8 = 99;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    Row(u8),
    Page,
    Typed(String),
    Modal,
    Toast,
    Pick(String),
    Open(bool),
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

type El = Element<'static, Msg>;

/// What a row's content is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Content {
    /// A control for the row and a "…" button that asks for the same menu.
    Row,
    /// Words only.
    Plain,
    /// A control that takes no press.
    Disabled,
    /// Words, and a button beside them.
    Words,
    /// A text input.
    Field,
}

/// Where the rows are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Page,
    Dialog,
    Sheet,
    /// A sheet whose rows are in a scrollable of their own.
    SheetScrolled,
}

#[derive(Clone)]
struct App {
    content: Content,
    place: Place,
    /// `snora::list` (keyed by the row's id), or a plain column.
    keyed: bool,
    /// The design path (`snora::design`), where the `design` feature is on.
    #[cfg_attr(not(feature = "design"), allow(dead_code))]
    design: bool,
    rows: Vec<u8>,
    /// The row whose menu is open.
    open: Option<u8>,
    toast: bool,
    /// A select in the page, and whether it is open.
    select: Option<bool>,
    /// A header's menu, and whether it is open.
    header: Option<bool>,
    /// A dialog of the application's over the page.
    dialog: bool,
    /// The application answers an ask to close, or ignores it.
    closes: bool,
    /// The application answers an ask to open at once, or later (a late answer).
    answers: bool,
    /// What it was told.
    picked: Vec<(u8, u8)>,
    pages: u32,
}

impl App {
    fn new(rows: u8) -> Self {
        Self {
            content: Content::Row,
            place: Place::Page,
            keyed: false,
            design: false,
            rows: (0..rows).collect(),
            open: None,
            toast: false,
            select: None,
            header: None,
            dialog: false,
            closes: true,
            answers: true,
            picked: Vec::new(),
            pages: 0,
        }
    }

    fn update(&mut self, msg: &Msg) {
        match msg {
            Msg::Menu(MenuAction::MenuPressed(id)) => {
                if self.answers {
                    self.open = Some(*id);
                }
            }
            Msg::Menu(MenuAction::MenuCloseRequested(_)) => {
                if self.closes {
                    self.open = None;
                }
            }
            Msg::Menu(MenuAction::MenuItemPressed {
                menu_id,
                menu_item_id,
            }) => {
                self.picked.push((*menu_id, *menu_item_id));
                self.open = None;
            }
            Msg::Open(open) => self.select = self.select.map(|_| *open),
            Msg::Modal => {
                self.dialog = false;
                self.place = Place::Page;
            }
            Msg::Page => self.pages += 1,
            Msg::Row(_) | Msg::Typed(_) | Msg::Toast | Msg::Pick(_) => {}
        }
    }

    fn items() -> Vec<MenuItem<u8, u8>> {
        (0..3)
            .map(|k| MenuItem {
                menu_id: ITEMS_MENU_ID,
                id: k,
                label: format!("item {k}"),
                icon: None,
            })
            .collect()
    }

    fn content_of(&self, id: u8) -> El {
        match self.content {
            Content::Row => row![
                snora::control(text(format!("row {id}")), LTR)
                    .id(format!("row-{id}"))
                    .width(Length::Fill)
                    .on_press(Msg::Row(id)),
                snora::control(text("…"), LTR)
                    .id(format!("more-{id}"))
                    .on_press(Msg::Menu(MenuAction::MenuPressed(id))),
            ]
            .spacing(8)
            .width(Length::Fill)
            .into(),
            Content::Plain => text("only words").width(Length::Fill).height(32).into(),
            Content::Disabled => snora::control(text("disabled"), LTR)
                .id(format!("disabled-{id}"))
                .width(Length::Fill)
                .into(),
            Content::Words => row![
                text("words"),
                snora::control(text("a button"), LTR)
                    .id(format!("button-{id}"))
                    .on_press(Msg::Row(id)),
            ]
            .spacing(8)
            .width(Length::Fill)
            .into(),
            Content::Field => snora::text_input("words", LTR).on_input(Msg::Typed).into(),
        }
    }

    fn area(&self, id: u8) -> El {
        let menu = (self.open == Some(id)).then(Self::items);
        #[cfg(feature = "design")]
        if self.design {
            return snora::design::widget::context_menu(
                tokens(1.0),
                self.content_of(id),
                id,
                menu,
                &ON_MENU,
                LTR,
            );
        }
        snora::widget::context_menu(self.content_of(id), id, menu, &ON_MENU, LTR)
    }

    fn rows(&self) -> El {
        if self.keyed {
            let app = self.clone();
            snora::list(self.rows.clone(), |id| *id, move |id| app.area(id)).into()
        } else {
            let mut rows = column![];
            for id in &self.rows {
                rows = rows.push(self.area(*id));
            }
            rows.into()
        }
    }

    fn view(&self) -> El {
        let page_control: El = snora::control(text("page"), LTR)
            .id("page")
            .on_press(Msg::Page)
            .into();
        let mut layout = match self.place {
            Place::Page => AppLayout::new(column![self.rows(), page_control].into()),
            Place::Dialog => AppLayout::new(page_control).dialog(
                Dialog::new(self.rows()),
                Closes::OutsideOrEscape(Msg::Modal),
            ),
            Place::Sheet => AppLayout::new(page_control).sheet(
                Sheet::new(self.rows())
                    .at(snora::SheetEdge::Bottom)
                    .with_size(snora::SheetSize::Half),
                Closes::OutsideOrEscape(Msg::Modal),
            ),
            Place::SheetScrolled => AppLayout::new(page_control).sheet(
                Sheet::new(scrollable(self.rows()).into())
                    .at(snora::SheetEdge::Bottom)
                    .with_size(snora::SheetSize::Half),
                Closes::OutsideOrEscape(Msg::Modal),
            ),
        };
        if self.toast {
            layout = layout.toasts(vec![toast(6)]);
        }
        if self.dialog {
            layout = layout.dialog(
                Dialog::new(text("a dialog").into()),
                Closes::OutsideOrEscape(Msg::Modal),
            );
        }
        if let Some(open) = self.select {
            // The select sits in the page, beside the rows: a page whose body is the select and the rows.
            let select: El = snora::select(
                vec!["a".to_string(), "b".to_string()],
                None::<&String>,
                Msg::Pick,
                LTR,
            )
            .on_open_change(Msg::Open)
            .opened(open)
            .into();
            layout = AppLayout::new(column![select, self.rows()].into());
            if self.toast {
                layout = layout.toasts(vec![toast(6)]);
            }
        }
        if let Some(open) = self.header {
            let menus = vec![snora::Menu {
                id: 7u8,
                label: "File".into(),
                icon: None,
                items: (0..3u8)
                    .map(|k| MenuItem {
                        menu_id: 7,
                        id: k,
                        label: format!("file {k}"),
                        icon: None,
                    })
                    .collect(),
            }];
            layout = layout.header(snora::widget::app_header(
                "App",
                menus,
                &ON_MENU,
                open.then_some(&7u8),
                None,
                LTR,
            ));
        }
        #[cfg(feature = "design")]
        if self.design {
            return snora::design::render(layout, tokens(1.0));
        }
        snora::render(layout)
    }
}

fn toast(seconds: u64) -> Toast<Msg> {
    Toast::new(1, ToastIntent::Info, "Saved", "Done", Msg::Toast)
        .with_lifetime(snora::ToastLifetime::seconds(seconds))
}

/// The application and its window, as the runtime runs them.
struct Run {
    rig: Option<Rig<Msg>>,
    app: App,
    /// Every message the application was given, in order.
    log: Vec<Msg>,
}

impl Run {
    fn new(app: App) -> Self {
        Self::at(app, Instant::now())
    }

    fn at(app: App, at: Instant) -> Self {
        let mut rig = Rig::at(app.view(), WINDOW, at);
        rig.redraw_at(at);
        Self {
            rig: Some(rig),
            app,
            log: Vec::new(),
        }
    }

    fn rig(&mut self) -> &mut Rig<Msg> {
        self.rig.as_mut().expect("rig")
    }

    /// What the runtime does after one pass of events: every message to `update`, then the view again.
    fn settle(&mut self) -> Vec<Msg> {
        let messages = std::mem::take(&mut self.rig().messages);
        for m in &messages {
            self.app.update(m);
        }
        self.log.extend(messages.iter().cloned());
        let rig = self.rig.take().expect("rig");
        let mut rig = rig.rebuilt(self.app.view());
        rig.redraw();
        self.rig = Some(rig);
        messages
    }

    /// The application changes its state on its own (a timer, a late answer), and the view is built again with no event.
    fn app_does(&mut self, what: impl FnOnce(&mut App)) {
        what(&mut self.app);
        let rig = self.rig.take().expect("rig");
        let mut rig = rig.rebuilt(self.app.view());
        rig.redraw();
        self.rig = Some(rig);
    }

    fn click(&mut self, at: Point) -> Vec<Msg> {
        self.rig().click_at(at);
        self.settle()
    }

    fn right_click(&mut self, at: Point) -> Vec<Msg> {
        self.rig().set_cursor(at);
        self.rig().batch(&[
            Event::Mouse(mouse::Event::CursorMoved { position: at }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
        ]);
        self.settle()
    }

    fn key(&mut self, key: Named, modifiers: Modifiers) -> Vec<Msg> {
        self.rig().batch(&[key_event(key, false, modifiers)]);
        self.settle()
    }

    fn named(&mut self, key: Named) -> Vec<Msg> {
        self.key(key, Modifiers::empty())
    }

    fn touch(&mut self, at: Point) -> Vec<Msg> {
        let id = touch::Finger(1);
        self.rig().set_cursor(at);
        self.rig().asked(Event::Touch(touch::Event::FingerPressed {
            id,
            position: at,
        }));
        self.rig().asked(Event::Touch(touch::Event::FingerLifted {
            id,
            position: at,
        }));
        self.settle()
    }

    /// Where the drawn targets are, in tree order.
    fn targets(&mut self) -> Vec<Rectangle> {
        self.rig().targets().iter().map(|t| t.bounds).collect()
    }

    /// The open menu's card, drawn: the last scrollable of the frame.
    fn card(&mut self) -> Option<Rectangle> {
        self.app.open?;
        self.rig().scrollable_viewports().last().copied()
    }

    /// How many of the menu's three words are drawn whole inside the card, and the card inside the window.
    fn whole(&mut self) -> (usize, bool) {
        let Some(card) = self.card() else {
            return (0, false);
        };
        let words = self
            .rig()
            .text_runs()
            .into_iter()
            .filter(|(s, b)| {
                s.starts_with("item ")
                    && b.y >= card.y - 0.5
                    && b.y + b.height <= card.y + card.height + 0.5
                    && b.x >= card.x - 0.5
                    && b.x + b.width <= card.x + card.width + 0.5
            })
            .count();
        let inside = card.x >= -0.5
            && card.y >= -0.5
            && card.x + card.width <= WINDOW.width + 0.5
            && card.y + card.height <= WINDOW.height + 0.5;
        (words, inside)
    }
}

/// A point on the row that says "row `n`", 500 px in, clear of any card at the row's start (a row is found by what it says, not by its place in a target list).
fn on_row(run: &mut Run, n: u8) -> Point {
    let want = format!("row {n}");
    let runs = run.rig().text_runs();
    let (_, b) = runs
        .iter()
        .find(|(s, _)| *s == want)
        .unwrap_or_else(|| panic!("{want} is not drawn"));
    Point::new(b.x + 500.0, b.y + b.height / 2.0)
}

fn mid(b: Rectangle) -> Point {
    Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
}

fn asked(ms: &[Msg]) -> Vec<u8> {
    ms.iter()
        .filter_map(|m| match m {
            Msg::Menu(MenuAction::MenuPressed(id)) => Some(*id),
            _ => None,
        })
        .collect()
}

fn close_asks(ms: &[Msg]) -> Vec<u8> {
    ms.iter()
        .filter_map(|m| match m {
            Msg::Menu(MenuAction::MenuCloseRequested(id)) => Some(*id),
            _ => None,
        })
        .collect()
}

/// Both paths, for a test that holds on each.
#[cfg(feature = "design")]
fn both_paths() -> [bool; 2] {
    [false, true]
}

/// Without the `design` feature there is the engine path only.
#[cfg(not(feature = "design"))]
fn both_paths() -> [bool; 1] {
    [false]
}

/// The text steps the matrix runs at (the design path is the only one they change).
#[cfg(feature = "design")]
fn steps() -> [f32; 2] {
    [STEPS[0], STEPS[4]]
}

#[cfg(not(feature = "design"))]
fn steps() -> [f32; 1] {
    [1.0]
}

// ---------------------------------------------------------------------------
// Premises: the scenes can see what they report.
// ---------------------------------------------------------------------------

/// A right-click on a row asks, the answer shows a card with three words drawn whole, and a scene with no menu open has none. Without
/// this, "the menu is whole" below could read a card that is not there.
#[test]
fn premise_a_right_click_asks_and_the_card_is_seen() {
    for design in both_paths() {
        let mut app = App::new(3);
        app.design = design;
        let mut run = Run::new(app);
        assert_eq!(run.card(), None, "design {design}: no menu, no card");
        let t = run.targets();
        let ms = run.right_click(mid(t[0]));
        assert_eq!(asked(&ms), vec![0], "design {design}: a right-click asks");
        let (words, inside) = run.whole();
        assert_eq!((words, inside), (3, true), "design {design}: the card");
    }
}

// ---------------------------------------------------------------------------
// R-3: where the menu opens.
// ---------------------------------------------------------------------------

/// **Beside the press for a right-click, beside the content for a key.** The card starts within a few px of the press (one ring's
/// reach), and for a key at the content's start edge.
#[test]
fn a_menu_opens_beside_the_press_and_a_key_opens_it_beside_the_content() {
    for design in both_paths() {
        let mut app = App::new(3);
        app.design = design;
        let mut run = Run::new(app);
        let t = run.targets();
        let row = t[0];
        let press = Point::new(row.x + 250.0, row.y + 8.0);
        run.right_click(press);
        let card = run.card().expect("a card");
        assert!(
            (card.x - press.x).abs() <= 1.0 && card.y > press.y && card.y - press.y < 40.0,
            "design {design}: the card {card:?} is at the press {press:?}"
        );
        // By a key: focus in the content, then the Menu key.
        let mut app = App::new(3);
        app.design = design;
        let mut run = Run::new(app);
        run.rig().focus_at(0);
        let ms = run.named(Named::ContextMenu);
        assert_eq!(asked(&ms), vec![0], "design {design}: the Menu key asks");
        let card = run.card().expect("a card");
        assert!(
            (card.x - row.x).abs() <= 1.0,
            "design {design}: a key opens it at the content's start {card:?} {row:?}"
        );
        // Shift+F10 is the other key.
        let mut app = App::new(3);
        app.design = design;
        let mut run = Run::new(app);
        run.rig().focus_at(0);
        let ms = run.key(Named::F10, Modifiers::SHIFT);
        assert_eq!(asked(&ms), vec![0], "design {design}: Shift+F10 asks");
        let ms = {
            let mut run = Run::new(App::new(3));
            run.rig().focus_at(0);
            run.named(Named::F10)
        };
        assert_eq!(asked(&ms), Vec::<u8>::new(), "F10 alone asks nothing");
    }
}

/// **Whole in the window and chosen by the arrows**, both paths, both directions, at the first and the last text step: a press low
/// and at the end of a window, in the middle, and a key on a row near the bottom. The menu is whole (its three words inside the card,
/// the card inside the window), and Down then Enter chooses the first item with the row's own id.
#[test]
fn the_menu_is_whole_in_the_window_and_the_arrows_choose() {
    let mut cells = 0;
    let mut faults = Vec::new();
    for design in both_paths() {
        for rtl in [false, true] {
            for step in steps() {
                for how in ["press bottom-end", "press middle", "key, a row low down"] {
                    let mut app = App::new(30);
                    app.design = design;
                    let view = move |app: &App| -> El {
                        let body = scrollable(app.rows()).height(Length::Fill);
                        let d = if rtl {
                            snora::LayoutDirection::Rtl
                        } else {
                            LTR
                        };
                        let layout = AppLayout::new(body.into()).direction(d);
                        #[cfg(feature = "design")]
                        if design {
                            return snora::design::render(layout, tokens(step));
                        }
                        let _ = (design, step);
                        snora::render(layout)
                    };
                    let mut rig = Rig::sized(view(&app), WINDOW);
                    rig.redraw();
                    let ms = match how {
                        "press bottom-end" => press(&mut rig, Point::new(780.0, 560.0)),
                        "press middle" => press(&mut rig, Point::new(400.0, 300.0)),
                        _ => {
                            for _ in 0..12 {
                                rig.tab(false);
                            }
                            rig.batch(&[key_event(Named::ContextMenu, false, Modifiers::empty())]);
                            std::mem::take(&mut rig.messages)
                        }
                    };
                    cells += 1;
                    let Some(id) = asked(&ms).first().copied() else {
                        faults.push(format!(
                            "design {design} rtl {rtl} step {step} {how}: nothing asked {ms:?}"
                        ));
                        continue;
                    };
                    app.update(&Msg::Menu(MenuAction::MenuPressed(id)));
                    let mut rig = rig.rebuilt(view(&app));
                    rig.redraw();
                    let mut run = Run {
                        rig: Some(rig),
                        app,
                        log: Vec::new(),
                    };
                    let (words, inside) = run.whole();
                    run.rig().key(Named::ArrowDown);
                    run.rig().enter();
                    let chose = std::mem::take(&mut run.rig().messages);
                    let want = Msg::Menu(MenuAction::MenuItemPressed {
                        menu_id: id,
                        menu_item_id: 0,
                    });
                    if words != 3 || !inside || chose != vec![want] {
                        faults.push(format!(
                            "design {design} rtl {rtl} step {step} {how}: row {id}, words {words}/3, in window {inside}, Down+Enter {chose:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} of {cells} cells:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// A right-click by a rig without a `Run`: the events in, the messages out.
fn press(rig: &mut Rig<Msg>, at: Point) -> Vec<Msg> {
    rig.set_cursor(at);
    rig.batch(&[
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]);
    std::mem::take(&mut rig.messages)
}

/// A box mirrored in its parent: under `Rtl` its left edge is at `lo + hi - x - w` of the `LTR` one (the law `direction_guard.rs` names).
fn assert_mirrored(ltr: Rectangle, rtl: Rectangle, within: Rectangle, what: &str) {
    let want = within.x + (within.x + within.width) - ltr.x - ltr.width;
    assert!(
        (rtl.x - want).abs() <= 0.6
            && (rtl.width - ltr.width).abs() <= 0.6
            && (rtl.y - ltr.y).abs() <= 0.6,
        "{what}: LTR {ltr:?}, RTL {rtl:?}, mirrored x should be {want} in {within:?}"
    );
}

/// **The menu opens at the start edge of its content and is that edge's mirror image under `Rtl`** (beside the content, for a menu that
/// the application opens with no press; a press is a point, and a point has no direction). Both paths.
#[test]
fn a_menu_opens_at_the_start_edge_and_mirrors_under_rtl() {
    for design in both_paths() {
        let mut seen = Vec::new();
        for direction in [LTR, snora::LayoutDirection::Rtl] {
            let row = || -> El {
                snora::control(text("row"), direction)
                    .id("row")
                    .width(200)
                    .on_press(Msg::Row(0))
                    .into()
            };
            // Where the row is, from a page with no menu: an open menu covers it, and a covered control is no target.
            let mut rig = Rig::sized(
                snora::render(AppLayout::new(row()).direction(direction)),
                WINDOW,
            );
            rig.redraw();
            let place = rig.targets()[0].bounds;
            let content = row();
            let menu = Some(App::items());
            let area: El = {
                #[cfg(feature = "design")]
                {
                    if design {
                        snora::design::widget::context_menu(
                            tokens(1.0),
                            content,
                            0u8,
                            menu,
                            &ON_MENU,
                            direction,
                        )
                    } else {
                        snora::widget::context_menu(content, 0u8, menu, &ON_MENU, direction)
                    }
                }
                #[cfg(not(feature = "design"))]
                {
                    let _ = design;
                    snora::widget::context_menu(content, 0u8, menu, &ON_MENU, direction)
                }
            };
            let mut rig = Rig::sized(
                snora::render(AppLayout::new(area).direction(direction)),
                WINDOW,
            );
            rig.redraw();
            let card = rig
                .scrollable_viewports()
                .last()
                .copied()
                .expect("the open menu's card");
            seen.push((place, card));
        }
        // Premise: both are drawn, the content is where it is, and LTR starts at the content's start edge.
        assert!(
            (seen[0].1.x - seen[0].0.x).abs() <= 0.6,
            "design {design}: LTR card at the content's start: {seen:?}"
        );
        assert_mirrored(
            seen[0].1,
            seen[1].1,
            seen[0].0,
            &format!("design {design}: the card"),
        );
    }
}

/// **What is published is the `id` given to `context_menu`** (R-7): the items here all say `menu_id: 99`.
#[test]
fn the_published_menu_id_is_the_one_given_to_context_menu() {
    for design in both_paths() {
        let mut app = App::new(3);
        app.design = design;
        let mut run = Run::new(app);
        let t = run.targets();
        // The second row's menu.
        run.right_click(Point::new(t[2].x + 20.0, t[2].y + 8.0));
        assert_eq!(
            run.app.open,
            Some(1),
            "design {design}: premise: row 1 asked"
        );
        run.rig().key(Named::ArrowDown);
        run.rig().enter();
        let ms = run.settle();
        assert_eq!(
            ms,
            vec![Msg::Menu(MenuAction::MenuItemPressed {
                menu_id: 1,
                menu_item_id: 0
            })],
            "design {design}: the item's own `menu_id` ({ITEMS_MENU_ID}) is not read"
        );
    }
}

// ---------------------------------------------------------------------------
// R-4: a press belongs to one control and to one menu.
// ---------------------------------------------------------------------------

/// The x of a late menu from the row's start, after a right-click 250 px into row 0 and then `between` has happened. **250 is at the
/// old press, 0 is beside the content.** `shown_and_closed`: the menu was shown and then closed (by Escape) before `between`.
fn late_menu_x(
    content: Content,
    between: impl FnOnce(&mut Run, &[Rectangle]),
    shown_and_closed: bool,
) -> f32 {
    let mut app = App::new(1);
    app.content = content;
    app.answers = shown_and_closed;
    let mut run = Run::new(app);
    let t = run.targets();
    let row = t[0];
    let ms = run.right_click(Point::new(row.x + 250.0, row.y + 8.0));
    assert_eq!(asked(&ms), vec![0], "premise: the right-click asks");
    if shown_and_closed {
        // The menu is in the view (settle built it), and Escape closes it.
        assert!(run.card().is_some(), "premise: the menu was shown");
        let ms = run.named(Named::Escape);
        assert_eq!(close_asks(&ms), vec![0], "premise: Escape asked to close");
        assert_eq!(run.app.open, None, "premise: and it closed");
    } else {
        // The application does not answer yet: the press is waiting for a menu that is late.
        assert_eq!(run.app.open, None, "premise: no answer yet");
    }
    between(&mut run, &t);
    // A timer opens the menu: nobody asked.
    run.app_does(|app| {
        app.answers = true;
        app.open = Some(0);
    });
    let card = run.card().expect("the late menu is drawn");
    card.x - row.x
}

/// What each act of the reader does to a press that waits for its late menu (R-4 (a)): an act **on the content** forgets it. Both
/// paths are one widget, so the engine path is enough for the table; the design path is run for the first row.
#[test]
fn an_act_on_the_content_forgets_the_press() {
    type Act = Box<dyn Fn(&mut Run, &[Rectangle])>;
    let acts: Vec<(&str, Content, Act)> = vec![
        (
            "click on the row",
            Content::Row,
            Box::new(|r, t| {
                r.click(mid(t[0]));
            }),
        ),
        (
            "touch tap on the row",
            Content::Row,
            Box::new(|r, t| {
                r.touch(mid(t[0]));
            }),
        ),
        (
            "Enter on the focused row",
            Content::Row,
            Box::new(|r, _| {
                r.rig().focus_at(0);
                r.named(Named::Enter);
            }),
        ),
        (
            "Space on the focused row",
            Content::Row,
            Box::new(|r, _| {
                r.rig().focus_at(0);
                r.named(Named::Space);
            }),
        ),
        (
            "click on the … button",
            Content::Row,
            Box::new(|r, t| {
                r.click(mid(t[1]));
            }),
        ),
        (
            "a drag across the row",
            Content::Row,
            Box::new(|r, t| {
                let a = Point::new(t[0].x + 20.0, t[0].y + 8.0);
                let b = Point::new(t[0].x + 120.0, t[0].y + 8.0);
                r.rig().set_cursor(a);
                r.rig().batch(&[
                    Event::Mouse(mouse::Event::CursorMoved { position: a }),
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    Event::Mouse(mouse::Event::CursorMoved { position: b }),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ]);
                r.settle();
            }),
        ),
        (
            "ArrowRight in the focused text field",
            Content::Field,
            Box::new(|r, _| {
                r.rig().focus_at(0);
                r.named(Named::ArrowRight);
            }),
        ),
    ];
    // The premise: with no act, the press is still there, and the probe sees it. (A probe that always said 0 would pass below.)
    for content in [Content::Row, Content::Field] {
        let kept = late_menu_x(content, |_, _| {}, false);
        assert!(
            (kept - 250.0).abs() <= 1.5,
            "{content:?}: with no act the late menu is at the press: {kept}"
        );
    }
    let mut faults = Vec::new();
    for (name, content, act) in acts {
        let at = late_menu_x(content, |r, t| act(r, t), false);
        if at.abs() > 1.5 {
            faults.push(format!(
                "{name}: the late menu is {at} px from the row's start"
            ));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// **A wheel, a pointer move, an act elsewhere and a late answer keep the press** (R-4): the late menu is still at the press.
#[test]
fn a_wheel_a_pointer_move_a_press_elsewhere_and_a_late_answer_keep_the_press() {
    type Between = Box<dyn Fn(&mut Run, &[Rectangle])>;
    let keeps: Vec<(&str, Between)> = vec![
        ("a late answer: nothing between", Box::new(|_, _| {})),
        (
            "a pointer move over the row",
            Box::new(|r, t| r.rig().point_at(Some(mid(t[0])))),
        ),
        (
            "a wheel over the row",
            Box::new(|r, t| {
                let _ = r.rig().wheel(mid(t[0]), 3);
            }),
        ),
        (
            "a click on the page's own control, elsewhere",
            Box::new(|r, _| {
                let page = r.targets().last().copied().expect("a page control");
                r.click(mid(page));
            }),
        ),
    ];
    for (name, between) in keeps {
        let at = late_menu_x(Content::Row, |r, t| between(r, t), false);
        assert!(
            (at - 250.0).abs() <= 1.5,
            "{name}: the press was kept, the late menu is at {at}"
        );
    }
}

/// **A press ends with the menu it asked for** (R-4 (b)): the menu was shown and closed; a menu that a timer opens later is beside the
/// content, not at the old press.
#[test]
fn a_press_is_forgotten_when_the_menu_it_asked_for_has_closed() {
    let at = late_menu_x(Content::Row, |_, _| {}, true);
    assert!(
        at.abs() <= 1.5,
        "shown and closed, then a timer: the menu is at {at}, not at the press"
    );
    // The same menu, chosen instead of closed: an item ends the press too.
    let mut run = Run::new(App::new(1));
    let t = run.targets();
    run.right_click(Point::new(t[0].x + 250.0, t[0].y + 8.0));
    run.rig().key(Named::ArrowDown);
    run.rig().enter();
    run.settle();
    assert_eq!(run.app.open, None, "premise: an item closed it");
    run.app_does(|app| app.open = Some(0));
    let card = run.card().expect("the late menu");
    assert!(
        (card.x - t[0].x).abs() <= 1.5,
        "chosen, then a timer: the menu is at {} from the row's start",
        card.x - t[0].x
    );
}

/// **A press is not used for a key** (R-4, by key): a right-click whose menu was never shown, then the Menu key on the focused row,
/// opens the menu beside the row.
#[test]
fn a_key_after_a_right_click_opens_the_menu_beside_the_row() {
    let mut app = App::new(1);
    app.answers = false;
    let mut run = Run::new(app);
    let t = run.targets();
    run.right_click(Point::new(t[0].x + 250.0, t[0].y + 8.0));
    run.app_does(|app| app.answers = true);
    run.rig().focus_at(0);
    let ms = run.named(Named::ContextMenu);
    assert_eq!(asked(&ms), vec![0], "premise: the key asks");
    let card = run.card().expect("a card");
    assert!(
        (card.x - t[0].x).abs() <= 1.5,
        "the key's menu is at {} from the row's start",
        card.x - t[0].x
    );
}

/// **A press belongs to one content** (R-4 (c)): a row that is removed or moved between the press and the menu does not give its press
/// to another row, in a plain column and in `snora::list`. Row 3 is right-clicked 250 px in; then the rows change; then a timer
/// opens the menu of the row named. 250 is at the old press.
#[test]
fn a_press_is_not_given_to_another_row() {
    // (what changed, the rows after it, the row whose menu the timer opens, whether that row is the one that was right-clicked)
    let cases: [(&str, Vec<u8>, u8); 4] = [
        (
            "row 3 removed, row 4's menu (never asked)",
            vec![0, 1, 2, 4, 5],
            4,
        ),
        (
            "row 1 removed, row 5's menu (never asked)",
            vec![0, 2, 3, 4, 5],
            5,
        ),
        (
            "rows 3 and 4 swapped, row 4's menu (never asked)",
            vec![0, 1, 2, 4, 3, 5],
            4,
        ),
        (
            "rows 3 and 4 swapped, row 3's menu",
            vec![0, 1, 2, 4, 3, 5],
            3,
        ),
    ];
    for keyed in [false, true] {
        let kind = if keyed { "snora::list" } else { "plain column" };
        for (what, rows_after, opens) in &cases {
            let mut app = App::new(6);
            app.keyed = keyed;
            app.answers = false;
            let mut run = Run::new(app);
            let t = run.targets();
            // Each row has two targets: the row's control, and its "…".
            let row3 = t[2 * 3];
            let ms = run.right_click(Point::new(row3.x + 250.0, row3.y + 8.0));
            assert_eq!(asked(&ms), vec![3], "{kind}: premise: row 3 asked");
            assert_eq!(run.app.open, None, "premise: no answer yet");
            run.app_does(|app| app.rows = rows_after.clone());
            run.app_does(|app| {
                app.answers = true;
                app.open = Some(*opens);
            });
            let card = run.card().expect("the late menu");
            // Every row starts where row 0 did (the open menu covers them now, and a covered control is no target).
            let x = card.x - t[0].x;
            // The only row that may keep the press is row 3 itself, and only where its state follows it (a keyed list).
            let may_keep = *opens == 3 && keyed;
            if may_keep {
                assert!(
                    (x - 250.0).abs() <= 1.5,
                    "{kind}, {what}: the row that was right-clicked keeps its press, and the menu is at {x}"
                );
            } else {
                assert!(
                    x.abs() <= 1.5,
                    "{kind}, {what}: a row that was never asked got a press: the menu is at {x} from the row's start"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// R-5: the pointer can ask only where the keyboard can.
// ---------------------------------------------------------------------------

/// A right-click asks where something in the content can take focus, and only there; the keys ask where focus is in it.
#[test]
fn the_pointer_asks_only_where_the_keyboard_can() {
    let table: [(Content, bool); 5] = [
        (Content::Row, true),
        (Content::Words, true),
        (Content::Field, true),
        (Content::Plain, false),
        (Content::Disabled, false),
    ];
    for (content, asks) in table {
        let mut app = App::new(1);
        app.content = content;
        let mut run = Run::new(app);
        let page = run.targets().len();
        // A right-click inside the content, at the same point for every kind (the row is the first thing in the page).
        let ms = run.right_click(Point::new(110.0, 10.0));
        let pointer = asked(&ms);
        // Tab to the first target after the page's control, then the Menu key.
        let mut run = Run::new({
            let mut app = App::new(1);
            app.content = content;
            app
        });
        run.rig().tab(false);
        let ms = run.named(Named::ContextMenu);
        let key = asked(&ms);
        assert_eq!(
            (pointer.len() == 1, key.len() == 1),
            (asks, asks),
            "{content:?} ({page} targets): a right-click asked {pointer:?}, the Menu key {key:?}"
        );
    }
}

/// The premise of the table: a right-click does ask for content with a control, **at the same point** the plain text is right-clicked.
#[test]
fn premise_the_point_of_the_table_lands_on_a_row() {
    let mut run = Run::new({
        let mut app = App::new(1);
        app.content = Content::Words;
        app
    });
    let ms = run.right_click(Point::new(110.0, 10.0));
    assert_eq!(asked(&ms), vec![0]);
}

// ---------------------------------------------------------------------------
// Closing: RFC-164's rule.
// ---------------------------------------------------------------------------

/// Escape and a press outside ask for the menu alone, on the page, in a dialog, in a sheet and in a scrolled sheet.
#[test]
fn escape_and_a_press_outside_ask_for_the_menu_alone() {
    for place in [
        Place::Page,
        Place::Dialog,
        Place::Sheet,
        Place::SheetScrolled,
    ] {
        for design in both_paths() {
            let build = || {
                let mut app = App::new(3);
                app.place = place;
                app.design = design;
                app
            };
            let at = |run: &mut Run| {
                // The first row's control, wherever the place puts it.
                let t = run.targets();
                let row = t
                    .iter()
                    .find(|b| b.width > 100.0)
                    .copied()
                    .expect("a row's control");
                Point::new(row.x + 30.0, row.y + 8.0)
            };
            // Escape.
            let mut run = Run::new(build());
            let p = at(&mut run);
            let ms = run.right_click(p);
            assert_eq!(
                asked(&ms),
                vec![0],
                "{place:?} design {design}: premise: asked"
            );
            let ms = run.named(Named::Escape);
            assert_eq!(
                ms,
                vec![Msg::Menu(MenuAction::MenuCloseRequested(0))],
                "{place:?} design {design}: Escape asks for the menu alone"
            );
            // A press outside: on the page's own corner, away from every row and the card.
            let mut run = Run::new(build());
            let p = at(&mut run);
            run.right_click(p);
            let outside = match place {
                Place::Page => Point::new(400.0, 590.0),
                Place::Dialog => Point::new(5.0, 590.0),
                Place::Sheet | Place::SheetScrolled => Point::new(400.0, 20.0),
            };
            let ms = run.click(outside);
            assert_eq!(
                close_asks(&ms),
                vec![0],
                "{place:?} design {design}: a press outside asks to close: {ms:?}"
            );
            assert!(
                !ms.contains(&Msg::Modal) && !ms.contains(&Msg::Page),
                "{place:?} design {design}: nothing else: {ms:?}"
            );
        }
    }
}

/// The application that hears the ask and ignores it keeps the menu, and a second Escape asks again (RFC-164's rule, here).
#[test]
fn an_ignored_ask_keeps_the_menu_and_escape_asks_again() {
    let mut app = App::new(2);
    app.closes = false;
    let mut run = Run::new(app);
    let t = run.targets();
    run.right_click(Point::new(t[0].x + 30.0, t[0].y + 8.0));
    for n in 1..=2 {
        let ms = run.named(Named::Escape);
        assert_eq!(close_asks(&ms), vec![0], "Escape {n} asks");
        assert!(run.card().is_some(), "Escape {n}: the menu is still there");
    }
}

/// With another list open, the first right-click closes it and opens nothing; the second opens the menu (R-10). A header's menu, a
/// select, and another context menu.
#[test]
fn the_first_right_click_closes_an_open_list_and_the_second_opens() {
    // A header's menu open.
    let mut app = App::new(4);
    app.header = Some(true);
    let mut run = Run::new(app);
    let p = on_row(&mut run, 2);
    let first = run.right_click(p);
    assert!(
        first.contains(&Msg::Menu(MenuAction::MenuCloseRequested(7))) && asked(&first).is_empty(),
        "a header's menu open: the first right-click only closes it: {first:?}"
    );
    run.app_does(|app| app.header = Some(false));
    let second = run.right_click(p);
    assert_eq!(asked(&second).len(), 1, "then it opens: {second:?}");
    // Another context menu open.
    let mut run = Run::new(App::new(4));
    let p0 = on_row(&mut run, 0);
    run.right_click(p0);
    assert_eq!(run.app.open, Some(0), "premise: row 0's menu is open");
    // Row 3 is under row 0's card at the same x: press it 300 px to the start instead.
    let p3 = on_row(&mut run, 3);
    let p3 = Point::new(p3.x - 300.0, p3.y);
    let first = run.right_click(p3);
    assert_eq!(
        (close_asks(&first), asked(&first)),
        (vec![0], vec![]),
        "another menu open: the first right-click only closes it: {first:?}"
    );
    let second = run.right_click(p3);
    assert_eq!(
        asked(&second),
        vec![3],
        "then the second opens row 3: {second:?}"
    );
}

/// **One area in another:** each asks for itself.
#[test]
fn an_area_in_an_area_asks_for_itself() {
    let inner = |id: u8| -> El {
        snora::widget::context_menu(
            snora::control(text("inner"), LTR)
                .id("inner")
                .width(120)
                .on_press(Msg::Row(id)),
            id,
            None,
            &ON_MENU,
            LTR,
        )
    };
    let outer: El = snora::widget::context_menu(
        row![
            snora::control(text("outer"), LTR)
                .id("outer")
                .width(200)
                .on_press(Msg::Row(1)),
            inner(2)
        ]
        .spacing(8),
        1u8,
        None,
        &ON_MENU,
        LTR,
    );
    let mut rig = Rig::new(snora::render(AppLayout::new(outer)));
    rig.redraw();
    let t = rig.targets();
    let (outer_b, inner_b) = (t[0].bounds, t[1].bounds);
    assert!(
        inner_b.x > outer_b.x + 100.0,
        "premise: two controls side by side"
    );
    let on_inner = press(&mut rig, mid(inner_b));
    let on_outer = press(&mut rig, mid(outer_b));
    assert_eq!(
        (asked(&on_inner), asked(&on_outer)),
        (vec![2], vec![1]),
        "the inner asks for itself: and the outer does not, on the inner's control"
    );
}

// ---------------------------------------------------------------------------
// The page beneath, and what stands above the menu.
// ---------------------------------------------------------------------------

/// The frame as it is, and with the pointer moved over the page's row, and a press on a page control: **with the menu open nothing on
/// the page answers** (read from frames, not targets).
#[test]
fn the_page_beneath_an_open_menu_is_covered_by_frames() {
    let mut run = Run::new(App::new(3));
    let t = run.targets();
    let page = t.last().copied().expect("the page's own control");
    // The press is far from the page's control, so the card is not over it.
    run.right_click(Point::new(t[0].x + 600.0, t[0].y + 8.0));
    assert!(run.card().is_some(), "premise: the menu is open");
    // A pointer over the page's own control: a hover draws; under a cover it must not. The probe's positive is the same move with no
    // menu open, below.
    run.rig().point_at(None);
    run.rig().redraw();
    let open_rest = run.rig().frame();
    run.rig().point_at(Some(mid(page)));
    run.rig().redraw();
    let open_over = run.rig().frame();
    assert_eq!(
        open_rest, open_over,
        "the hover reached the page under the menu"
    );
    let mut clear = Run::new(App::new(3));
    clear.rig().point_at(None);
    clear.rig().redraw();
    let rest = clear.rig().frame();
    clear.rig().point_at(Some(mid(page)));
    clear.rig().redraw();
    let hovered = clear.rig().frame();
    assert_ne!(
        rest, hovered,
        "premise: a hover over the page's control changes the frame"
    );
    // A press on it does not reach it: the menu is closed, and the page is pressed by nothing.
    let ms = run.click(mid(page));
    assert!(!ms.contains(&Msg::Page), "a press reached the page: {ms:?}");
    assert_eq!(
        close_asks(&ms),
        vec![0],
        "the press asked to close the menu: {ms:?}"
    );
}

/// Under a toast: the toast's own control is still its own, and its countdown goes on, as it does over a select's list.
#[test]
fn a_toast_above_an_open_menu_is_its_own_and_its_countdown_goes_on() {
    let clock = Instant::now() + Duration::from_secs(3600);
    let at = |millis: u64| clock + Duration::from_millis(millis);
    let mut app = App::new(3);
    app.toast = true;
    let mut run = Run::at(app, at(0));
    let t = run.targets();
    run.right_click(Point::new(t[0].x + 20.0, t[0].y + 8.0));
    assert!(
        run.card().is_some(),
        "premise: the menu is open under the toast"
    );
    // The wake-up is asked for at the toast's deadline, on an update the page does not take.
    let request = run.rig().redraw_at(at(100));
    assert_eq!(
        request,
        RedrawRequest::At(at(6_000)),
        "the countdown goes on under an open menu"
    );
    // The premise of that: with no toast the same scene asks for nothing.
    let mut bare = Run::at(App::new(3), at(0));
    let bt = bare.targets();
    bare.right_click(Point::new(bt[0].x + 20.0, bt[0].y + 8.0));
    assert_eq!(
        bare.rig().redraw_at(at(100)),
        RedrawRequest::Wait,
        "premise: no toast, no wake-up"
    );
    // At its time it is dismissed, once.
    run.rig().redraw_at(at(6_000));
    assert!(
        run.rig().messages.contains(&Msg::Toast),
        "the toast's time came and it was dismissed"
    );
}

/// **F6 does nothing under an open menu**, as under an open select's list (RFC-164).
#[test]
fn f6_does_nothing_under_an_open_menu() {
    let mut run = Run::new(App::new(3));
    run.rig().focus_at(0);
    run.named(Named::ContextMenu);
    assert!(run.card().is_some(), "premise: the menu is open");
    let before = run.rig().focused();
    let cycle =
        snora::keyboard::cycle_zones(iced::keyboard::Key::Named(Named::F6), Modifiers::empty())
            .expect("F6 is a zone key");
    let _ = run.rig().task::<Msg>(snora::keyboard::focus_zone(cycle));
    assert_eq!(
        run.rig().focused(),
        before,
        "F6 moved focus under an open menu"
    );
}

/// A select open in the same window: a right-click on a row while its list is open only closes the list.
#[test]
fn a_select_open_in_the_same_window_is_closed_first() {
    let mut app = App::new(3);
    app.select = Some(true);
    let mut run = Run::new(app);
    let p = on_row(&mut run, 1);
    let ms = run.right_click(p);
    assert!(
        ms.contains(&Msg::Open(false)) && asked(&ms).is_empty(),
        "the first right-click only closes the select's list: {ms:?}"
    );
}

/// A menu of an area whose `id` is given to another place in the tree is closed by the application, not by snora: the widget keeps
/// only a press, never the open state. The open state is the application's `Option`: a view with `None` has no card.
#[test]
fn the_open_state_is_said_once() {
    let mut run = Run::new(App::new(2));
    let t = run.targets();
    run.right_click(Point::new(t[0].x + 20.0, t[0].y + 8.0));
    assert!(run.card().is_some(), "premise: open");
    run.app_does(|app| app.open = None);
    assert!(
        run.rig().scrollable_viewports().is_empty(),
        "the view with no menu has no card"
    );
}

// ---------------------------------------------------------------------------
// R-4 in a page with more in it, and the keys as they are named (the review, 2027-01-02).
// ---------------------------------------------------------------------------

/// A text field above, and 40 rows in a scrollable beneath it: row `open`'s menu is given.
fn field_and_scrolled_rows(open: Option<u8>) -> El {
    let app = App::new(40);
    let rows = (0..40u8).fold(column![], |rows, id| {
        rows.push(snora::widget::context_menu(
            app.content_of(id),
            id,
            (open == Some(id)).then(App::items),
            &ON_MENU,
            LTR,
        ))
    });
    let field = snora::text_input("words", LTR).on_input(Msg::Typed);
    snora::render(AppLayout::new(column![field, scrollable(rows)].into()))
}

/// Scrolls the rows, right-clicks one 250 px in, does `between`, and gives that row's menu late: how far its card is from the row's start.
fn late_menu_in_scrolled_rows(between: impl FnOnce(&mut Rig<Msg>, Point)) -> f32 {
    let mut rig = Rig::new(field_and_scrolled_rows(None));
    rig.redraw();
    let _ = rig.wheel(Point::new(300.0, 300.0), 8);
    rig.redraw();
    let at = Point::new(250.0, 300.0);
    rig.set_cursor(at);
    rig.batch(&[
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]);
    let ids = asked(&rig.messages);
    assert_eq!(ids.len(), 1, "premise: one row was asked for");
    assert!(
        ids[0] >= 15,
        "premise: the rows were scrolled: row {}",
        ids[0]
    );
    between(&mut rig, at);
    let mut rig = rig.rebuilt(field_and_scrolled_rows(Some(ids[0])));
    rig.redraw();
    let card = rig.scrollable_viewports().last().copied().expect("a card");
    card.x
}

/// **In a scrolled list a touch on the row forgets the press, as it does at the top** (R-4 (a)): a finger's position is the window's,
/// and a row's place is the scrolled content's, so the two are compared through the cursor.
#[test]
fn a_touch_on_a_scrolled_row_forgets_the_press() {
    let kept = late_menu_in_scrolled_rows(|_, _| {});
    assert!(
        (kept - 250.0).abs() <= 1.5,
        "premise: with no act the late menu is at the press: {kept}"
    );
    let at = late_menu_in_scrolled_rows(|rig, position| {
        let id = touch::Finger(1);
        rig.batch(&[
            Event::Touch(touch::Event::FingerPressed { id, position }),
            Event::Touch(touch::Event::FingerLifted { id, position }),
        ]);
    });
    assert!(
        at.abs() <= 1.5,
        "after a touch on the row the menu is at {at}"
    );
}

/// **A key that a control elsewhere takes keeps the press** (R-4), whichever of the two comes first in the page: here a field above
/// the rows.
#[test]
fn a_key_taken_by_a_field_above_keeps_the_press() {
    let at = late_menu_in_scrolled_rows(|rig, _| {
        rig.focus_at(0);
        let status = rig.named(Named::ArrowRight, false);
        assert_eq!(
            status,
            iced_runtime::core::event::Status::Captured,
            "premise: the field takes the key"
        );
    });
    assert!(
        (at - 250.0).abs() <= 1.5,
        "typing in a field elsewhere moved the late menu to {at}"
    );
}

/// **The two keys are Shift+F10 and the Menu key, and no other chord is taken from the application.**
#[test]
fn a_chord_that_is_not_shift_f10_is_left_to_the_application() {
    let cases = [
        (Named::F10, Modifiers::SHIFT, true),
        (Named::ContextMenu, Modifiers::empty(), true),
        (Named::F10, Modifiers::empty(), false),
        (Named::F10, Modifiers::SHIFT | Modifiers::CTRL, false),
        (Named::F10, Modifiers::SHIFT | Modifiers::ALT, false),
        (Named::F10, Modifiers::SHIFT | Modifiers::LOGO, false),
        (Named::ContextMenu, Modifiers::CTRL, false),
        (Named::ContextMenu, Modifiers::ALT, false),
        (Named::ContextMenu, Modifiers::LOGO, false),
    ];
    for (key, modifiers, asks) in cases {
        let mut run = Run::new(App::new(1));
        run.rig().focus_at(0);
        let ms = run.key(key, modifiers);
        assert_eq!(
            asked(&ms).len(),
            usize::from(asks),
            "{key:?} with {modifiers:?}"
        );
    }
}

/// **Beneath its open menu a control cannot be pressed from the keyboard, as it cannot by the pointer** (law 8): Enter and Space after
/// Shift+F10 press nothing, Tab goes round the menu's items and never to the content, the first ↓ is the first item, and the control
/// that asked has focus again when the menu closes.
#[test]
fn what_has_a_menu_is_covered_by_it_and_has_its_focus_back() {
    for (name, at) in [("the row", 0usize), ("the … button", 1)] {
        let mut run = Run::new(App::new(3));
        run.rig().focus_at(at);
        let closed = run.targets();
        run.key(Named::F10, Modifiers::SHIFT);
        assert_eq!(run.app.open, Some(0), "premise: {name}: the menu is open");
        for key in [Named::Enter, Named::Space] {
            assert_eq!(run.named(key), vec![], "{name}: {key:?} beneath the menu");
        }
        assert_eq!(
            run.targets().len(),
            3,
            "{name}: Tab reaches the three items"
        );
        // ↓ and Enter choose the first item, and focus is where it was.
        run.named(Named::ArrowDown);
        run.named(Named::Enter);
        assert_eq!(run.app.picked, vec![(0, 0)], "{name}: the first item");
        let now = run.rig().targets().into_iter().find(|t| t.focused);
        assert_eq!(
            now.map(|t| t.bounds),
            Some(closed[at]),
            "{name}: after an item"
        );
        // And by Escape.
        run.key(Named::F10, Modifiers::SHIFT);
        run.named(Named::Escape);
        assert_eq!(run.app.open, None, "premise: {name}: closed");
        let now = run.rig().targets().into_iter().find(|t| t.focused);
        assert_eq!(
            now.map(|t| t.bounds),
            Some(closed[at]),
            "{name}: after Escape"
        );
    }
}
