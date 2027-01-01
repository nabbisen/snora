//! RFC-166 R-3: a dialog and a sheet say **how they close**, by one of three names, and **the upper one answers alone**.
//!
//! > `OutsideOrEscape(m)`: a press outside and Escape publish `m`. `EscapeOnly(m)`: only Escape publishes `m`; a press outside is kept
//! > from the page and publishes nothing. `FromInside`: neither publishes; only a control inside closes it. With a dialog over a sheet,
//! > Escape and a press outside go to the dialog, whatever the sheet says; the sheet beneath publishes nothing until the dialog is gone.
//!
//! Every cell publishes a message of its own (`DialogClose`, `SheetClose`), so what a press or a key did is read by **which** message came
//! out, never by a count. The engine path (`snora::render`) is drawn; the design path adds only styles to the same layers (INFERRED: it
//! calls the same `render` after `AppLayout` is built). Renderer follows `ICED_TEST_BACKEND`; wgpu needs `--test-threads=1`.

use iced::keyboard::key::Named;
use iced::widget::{column, scrollable, text};
use iced::{Element, Point, Rectangle, Size};
use snora::{
    AppLayout, Closes, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize, Toast, ToastIntent,
    ToastLifetime,
};

use crate::common::removal::Rig;

#[derive(Debug, Clone, PartialEq)]
enum M {
    Page,
    DialogClose,
    SheetClose,
    InDialog,
    InSheet,
    Dismiss(u64),
    Fruit(&'static str),
    ListOpen(bool),
}
type El = Element<'static, M>;

/// The three names, without their message.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Name {
    OutsideOrEscape,
    EscapeOnly,
    FromInside,
}
const NAMES: [Name; 3] = [Name::OutsideOrEscape, Name::EscapeOnly, Name::FromInside];

impl Name {
    fn closes(self, m: M) -> Closes<M> {
        match self {
            Name::OutsideOrEscape => Closes::OutsideOrEscape(m),
            Name::EscapeOnly => Closes::EscapeOnly(m),
            Name::FromInside => Closes::FromInside,
        }
    }
    /// Does a press outside publish the message?
    fn outside(self) -> bool {
        self == Name::OutsideOrEscape
    }
    /// Does Escape publish the message?
    fn escape(self) -> bool {
        self != Name::FromInside
    }
}

#[derive(Clone, Copy, Debug)]
struct Sc {
    dialog: Option<Name>,
    sheet: Option<Name>,
    toast: bool,
    /// A select in the dialog (`Some(open)`) or in the sheet.
    list_in_dialog: Option<bool>,
    list_in_sheet: Option<bool>,
}

impl Sc {
    fn new() -> Self {
        Self {
            dialog: None,
            sheet: None,
            toast: false,
            list_in_dialog: None,
            list_in_sheet: None,
        }
    }
    fn dialog(self, name: Name) -> Self {
        Self {
            dialog: Some(name),
            ..self
        }
    }
    fn sheet(self, name: Name) -> Self {
        Self {
            sheet: Some(name),
            ..self
        }
    }
    fn toast(self) -> Self {
        Self {
            toast: true,
            ..self
        }
    }
    fn list_in_dialog(self, open: bool) -> Self {
        Self {
            list_in_dialog: Some(open),
            ..self
        }
    }
    fn list_in_sheet(self, open: bool) -> Self {
        Self {
            list_in_sheet: Some(open),
            ..self
        }
    }
    fn without_dialog(self) -> Self {
        Self {
            dialog: None,
            list_in_dialog: None,
            ..self
        }
    }

    fn view(&self) -> El {
        // The page scrolls, so that a wheel over it can be told from a wheel that was kept from it.
        let rows: Vec<El> = (0..40)
            .map(|i| {
                snora::control(text(format!("page {i}")), LayoutDirection::Ltr)
                    .on_press(M::Page)
                    .into()
            })
            .collect();
        let page = scrollable(iced::widget::Column::with_children(rows)).into();
        let mut l = AppLayout::new(page).direction(LayoutDirection::Ltr);
        let select = |open: bool| -> El {
            snora::select(
                ["Apple", "Banana"],
                Some(&"Apple"),
                M::Fruit,
                LayoutDirection::Ltr,
            )
            .opened(open)
            .on_open_change(M::ListOpen)
            .into()
        };
        if let Some(name) = self.sheet {
            let mut c = column![
                text("Edit profile"),
                snora::control(text("In sheet"), LayoutDirection::Ltr).on_press(M::InSheet)
            ]
            .spacing(12);
            if let Some(open) = self.list_in_sheet {
                c = c.push(select(open));
            }
            l = l.sheet(
                Sheet::new(c.into())
                    .at(SheetEdge::Bottom)
                    .with_size(SheetSize::Half),
                name.closes(M::SheetClose),
            );
        }
        if let Some(name) = self.dialog {
            let mut c = column![
                text("Discard your changes?"),
                snora::control(text("In dialog"), LayoutDirection::Ltr).on_press(M::InDialog)
            ]
            .spacing(12);
            if let Some(open) = self.list_in_dialog {
                c = c.push(select(open));
            }
            l = l.dialog(Dialog::new(c.into()), name.closes(M::DialogClose));
        }
        if self.toast {
            l = l.toasts(vec![
                Toast::new(1, ToastIntent::Info, "Saved", "a toast", M::Dismiss(1))
                    .with_lifetime(ToastLifetime::seconds(6)),
            ]);
        }
        snora::render(l)
    }

    fn rig(&self) -> Rig<M> {
        Rig::sized(self.view(), WINDOW)
    }
}

const WINDOW: Size = Size::new(800.0, 600.0);
/// A point that is the page's, and that the sheet (at the bottom) and the dialog's card (in the middle) do not cover.
const OUTSIDE: Point = Point::new(5.0, 5.0);

fn run_box(r: &mut Rig<M>, label: &str) -> Rectangle {
    r.text_runs()
        .into_iter()
        .find(|(t, _)| t == label)
        .unwrap_or_else(|| panic!("no text {label:?} is drawn"))
        .1
}

fn frame(r: &mut Rig<M>) -> Vec<u8> {
    r.redraw();
    r.frame()
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
}

fn heard(r: &mut Rig<M>) -> Vec<M> {
    std::mem::take(&mut r.messages)
}

fn escape(r: &mut Rig<M>) -> Vec<M> {
    r.redraw();
    r.named(Named::Escape, false);
    heard(r)
}

fn press_outside(r: &mut Rig<M>) -> Vec<M> {
    r.click_at(OUTSIDE);
    heard(r)
}

fn one(condition: bool, m: M) -> Vec<M> {
    if condition { vec![m] } else { vec![] }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// The three names, for a dialog and for a sheet, alone.
// ---------------------------------------------------------------------------------------------------------------------------------

/// A dialog: a press outside, Escape, and a control inside: one message each, or none.
#[test]
fn a_dialog_closes_as_its_name_says() {
    for name in NAMES {
        let sc = Sc::new().dialog(name);
        let want = |b| one(b, M::DialogClose);
        assert_eq!(
            press_outside(&mut sc.rig()),
            want(name.outside()),
            "{name:?}: a press outside the dialog"
        );
        assert_eq!(
            escape(&mut sc.rig()),
            want(name.escape()),
            "{name:?}: Escape on the dialog"
        );
        let mut r = sc.rig();
        let at = run_box(&mut r, "In dialog").center();
        r.click_at(at);
        assert_eq!(
            heard(&mut r),
            vec![M::InDialog],
            "{name:?}: a control inside the dialog only does what it does, and closes nothing"
        );
    }
}

/// A sheet: the same three.
#[test]
fn a_sheet_closes_as_its_name_says() {
    for name in NAMES {
        let sc = Sc::new().sheet(name);
        let want = |b| one(b, M::SheetClose);
        assert_eq!(
            press_outside(&mut sc.rig()),
            want(name.outside()),
            "{name:?}: a press outside the sheet"
        );
        assert_eq!(
            escape(&mut sc.rig()),
            want(name.escape()),
            "{name:?}: Escape on the sheet"
        );
        let mut r = sc.rig();
        let at = run_box(&mut r, "In sheet").center();
        r.click_at(at);
        assert_eq!(
            heard(&mut r),
            vec![M::InSheet],
            "{name:?}: a control inside the sheet only does what it does, and closes nothing"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Both open: the upper one answers alone. All nine pairs of names.
// ---------------------------------------------------------------------------------------------------------------------------------

#[test]
fn with_both_open_only_the_dialog_answers_in_all_nine_pairs() {
    for dialog in NAMES {
        for sheet in NAMES {
            let sc = Sc::new().sheet(sheet).dialog(dialog);
            let said = format!("dialog {dialog:?} over sheet {sheet:?}");
            let want = |b| one(b, M::DialogClose);

            assert_eq!(
                press_outside(&mut sc.rig()),
                want(dialog.outside()),
                "{said}: a press outside, on the page"
            );
            // A press on the sheet beneath, where the dialog's card is not: the dialog's dim is above it.
            let mut r = sc.rig();
            let at = run_box(&mut r, "In sheet").center();
            r.click_at(at);
            assert_eq!(
                heard(&mut r),
                want(dialog.outside()),
                "{said}: a press on the sheet's own control"
            );
            assert_eq!(
                escape(&mut sc.rig()),
                want(dialog.escape()),
                "{said}: Escape"
            );
        }
    }
}

/// Escape twice, where the application answers the first: the dialog's message, then the sheet's.
#[test]
fn escape_twice_is_the_dialogs_message_and_then_the_sheets() {
    for dialog in [Name::OutsideOrEscape, Name::EscapeOnly] {
        for sheet in [Name::OutsideOrEscape, Name::EscapeOnly] {
            let both = Sc::new().sheet(sheet).dialog(dialog);
            let said = format!("dialog {dialog:?} over sheet {sheet:?}");
            let mut r = both.rig();
            assert_eq!(
                escape(&mut r),
                vec![M::DialogClose],
                "{said}: the first Escape"
            );
            // The application answers: the dialog goes, the sheet stays.
            let mut r = r.rebuilt(both.without_dialog().view());
            assert_eq!(
                escape(&mut r),
                vec![M::SheetClose],
                "{said}: the second Escape"
            );
        }
    }
}

/// Escape twice, where the application does **not** answer the first: the dialog is asked again, the sheet is never asked.
#[test]
fn an_unanswered_escape_asks_the_dialog_again_and_never_the_sheet() {
    let both = Sc::new()
        .sheet(Name::OutsideOrEscape)
        .dialog(Name::OutsideOrEscape);
    let mut r = both.rig();
    for round in 0..3 {
        assert_eq!(
            escape(&mut r),
            vec![M::DialogClose],
            "round {round}: the dialog asks, the sheet beneath stays silent"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// A press outside that nothing answers is still kept from the page: pointer and wheel.
// ---------------------------------------------------------------------------------------------------------------------------------

/// What a press and a wheel at `at` did to the page: the messages, and whether a frame changed.
fn kept_from_the_page(sc: Sc, what: &str) {
    // Premise: with no modal open, the same point presses the page's first row and the wheel scrolls the page.
    let mut bare = Sc::new().rig();
    let row = run_box(&mut bare, "page 0").center();
    bare.click_at(row);
    assert_eq!(
        heard(&mut bare),
        vec![M::Page],
        "{what}: premise: a press on the uncovered page"
    );
    let before = frame(&mut bare);
    bare.wheel(row, 3);
    assert!(
        differing(&before, &frame(&mut bare)) > 0,
        "{what}: premise: the wheel scrolls the uncovered page"
    );

    let mut r = sc.rig();
    r.click_at(row);
    let got = heard(&mut r);
    assert!(
        !got.contains(&M::Page),
        "{what}: a press on the page beneath pressed it: {got:?}"
    );
    let mut r = sc.rig();
    let before = frame(&mut r);
    r.wheel(row, 3);
    assert_eq!(
        differing(&before, &frame(&mut r)),
        0,
        "{what}: the wheel scrolled the page beneath"
    );
    assert_eq!(heard(&mut r), vec![], "{what}: the wheel published");
}

#[test]
fn a_press_outside_that_nothing_answers_is_kept_from_the_page() {
    for name in [Name::EscapeOnly, Name::FromInside] {
        kept_from_the_page(Sc::new().dialog(name), &format!("dialog {name:?}"));
        kept_from_the_page(Sc::new().sheet(name), &format!("sheet {name:?}"));
        // The dialog over a sheet: nothing is answered by the sheet beneath either.
        kept_from_the_page(
            Sc::new().sheet(Name::OutsideOrEscape).dialog(name),
            &format!("dialog {name:?} over a sheet that would answer"),
        );
    }
}

/// The press a dialog does not answer also publishes nothing through the sheet beneath it.
#[test]
fn a_dialog_that_does_not_answer_a_press_leaves_the_sheet_beneath_unasked() {
    for name in [Name::EscapeOnly, Name::FromInside] {
        let sc = Sc::new().sheet(Name::OutsideOrEscape).dialog(name);
        assert_eq!(
            press_outside(&mut sc.rig()),
            vec![],
            "dialog {name:?} over a sheet: a press outside reached the sheet"
        );
    }
    let sc = Sc::new()
        .sheet(Name::OutsideOrEscape)
        .dialog(Name::FromInside);
    assert_eq!(
        escape(&mut sc.rig()),
        vec![],
        "a dialog that closes from inside: Escape reached the sheet beneath"
    );
}

// ---------------------------------------------------------------------------------------------------------------------------------
// A toast above, and a select open inside, with each name.
// ---------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_toast_above_is_dismissed_and_does_not_close_the_overlay_with_each_name() {
    for name in NAMES {
        for (what, sc) in [
            ("dialog", Sc::new().dialog(name).toast()),
            ("sheet", Sc::new().sheet(name).toast()),
            (
                "dialog over a sheet",
                Sc::new().sheet(name).dialog(name).toast(),
            ),
        ] {
            // Tab: the overlay's one control, then the toast.
            let mut r = sc.rig();
            r.tab(false);
            r.tab(false);
            r.redraw();
            r.named(Named::Enter, false);
            assert_eq!(
                heard(&mut r),
                vec![M::Dismiss(1)],
                "{what} {name:?}: Enter on the toast dismisses it and nothing closes"
            );
            // Escape closes the overlay as the name says and does not dismiss the toast.
            let said = escape(&mut sc.rig());
            assert!(
                !said.contains(&M::Dismiss(1)),
                "{what} {name:?}: Escape dismissed the toast: {said:?}"
            );
            let upper = if what == "sheet" {
                M::SheetClose
            } else {
                M::DialogClose
            };
            assert_eq!(said, one(name.escape(), upper), "{what} {name:?}: Escape");
        }
    }
}

#[test]
fn a_select_open_inside_closes_first_with_each_name() {
    for name in NAMES {
        for (what, sc, upper) in [
            (
                "dialog",
                Sc::new().dialog(name).list_in_dialog(true),
                M::DialogClose,
            ),
            (
                "sheet",
                Sc::new().sheet(name).list_in_sheet(true),
                M::SheetClose,
            ),
        ] {
            // The list asks; the overlay does not close with it.
            let mut r = sc.rig();
            assert_eq!(
                escape(&mut r),
                vec![M::ListOpen(false)],
                "{what} {name:?}: the first Escape goes to the open list"
            );
            assert_eq!(
                press_outside(&mut sc.rig()),
                vec![M::ListOpen(false)],
                "{what} {name:?}: a press outside goes to the open list first"
            );
            // The application closes the list, and the next Escape is the overlay's, by its name.
            let shut = if what == "dialog" {
                sc.list_in_dialog(false)
            } else {
                sc.list_in_sheet(false)
            };
            let mut r = r.rebuilt(shut.view());
            assert_eq!(
                escape(&mut r),
                one(name.escape(), upper.clone()),
                "{what} {name:?}: the second Escape"
            );
            assert_eq!(
                press_outside(&mut shut.rig()),
                one(name.outside(), upper),
                "{what} {name:?}: a press outside once the list is shut"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// `Closes` changed while the overlay is open: focus and scroll stay.
// ---------------------------------------------------------------------------------------------------------------------------------

/// A dialog that must be answered while it saves (`OutsideOrEscape` → `FromInside` → `EscapeOnly`): the same tree, so the focus and the scroll
/// of the sheet beneath and of the dialog stay. Read on **frames**.
#[test]
fn closes_changed_while_open_keeps_focus_and_scroll() {
    // A sheet that scrolls, and a dialog above it with a focused control.
    let scene = |dialog: Name, sheet: Name| Sc::new().sheet(sheet).dialog(dialog);
    let mut r = scene(Name::OutsideOrEscape, Name::OutsideOrEscape).rig();
    r.tab(false); // focus the dialog's control
    let focus_before = r.focused();
    assert_eq!(
        focus_before.len(),
        1,
        "premise: the dialog's control has focus"
    );
    let shot = frame(&mut r);
    let changes = [
        (Name::FromInside, Name::OutsideOrEscape),
        (Name::FromInside, Name::FromInside),
        (Name::EscapeOnly, Name::EscapeOnly),
        (Name::OutsideOrEscape, Name::OutsideOrEscape),
    ];
    for (d, s) in changes {
        r = r.rebuilt(scene(d, s).view());
        assert_eq!(
            r.focused(),
            focus_before,
            "dialog {d:?} / sheet {s:?}: the focus moved when Closes changed"
        );
        assert_eq!(
            differing(&shot, &frame(&mut r)),
            0,
            "dialog {d:?} / sheet {s:?}: the window changed with Closes"
        );
    }

    // The scroll: the page scrolled under a sheet, then Closes changes.
    // The page is covered by a sheet, so it is scrolled first and covered after.
    let mut page = Sc::new().rig();
    let row = run_box(&mut page, "page 0").center();
    page.wheel(row, 3);
    let mut r2 = page.rebuilt(Sc::new().sheet(Name::OutsideOrEscape).view());
    let with_sheet = frame(&mut r2);
    for name in [Name::FromInside, Name::EscapeOnly, Name::OutsideOrEscape] {
        r2 = r2.rebuilt(Sc::new().sheet(name).view());
        assert_eq!(
            differing(&with_sheet, &frame(&mut r2)),
            0,
            "sheet {name:?}: the page's scroll or the window changed with Closes"
        );
    }
    let mut unscrolled = Sc::new().sheet(Name::OutsideOrEscape).rig();
    assert!(
        differing(&with_sheet, &frame(&mut unscrolled)) > 0,
        "premise: a scrolled page beneath a sheet is drawn differently from an unscrolled one"
    );
}
