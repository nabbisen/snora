//! The overlay laws, as drawn and as pressed (the 0.62 audit). Laws 1–8 are in
//! `docs/src/overlay-interaction-semantics.md`; each test says which row of the audit's tables it
//! answers (0.62's audit register, `claims-a.md`; kept in git history:
//! <https://github.com/nabbisen/snora/blob/7980a941ba03d9b36847a36084baaf56a5a74d79/rfcs/handoffs/audit-0-62-keyboard-and-overlay-claims/claims-a.md>).
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed
mod common;

use common::removal::Rig;
use iced::widget::{column, text};
use iced::{Element, Point};
use snora::{AppLayout, Dialog};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    CloseModals,
    CloseMenus,
    /// A layer's slab, by name (`slab`).
    Pressed(&'static str),
}

fn page() -> Element<'static, Msg> {
    column![text("page")].into()
}

/// An empty page pixel, far from the centred dialog and from the page's own text.
const EMPTY: Point = Point::new(700.0, 500.0);

fn px(frame: &[u8]) -> [u8; 3] {
    let i = (EMPTY.y as usize * 800 + EMPTY.x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// The page is white (255) under the stock Light theme the rig draws with; black at 44 % over it
/// is 255 × 0.56 = 142.8, which is 143. 40 % would be 153.
const DIMMED: u8 = 143;

fn dialog() -> Dialog<Element<'static, Msg>, Msg> {
    dialog_of("dialog")
}

fn dialog_of(word: &'static str) -> Dialog<Element<'static, Msg>, Msg> {
    Dialog::new(text(word).into())
}

/// A-1 / L-002 / L-009: the dim is 44 % black over a light page, **with** a close message and
/// **without** one (a dim with no sink still paints), on `snora::render`.
#[test]
fn the_dim_is_44_percent_with_and_without_a_close_message_on_the_engine_path() {
    let mut bare = Rig::new(snora::render(AppLayout::new(page())));
    assert_eq!(
        px(&bare.frame()),
        [255, 255, 255],
        "premise: the empty page pixel is white"
    );

    let mut sinkless = Rig::new(snora::render(
        AppLayout::new(page()).dialog(dialog(), snora::Closes::FromInside),
    ));
    let mut sink = Rig::new(snora::render(
        AppLayout::new(page()).dialog(dialog(), snora::Closes::OutsideOrEscape(Msg::CloseModals)),
    ));
    for (what, rig) in [
        ("no close message", &mut sinkless),
        ("a close message", &mut sink),
    ] {
        let p = px(&rig.frame());
        assert!(
            p.iter().all(|c| c.abs_diff(DIMMED) <= 1),
            "{what}: the dim over white is {p:?}, 44 % is {DIMMED}"
        );
    }
}

/// The same, on `snora::design::render`, which derives the dim from the tokens.
#[cfg(feature = "design")]
#[test]
fn the_dim_is_44_percent_with_and_without_a_close_message_on_the_design_path() {
    let t: &'static snora::design::Tokens = Box::leak(Box::new(snora::design::Tokens::light()));
    let mut bare = Rig::new(snora::design::render(AppLayout::new(page()), t));
    assert_eq!(
        px(&bare.frame()),
        [255, 255, 255],
        "premise: the empty page pixel is white"
    );

    let mut sinkless = Rig::new(snora::design::render(
        AppLayout::new(page()).dialog(dialog(), snora::Closes::FromInside),
        t,
    ));
    let mut sink = Rig::new(snora::design::render(
        AppLayout::new(page()).dialog(dialog(), snora::Closes::OutsideOrEscape(Msg::CloseModals)),
        t,
    ));
    for (what, rig) in [
        ("no close message", &mut sinkless),
        ("a close message", &mut sink),
    ] {
        let p = px(&rig.frame());
        assert!(
            p.iter().all(|c| c.abs_diff(DIMMED) <= 1),
            "{what}: the dim over white is {p:?}, 44 % is {DIMMED}"
        );
    }
}

/// **The design dialog's card and dim are what the tokens say, as drawn, in every preset** (the 0.63 audit's V2-001 and V2-017;
/// 0.68 tranche 1). The tests above read the dim over white in one preset. Here, in all six: the empty page under the dim is the
/// modal dim (`modal_dim(tokens)`: 44 % white over a dark page, black over a light one) composited over the preset's `background`;
/// the card's fill is `surface_raised` and its 1 px border is `border` (the dialog has no shadow); and a plain `text` inside the
/// card is the preset's `text_primary`. A card taking its fill from `surface`, or a dim from a fixed black, still clears every
/// contrast floor; only the color says it is wrong.
#[cfg(feature = "design")]
#[test]
fn the_design_dialog_card_and_dim_are_what_the_tokens_say_in_every_preset() {
    // The word's own width decides the card's: "dialog" is wider than the old fixed read box (60 x 28 logical px around the
    // window's centre), "d" is **narrower than it**, so the box reached the dim and `max_by` could return the dim's pixel as
    // "the word". The word is read from its own laid-out bounds now, and this runs both.
    let mut failures = dialog_card_failures("dialog");
    failures.extend(dialog_card_failures("d"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(feature = "design")]
fn dialog_card_failures(word: &'static str) -> Vec<String> {
    const S: usize = 2;
    const W: usize = 800 * S;
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let bytes = |c: snora::design::Color| {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    };
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let theme = snora::design::theme(t);
        let mut rig = Rig::new(snora::design::render(
            AppLayout::new(page()).dialog(dialog_of(word), snora::Closes::FromInside),
            t,
        ));
        let frame = rig.frame_scaled(&theme, S as f32);
        // Where the word is, from the layout (not from the window's centre): `Operation::text`.
        let word_box = common::sweep::runs(&mut rig)
            .into_iter()
            .find(|(t, _)| t == word)
            .map(|(_, b)| b)
            .expect("the dialog's word is laid out");
        let at = |x: usize, y: usize| {
            let i = (y * W + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        };

        // The dim: the modal dim over the page, composited in sRGB as the renderer does (a straight alpha blend).
        let bg = t.palette.background;
        let light_page =
            snora::design::contrast::contrast_ratio(bg, snora::design::Color::rgb(0.0, 0.0, 0.0))
                > snora::design::contrast::contrast_ratio(
                    bg,
                    snora::design::Color::rgb(1.0, 1.0, 1.0),
                );
        // Written out here, not read from `modal_dim`: 44 % black over a light page, 44 % white over a dark one.
        let (pole, alpha) = if light_page {
            (0.0_f32, 0.44_f32)
        } else {
            (1.0, 0.44)
        };
        let over = |b: f32| pole * alpha + b * (1.0 - alpha);
        let want_dim = bytes(snora::design::Color::rgb(
            over(bg.r),
            over(bg.g),
            over(bg.b),
        ));
        let dimmed = at(EMPTY.x as usize * S, EMPTY.y as usize * S);
        if !near(dimmed, want_dim) {
            failures.push(format!("{preset}: the empty page under the dialog is {dimmed:?}, the dim over the background is {want_dim:?}"));
        }

        // The card: along the row through the window's middle, from the window's left edge across the dim to the card. The
        // pixel after it is the card's border, and the card's fill is a few pixels further in, clear of the border.
        let cy = (common::removal::WINDOW.height / 2.0) as usize * S;
        let mid = W / 2;
        let want_fill = bytes(t.palette.surface_raised);
        let want_border = bytes(t.palette.border);
        // Walked **from the window's left edge**, across the empty dim, to the last dim pixel before the card: from the middle the
        // walk started inside the card's word and could stop on a glyph's blended pixel that happened to be the dim's color.
        let mut edge = 0;
        while edge < mid && near(at(edge + 1, cy), dimmed) {
            edge += 1;
        }
        // The border is 1 logical px, 2 physical, at a position that depends on the card's width (the text's, so on the host's
        // fonts): its first physical pixel may be a blend with the dim. A 2 px stroke covers at least one whole physical pixel, so
        // **some pixel of the first three after the dim is exactly the border color**, which is what is asked (CI's runner
        // drew `[159, 161, 164]` at the first pixel, a blend, and the border one pixel on).
        let border = (1..=3)
            .map(|i| at(edge + i, cy))
            .find(|p| near(*p, want_border))
            .unwrap_or_else(|| at(edge + 1, cy));
        let fill = at(edge + 1 + 3 * S, cy);
        if !near(fill, want_fill) {
            failures.push(format!(
                "{preset}: the card's fill is {fill:?}, `surface_raised` is {want_fill:?}"
            ));
        }
        if !near(border, want_border) {
            failures.push(format!(
                "{preset}: the card's border is {border:?}, `border` is {want_border:?}"
            ));
        }

        // The word inside the card: its fully covered core is the preset's `text_primary`.
        let lum = |p: [u8; 3]| {
            0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])
        };
        let (wx0, wx1) = (
            (word_box.x * S as f32) as usize,
            ((word_box.x + word_box.width) * S as f32).ceil() as usize,
        );
        let (wy0, wy1) = (
            (word_box.y * S as f32) as usize,
            ((word_box.y + word_box.height) * S as f32).ceil() as usize,
        );
        let core = (wx0..wx1)
            .flat_map(|x| (wy0..wy1).map(move |y| (x, y)))
            .map(|(x, y)| at(x, y))
            .max_by(|a, b| {
                (lum(*a) - lum(fill))
                    .abs()
                    .total_cmp(&(lum(*b) - lum(fill)).abs())
            })
            .expect("the card holds its word");
        let want_text = bytes(t.palette.text_primary);
        if !near(core, want_text) {
            failures.push(format!(
                "{preset} / {word:?}: the word in the card is drawn {core:?}, `text_primary` is {want_text:?}"
            ));
        }
    }
    failures
}

// ---------------------------------------------------------------------------------------------------------------------------
// 0.68 tranche 2, commit E: the layers, as drawn (rows of the 0.62 / 0.63 / 0.67 audits named on each test)
// ---------------------------------------------------------------------------------------------------------------------------

use snora::{LayoutDirection, Sheet, SheetEdge, Toast, ToastIntent};

type Layout = AppLayout<Element<'static, Msg>, Msg>;

/// A named way of making a layout, for the tests that loop over several.
type Maker = (&'static str, Box<dyn Fn() -> Layout>);

/// A layout rendered by `snora::render`, and (with the `design` feature) by `snora::design::render` over the light tokens: the
/// two paths compose the same z-stack (`render_with_style`), and every law here is read on both.
fn on_both_paths(make: impl Fn() -> Layout) -> Vec<(&'static str, Element<'static, Msg>)> {
    #[cfg_attr(not(feature = "design"), allow(unused_mut))]
    let mut paths = vec![("engine", snora::render(make()))];
    #[cfg(feature = "design")]
    {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(snora::design::Tokens::light()));
        paths.push(("design", snora::design::render(make(), t)));
    }
    paths
}

const WINDOW_CENTRE: Point = Point::new(400.0, 300.0);

/// **A dialog is centred in the window** (C1-A25), on both render paths and both directions, with content narrower and shorter
/// than the window. The word's laid-out bounds (`Operation::text`) are the dialog's content, so the card's own padding and border
/// cannot move the centre: the centre of what the dialog holds is the window's, to 1 px.
#[test]
fn a_dialog_is_centred_on_both_paths_and_both_directions() {
    for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        for word in ["dialog", "d"] {
            for (path, element) in on_both_paths(move || {
                AppLayout::new(page())
                    .dialog(dialog_of(word), snora::Closes::FromInside)
                    .direction(dir)
            }) {
                let mut rig = Rig::new(element);
                let (_, b) = rig
                    .text_runs()
                    .into_iter()
                    .find(|(t, _)| t == word)
                    .unwrap_or_else(|| panic!("{path} {dir:?}: the dialog's word is laid out"));
                assert!(
                    b.width < 200.0 && b.height < 100.0,
                    "premise: the content ({b:?}) is narrower and shorter than the window"
                );
                let c = b.center();
                assert!(
                    (c.x - WINDOW_CENTRE.x).abs() <= 1.0 && (c.y - WINDOW_CENTRE.y).abs() <= 1.0,
                    "{path} {dir:?} {word:?}: the dialog's content is centred at {c:?}, the window's centre is {WINDOW_CENTRE:?}"
                );
            }
        }
    }
}

/// **A sheet's dim is a dialog's dim** (V2-029): the same empty page pixel under a sheet-only layout and under a dialog-only
/// layout, on both paths, with and without a close message. The sheet is on the start edge, so the pixel at the far end is page.
#[test]
fn a_sheets_dim_is_a_dialogs_dim() {
    let sheet = || Sheet::new(text("sheet").into()).at(SheetEdge::Start);
    for close in [false, true] {
        let closes = move || {
            if close {
                snora::Closes::OutsideOrEscape(Msg::CloseModals)
            } else {
                snora::Closes::FromInside
            }
        };
        let dialogs = on_both_paths(move || AppLayout::new(page()).dialog(dialog(), closes()));
        let sheets = on_both_paths(move || AppLayout::new(page()).sheet(sheet(), closes()));
        let bare = on_both_paths(|| AppLayout::new(page()));
        for (((path, d), (_, s)), (_, b)) in dialogs.into_iter().zip(sheets).zip(bare) {
            let (pd, ps, pb) = (
                px(&Rig::new(d).frame()),
                px(&Rig::new(s).frame()),
                px(&Rig::new(b).frame()),
            );
            assert_ne!(
                pd, pb,
                "{path} close={close}: premise: the dialog dims the page pixel"
            );
            assert_eq!(
                ps, pd,
                "{path} close={close}: the empty page pixel under a sheet is {ps:?}, under a dialog {pd:?}"
            );
        }
    }
}

/// **A toast is drawn above the dim, undimmed** (A2-040): the same toast alone and with a dialog open. Its card's rectangle (the
/// container `snora-toast-7`) holds the same pixels in both frames (inset by 8 px, which the rounded corners need), on both paths: the title and the close mark are inside it.
#[test]
fn a_toast_is_drawn_above_the_dim_undimmed() {
    let toast = || Toast::new(7, ToastIntent::Info, "TTitle", "message", Msg::CloseModals);
    let alone = on_both_paths(move || AppLayout::new(page()).toasts(vec![toast()]));
    let under = on_both_paths(move || {
        AppLayout::new(page())
            .toasts(vec![toast()])
            .dialog(dialog(), snora::Closes::FromInside)
    });
    for ((path, a), (_, u)) in alone.into_iter().zip(under) {
        let (mut a, mut u) = (Rig::new(a), Rig::new(u));
        let card = a
            .container_bounds("snora-toast-7")
            .expect("the toast's card is laid out");
        assert_eq!(
            Some(card),
            u.container_bounds("snora-toast-7"),
            "{path}: the dialog moved the toast"
        );
        let (fa, fu) = (a.frame(), u.frame());
        let (mut compared, mut ink) = (0, 0);
        // Inset by 8 px: the card's rounded corners show the page, which is dimmed there, as it should be.
        let inset = 8.0;
        for y in (card.y + inset) as usize..(card.y + card.height - inset) as usize {
            for x in (card.x + inset) as usize..(card.x + card.width - inset) as usize {
                let i = (y * 800 + x) * 4;
                assert_eq!(
                    fa[i..i + 4],
                    fu[i..i + 4],
                    "{path}: the toast's pixel ({x},{y}) is dimmed under a dialog"
                );
                compared += 1;
                if fa[i..i + 3] != fa[(card.y as usize * 800 + card.x as usize) * 4..][..3] {
                    ink += 1;
                }
            }
        }
        assert!(
            compared > 1000 && ink > 50,
            "{path}: premise: the card holds {compared} px and {ink} that differ from its corner (the title, the mark)"
        );
        // And the dim is there to be seen: a page pixel changed.
        assert_ne!(
            px(&fa),
            px(&fu),
            "{path}: premise: the dialog dims the page"
        );
    }
}

/// **The design card exists only with a dialog** (V2-013): `design::render` of a layout with no dialog, and of one with only a
/// sheet, has no `snora-dialog-card`; with a dialog it has the card, and the dim over the page.
#[cfg(feature = "design")]
#[test]
fn the_design_card_exists_only_with_a_dialog() {
    let t: &'static snora::design::Tokens = Box::leak(Box::new(snora::design::Tokens::light()));
    let render = |l: Layout| Rig::new(snora::design::render(l, t));
    let mut bare = render(AppLayout::new(page()));
    let mut sheet_only = render(AppLayout::new(page()).sheet(
        Sheet::new(text("sheet").into()).at(SheetEdge::Start),
        snora::Closes::FromInside,
    ));
    let mut dialog_only =
        render(AppLayout::new(page()).dialog(dialog(), snora::Closes::FromInside));
    assert_eq!(
        bare.container_bounds("snora-dialog-card"),
        None,
        "a bare page has a dialog card"
    );
    assert_eq!(
        sheet_only.container_bounds("snora-dialog-card"),
        None,
        "a sheet alone has a dialog card"
    );
    let card = dialog_only
        .container_bounds("snora-dialog-card")
        .expect("a dialog has its card");
    assert!(
        card.width > 20.0 && card.height > 20.0,
        "the card has a size: {card:?}"
    );
    assert_ne!(
        px(&dialog_only.frame()),
        px(&bare.frame()),
        "premise: the dialog's dim is drawn"
    );
    // And the sheet is dimmed too (a modal is a modal): it is the card that is the dialog's alone.
    assert_ne!(
        px(&sheet_only.frame()),
        px(&bare.frame()),
        "premise: the sheet's dim is drawn"
    );
}

/// **The two render paths compose the same elements** (V2-007): one layout with header, side bar, footer, header menu, dialog and
/// toasts, rendered by `snora::render` and by `snora::design::render`. The focus targets (their order and their bounds) and the
/// bounds of the skeleton's regions and the dialog are the same; only the colors, the dialog's card and the toast's look differ
/// (the book's "same everything" sentence is the architect's to correct).
#[cfg(feature = "design")]
#[test]
fn the_two_render_paths_compose_the_same_elements() {
    let layout = || -> Layout {
        AppLayout::new(
            snora::control(text("page button"), snora::LayoutDirection::Ltr)
                .on_press(Msg::CloseModals)
                .into(),
        )
        .header(iced::widget::container(text("header")).padding(20).into())
        .side_bar(text("side").into())
        .footer(text("footer").into())
        .header_menu(iced::widget::space().into(), Msg::CloseModals)
        .toasts(vec![Toast::new(
            7,
            ToastIntent::Info,
            "TTitle",
            "message",
            Msg::CloseModals,
        )])
        .dialog(
            Dialog::new(
                snora::control(text("dialog button"), snora::LayoutDirection::Ltr)
                    .on_press(Msg::CloseModals)
                    .into(),
            ),
            snora::Closes::FromInside,
        )
    };
    let mut both = on_both_paths(layout).into_iter().map(|(_, e)| Rig::new(e));
    let (mut engine, mut design) = (both.next().unwrap(), both.next().unwrap());
    let ids = [
        "snora-header",
        "snora-sidebar",
        "snora-body",
        "snora-footer",
        "snora-dialog",
        "snora-toast-stack",
    ];
    for id in ids {
        let (e, d) = (engine.container_bounds(id), design.container_bounds(id));
        assert!(e.is_some(), "premise: the engine path has {id}");
        assert_eq!(e, d, "{id}: the two paths lay it out differently");
    }
    // The focus targets, **outside the toast's card**: the two paths draw the toast's close control differently (the register
    // found V2-007's "same everything" false as worded), so the toast's own targets are left out and its card's box is not.
    let outside_toast = |rig: &mut Rig<Msg>| {
        let card = rig
            .container_bounds("snora-toast-7")
            .expect("the toast card");
        rig.targets()
            .into_iter()
            .map(|t| t.bounds)
            .filter(|b| !card.contains(b.center()))
            .collect::<Vec<_>>()
    };
    let (e, d) = (outside_toast(&mut engine), outside_toast(&mut design));
    assert!(
        !e.is_empty(),
        "premise: {} focus targets outside the toast",
        e.len()
    );
    assert_eq!(e, d, "the focus targets differ in order or bounds");
}

/// **A layer exists only when its field is populated** (C1-A30, L-003). Every field set to nothing it can hold — no toasts
/// (`toasts(vec![])`), and the close messages set with no menu and no modal to close — draws the same bytes and has the same focus
/// targets as the bare page, on both paths, and a press on the page reaches the page even with `on_close_*` set. Each populated
/// layer (a context menu, a dialog, a sheet, a toast) is shown to change the frame, so that "the same" means something.
///
/// **This is also audit 0.69 A's U-4** (coverage tranche 4, P51): "an empty toast queue draws no pixel". The toast layer is always
/// built (`render.rs`, layer 8), so the bare layout already has it: that is why the bare layout is compared with the page drawn
/// alone, and `toasts(vec![])` with the bare layout. Shown failing with a 1 px border drawn around the empty layer.
#[test]
fn a_layer_exists_only_when_its_field_is_populated() {
    let target_bounds = |rig: &mut Rig<Msg>| {
        rig.targets()
            .into_iter()
            .map(|t| t.bounds)
            .collect::<Vec<_>>()
    };
    let page_button = || -> Element<'static, Msg> {
        snora::control(text("page button"), snora::LayoutDirection::Ltr)
            .on_press(Msg::CloseModals)
            .into()
    };
    let bare = on_both_paths(move || AppLayout::new(page_button()));
    let unpopulated: Vec<Maker> = vec![
        (
            "toasts(vec![])",
            Box::new(move || AppLayout::new(page_button()).toasts(Vec::new())),
        ),
        (
            "on_close_menus with no menu",
            Box::new(move || AppLayout::new(page_button()).on_close_menus(Msg::CloseModals)),
        ),
    ];
    let populated: Vec<Maker> = vec![
        (
            "a context menu",
            Box::new(move || {
                AppLayout::new(page_button()).context_menu(
                    iced::widget::container(text("ctx")).padding(40).into(),
                    Msg::CloseMenus,
                )
            }),
        ),
        (
            "a dialog",
            Box::new(move || {
                AppLayout::new(page_button()).dialog(dialog(), snora::Closes::FromInside)
            }),
        ),
        (
            "a sheet",
            Box::new(move || {
                AppLayout::new(page_button()).sheet(
                    Sheet::new(text("sheet").into()).at(SheetEdge::Start),
                    snora::Closes::FromInside,
                )
            }),
        ),
        (
            "a toast",
            Box::new(move || {
                AppLayout::new(page_button()).toasts(vec![Toast::new(
                    7,
                    ToastIntent::Info,
                    "T",
                    "m",
                    Msg::CloseModals,
                )])
            }),
        ),
    ];
    // The reference that is not itself a layout: **the page element drawn alone**, with nothing around it. A layer that is always
    // there (an empty stack with a background) would be in the bare layout and in every "unpopulated" one alike, and the
    // comparisons among them could not see it.
    let mut alone = Rig::new(page_button());
    let (alone_frame, alone_targets) = (alone.frame(), target_bounds(&mut alone));
    for (i, (path, element)) in bare.into_iter().enumerate() {
        let mut bare = Rig::new(element);
        let (frame, targets) = (bare.frame(), target_bounds(&mut bare));
        assert_eq!(
            frame, alone_frame,
            "{path}: a layout with no layers draws something the page alone does not"
        );
        assert_eq!(
            targets, alone_targets,
            "{path}: a layout with no layers changes the page's focus targets"
        );
        for (what, make) in &unpopulated {
            let mut rig = Rig::new(on_both_paths(make).remove(i).1);
            assert_eq!(rig.frame(), frame, "{path}: {what} draws something");
            assert_eq!(
                target_bounds(&mut rig),
                targets,
                "{path}: {what} changes the focus targets"
            );
            // A press on the page reaches the page.
            let at = rig.targets()[0].bounds.center();
            rig.click_at(at);
            assert_eq!(
                rig.messages,
                vec![Msg::CloseModals],
                "{path}: {what}: a press on the page did not reach it"
            );
        }
        for (what, make) in &populated {
            let mut rig = Rig::new(on_both_paths(make).remove(i).1);
            assert_ne!(
                rig.frame(),
                frame,
                "{path}: premise: {what} changes the frame"
            );
        }
    }
}

/// **A context menu sits at the caller's point** (M-003): `context_menu(container(item).padding(..))` puts the item's laid-out
/// bounds at the padding's offset, and moves it when the padding does.
#[test]
fn a_context_menu_sits_where_the_caller_put_it() {
    for (top, left) in [(40.0_f32, 60.0_f32), (120.0, 300.0), (0.0, 0.0)] {
        for (path, element) in on_both_paths(move || {
            AppLayout::new(page()).context_menu(
                iced::widget::container(text("ctx item"))
                    .padding(iced::Padding {
                        top,
                        left,
                        ..iced::Padding::ZERO
                    })
                    .into(),
                Msg::CloseMenus,
            )
        }) {
            let mut rig = Rig::new(element);
            let (_, b) = rig
                .text_runs()
                .into_iter()
                .find(|(t, _)| t == "ctx item")
                .expect("the context menu's item is laid out");
            assert!(
                (b.x - left).abs() <= 0.5 && (b.y - top).abs() <= 0.5,
                "{path}: padding (top {top}, left {left}) put the item at ({}, {})",
                b.x,
                b.y
            );
        }
    }
}

// ---- E1: the whole z-stack, drawn and pressed in order --------------------------------------------------------------------

use iced::widget::{button, space};
use iced::{Color, Length, Padding, Rectangle};

/// A solid slab of one color that publishes its own name when pressed: what a layer holds, so one pixel says which layer is on
/// top at a point and one click says which layer answers there.
fn slab(name: &'static str, color: Color, width: Length, height: Length) -> Element<'static, Msg> {
    button(space().width(width).height(height))
        .on_press(Msg::Pressed(name))
        .padding(0)
        .width(width)
        .height(height)
        .style(move |_, _| button::Style {
            background: Some(color.into()),
            ..button::Style::default()
        })
        .into()
}

const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::from_rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::from_rgb(0.0, 0.0, 1.0);
const YELLOW: Color = Color::from_rgb(1.0, 1.0, 0.0);
const MAGENTA: Color = Color::from_rgb(1.0, 0.0, 1.0);

/// The one point every layer covers, and a point only the page and the backdrops cover.
const STACKED: Point = Point::new(400.0, 320.0);
const ASIDE: Point = Point::new(100.0, 100.0);

/// Which layers a scene has. Every layer's content is a slab covering [`STACKED`].
#[derive(Clone, Copy)]
struct Layers {
    header_menu: bool,
    context_menu: bool,
    dialog: bool,
    sheet: bool,
    toast: bool,
}
const ALL: Layers = Layers {
    header_menu: true,
    context_menu: true,
    dialog: true,
    sheet: true,
    toast: true,
};

fn stacked(l: Layers) -> Layout {
    let at = |x: f32, y: f32, content: Element<'static, Msg>| -> Element<'static, Msg> {
        iced::widget::container(content)
            .padding(Padding {
                top: y,
                left: x,
                ..Padding::ZERO
            })
            .into()
    };
    let fixed = |name, c| slab(name, c, Length::Fixed(40.0), Length::Fixed(40.0));
    let mut layout = AppLayout::new(slab("page", MAGENTA, Length::Fill, Length::Fill));
    if l.header_menu {
        layout = layout.header_menu(
            at(380.0, 300.0, fixed("header menu", YELLOW)),
            Msg::CloseMenus,
        );
    }
    if l.context_menu {
        layout = layout.context_menu(
            at(380.0, 300.0, fixed("context menu", BLUE)),
            Msg::CloseMenus,
        );
    }
    if l.dialog {
        layout = layout.dialog(
            Dialog::new(slab(
                "dialog",
                GREEN,
                Length::Fixed(120.0),
                Length::Fixed(80.0),
            )),
            snora::Closes::OutsideOrEscape(Msg::CloseModals),
        );
    }
    if l.sheet {
        layout = layout.sheet(
            Sheet::new(slab("sheet", RED, Length::Fill, Length::Fill))
                .at(SheetEdge::Bottom)
                .with_size(snora::SheetSize::Half),
            snora::Closes::OutsideOrEscape(Msg::CloseModals),
        );
    }
    if l.toast {
        layout = layout
            .toasts(vec![Toast::new(
                7,
                ToastIntent::Info,
                "T",
                "m",
                Msg::Pressed("toast dismissed"),
            )])
            .toast_position(snora::ToastPosition::BottomEnd);
    }
    layout
}

fn pixel_at(frame: &[u8], p: Point) -> [u8; 3] {
    let i = (p.y as usize * 800 + p.x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

fn bytes_of(c: Color) -> [u8; 3] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    ]
}

/// **The z-stack is drawn and pressed in the order the book gives** (L-001, L-004, C1-A29, O-046). One scene in which every layer
/// covers one point; the layers are peeled from the top one at a time, and at each step the pixel there is the top layer's color and
/// one click publishes that layer's message. Then the order of what is under a modal: a menu is **drawn under the dim**, the
/// context menu wins over the header menu where they overlap, the menu backdrop is under both, the dim is under the dialog and
/// the sheet, and a toast is above all of them.
///
/// **This is also audit 0.69 A's U-3** (coverage tranche 4, P50): "the order of the menu backdrop, `header_menu` and
/// `context_menu` among themselves" (`render.rs`'s layer list, bottom to top: skeleton, menu backdrop, `header_menu`,
/// `context_menu`). The peel reads it: with both menus up, the context menu's pixel and its click win at the shared point; with the
/// header menu alone, the header menu's do, and a click away from both answers the backdrop (`CloseMenus`), not the page. Shown
/// failing with `header_menu` and `context_menu` swapped in `render.rs`, and with the backdrop pushed above `header_menu`.
#[test]
fn the_z_stack_is_drawn_and_pressed_in_order() {
    let top_down: [(&str, Layers, Color); 5] = [
        ("dialog", ALL, GREEN),
        (
            "sheet",
            Layers {
                dialog: false,
                ..ALL
            },
            RED,
        ),
        (
            "context menu",
            Layers {
                sheet: false,
                dialog: false,
                ..ALL
            },
            BLUE,
        ),
        (
            "header menu",
            Layers {
                sheet: false,
                dialog: false,
                context_menu: false,
                ..ALL
            },
            YELLOW,
        ),
        (
            "page",
            Layers {
                sheet: false,
                dialog: false,
                context_menu: false,
                header_menu: false,
                ..ALL
            },
            MAGENTA,
        ),
    ];
    for (path_index, _) in on_both_paths(|| stacked(ALL)).iter().enumerate() {
        for (name, layers, color) in top_down {
            let mut rig = Rig::new(on_both_paths(|| stacked(layers)).remove(path_index).1);
            assert_eq!(
                pixel_at(&rig.frame(), STACKED),
                bytes_of(color),
                "path {path_index}: with the layers down to the {name}, the pixel there is not the {name}'s"
            );
            rig.click_at(STACKED);
            assert_eq!(
                rig.messages,
                vec![Msg::Pressed(name)],
                "path {path_index}: a click there reaches the {name} and only the {name}"
            );
        }
        // A click away from every layer's content: a modal's dim answers first, then the menu backdrop, then the page.
        for (what, layers, want) in [
            ("a modal is up", ALL, Msg::CloseModals),
            (
                "only menus are up",
                Layers {
                    sheet: false,
                    dialog: false,
                    ..ALL
                },
                Msg::CloseMenus,
            ),
        ] {
            let mut rig = Rig::new(on_both_paths(|| stacked(layers)).remove(path_index).1);
            rig.click_at(ASIDE);
            assert_eq!(
                rig.messages,
                vec![want.clone()],
                "path {path_index}: {what}: a click on empty space answers with {want:?} and nothing else"
            );
        }
        // Menus are drawn **under the dim**: with a dialog whose content is elsewhere, the pixel is the context menu's color dimmed.
        let mut under = Rig::new(
            on_both_paths(|| {
                stacked(Layers {
                    sheet: false,
                    toast: false,
                    ..ALL
                })
                .dialog(
                    Dialog::new(slab(
                        "dialog",
                        GREEN,
                        Length::Fixed(20.0),
                        Length::Fixed(20.0),
                    )),
                    snora::Closes::FromInside,
                )
            })
            .remove(path_index)
            .1,
        );
        // A point of the menu's slab that the dialog (on the design path, its card, which is padded) does not cover.
        let cover = under
            .container_bounds("snora-dialog-card")
            // The engine path draws no card: the dialog is its content, a 20 px slab at the window's centre (the slab is a plain
            // button, which is no focus target, so its box is the one the test fixed).
            .unwrap_or_else(|| {
                Rectangle::new(Point::new(390.0, 290.0), iced::Size::new(20.0, 20.0))
            });
        let slab_corners = [
            (382.0, 302.0),
            (418.0, 302.0),
            (382.0, 338.0),
            (418.0, 338.0),
        ];
        let read_at = slab_corners
            .into_iter()
            .map(|(x, y)| Point::new(x, y))
            .find(|p| !cover.contains(*p))
            .expect("a corner of the menu's slab is outside the dialog");
        let drawn = pixel_at(&under.frame(), read_at);
        // The page is light, so the dim is black at 44 %: 56 % of the color.
        let want = bytes_of(Color::from_rgb(BLUE.r * 0.56, BLUE.g * 0.56, BLUE.b * 0.56));
        assert!(
            drawn.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1),
            "path {path_index}: the context menu under a dialog is drawn {drawn:?}, dimmed 44 % it is {want:?}"
        );
        // A toast is above the sheet: over the sheet's panel at the bottom end, it answers, and nothing under it does. With a dialog
        // open too (RFC-166: the dialog is above the sheet, and the sheet is dimmed by the dialog's own dim) the toast is above that dim as
        // well: undimmed, and a click on it reaches nothing beneath.
        let sheet_on_top = Layers {
            dialog: false,
            ..ALL
        };
        let toast_card = Rig::new(on_both_paths(|| stacked(sheet_on_top)).remove(path_index).1)
            .container_bounds("snora-toast-7")
            .expect("the toast's card");
        let on_toast = toast_card.center();
        for (what, layers, beneath, answers) in [
            (
                "a sheet",
                sheet_on_top,
                bytes_of(RED),
                Msg::Pressed("sheet"),
            ),
            (
                "a sheet under a dialog's dim",
                ALL,
                bytes_of(Color::from_rgb(RED.r * 0.56, RED.g * 0.56, RED.b * 0.56)),
                Msg::CloseModals,
            ),
        ] {
            let mut with = Rig::new(on_both_paths(|| stacked(layers)).remove(path_index).1);
            let mut without = Rig::new(
                on_both_paths(|| {
                    stacked(Layers {
                        toast: false,
                        ..layers
                    })
                })
                .remove(path_index)
                .1,
            );
            let seen = pixel_at(&without.frame(), on_toast);
            assert!(
                seen.iter().zip(beneath).all(|(a, b)| a.abs_diff(b) <= 1),
                "path {path_index}: premise: {what} is under the toast's place ({seen:?}, expected {beneath:?})"
            );
            assert_ne!(
                pixel_at(&with.frame(), on_toast),
                seen,
                "path {path_index}: {what} is drawn over the toast"
            );
            with.click_at(on_toast);
            assert_eq!(
                with.messages,
                Vec::<Msg>::new(),
                "path {path_index}: a click on the toast reached something under it ({what})"
            );
            without.click_at(on_toast);
            assert_eq!(
                without.messages,
                vec![answers],
                "path {path_index}: premise: {what} answers there without the toast"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// 0.68 tranche 2, commit G
// ---------------------------------------------------------------------------------------------------------------------------

/// **G17, the other half (C3-I-07): the menu backdrop is transparent over the page.** A page with a `context_menu` over it and the
/// same page alone draw the same bytes everywhere but the menu's own word, on both paths. Premises: the layout with the slot has the
/// backdrop (the id) and the one without has not, and the two frames differ at the menu's word, so the comparison sees a difference
/// where there is one.
#[test]
fn the_menu_backdrop_draws_nothing_over_the_page() {
    let with =
        on_both_paths(|| AppLayout::new(page()).context_menu(text("menu").into(), Msg::CloseMenus));
    let without = on_both_paths(|| AppLayout::new(page()));
    for ((path, w), (_, wo)) in with.into_iter().zip(without) {
        let (mut w, mut wo) = (Rig::new(w), Rig::new(wo));
        assert!(
            w.container_bounds("snora-menu-backdrop").is_some(),
            "{path}: the premise: the backdrop exists with the slot"
        );
        assert!(
            wo.container_bounds("snora-menu-backdrop").is_none(),
            "{path}: the premise: and not without it"
        );
        let word = w
            .text_runs()
            .iter()
            .find(|(t, _)| t == "menu")
            .expect("the menu's word")
            .1;
        let (fw, fo) = (w.frame(), wo.frame());
        let width = 800usize;
        let (mut inside, mut outside) = (0usize, 0usize);
        for (i, (x, y)) in fw.chunks(4).zip(fo.chunks(4)).enumerate() {
            let p = Point::new((i % width) as f32, (i / width) as f32);
            let near = Rectangle {
                x: word.x - 2.0,
                y: word.y - 2.0,
                width: word.width + 4.0,
                height: word.height + 4.0,
            };
            if x != y {
                if near.contains(p) {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
        }
        assert!(
            inside > 0,
            "{path}: the premise: the frames differ at the menu's word"
        );
        assert_eq!(
            outside, 0,
            "{path}: the menu's backdrop draws something over the page"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// Coverage tranche 4, commit 6
// ---------------------------------------------------------------------------------------------------------------------------

/// **P43, the engine half (A2-116): `snora::responsive_render` goes through `render`: no card, and `render`'s dim.** The book:
/// "`snora::responsive_render` renders through `snora::render` — the engine path, no card, no derived dim"
/// (`docs/src/guides/responsive.md`). A modal dialog through it: `snora-dialog-card` does not resolve, and the empty page pixel
/// under the dim is **143** in each channel (44 % black over the white page, as [`DIMMED`] writes out), the same as through
/// `snora::render`.
///
/// **What it would not catch:** a `responsive_render` that drew some other card without the identifier, and a dim that differs
/// from `render`'s only away from the one pixel read (the dim is one flat layer, so a difference would have to be a shape).
#[test]
fn the_engine_responsive_render_has_no_card_and_renders_dim() {
    let layout = || {
        AppLayout::new(page()).dialog(dialog(), snora::Closes::OutsideOrEscape(Msg::CloseModals))
    };
    let mut through_render = Rig::new(snora::render(layout()));
    let mut through_responsive = Rig::new(snora::responsive_render(move |_| layout()));
    assert!(
        through_responsive
            .container_bounds("snora-dialog-card")
            .is_none(),
        "snora::responsive_render drew the design path's dialog card"
    );
    let (r, w) = (px(&through_render.frame()), px(&through_responsive.frame()));
    assert!(
        r.iter().all(|c| c.abs_diff(DIMMED) <= 1),
        "premise: render's dim over white is {r:?}, 44 % is {DIMMED}"
    );
    assert_eq!(
        w, r,
        "snora::responsive_render's dim over the page is {w:?}, snora::render's is {r:?}"
    );
}

/// **P43, the design half (A2-117): `design::responsive_render(.., &tokens)` keeps the card and the dim derived from the tokens.**
/// The book: it "keeps the styled dialog card and token-derived modal dim that the engine-path function does not have"
/// (`responsive.md`). In every preset, drawn in the preset's own theme: `snora-dialog-card` resolves, and the empty page pixel under
/// the dim is `design::render`'s, which is the modal dim written out (44 % black over a light page, 44 % white over a dark one).
///
/// **Then the half a picture in the preset's own theme cannot show.** There the engine's dim, which picks its pole from the
/// *theme*, is the same color as the token-derived one, which picks it from the *tokens*: the two rules agree on every preset's
/// own theme (`render.rs`, `DimFill::FromTheme`). So each preset is drawn again **under the stock theme of the other darkness**
/// (`Theme::Dark` for a light preset, `Theme::Light` for a dark one), where the two rules disagree: there the design dim is still
/// the tokens' pole, 44 % over that theme's page, and the engine path's (`snora::responsive_render`) is the other pole. A design
/// `responsive_render` that drew the engine's dim passes the first half and fails this one.
///
/// **What it would not catch:** a dim derived from the tokens by another rule that picks the same pole (the alpha is read only
/// within 1 of 44 %), and a card that resolves but is styled wrongly (`the_design_dialog_card_and_dim_are_what_the_tokens_say_in_every_preset`
/// reads the card through `design::render`, not through this function).
#[cfg(feature = "design")]
#[test]
fn the_design_responsive_render_keeps_the_card_and_the_token_dim() {
    use iced::Theme;
    use snora::design::Color as DColor;
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let bytes = |c: iced::Color| {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    };
    // 44 % of `pole` (0 black, 1 white) over `page`, composited as the renderer does (a straight alpha blend).
    let dim_over = |pole: f32, page: iced::Color| {
        let over = |b: f32| pole * 0.44 + b * 0.56;
        bytes(iced::Color::from_rgb(
            over(page.r),
            over(page.g),
            over(page.b),
        ))
    };
    let layout = || {
        AppLayout::new(page()).dialog(dialog(), snora::Closes::OutsideOrEscape(Msg::CloseModals))
    };
    let pixel = |frame: &[u8]| px(frame);
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let bg = t.palette.background;
        let light_page = snora::design::contrast::contrast_ratio(bg, DColor::rgb(0.0, 0.0, 0.0))
            > snora::design::contrast::contrast_ratio(bg, DColor::rgb(1.0, 1.0, 1.0));
        let token_pole = if light_page { 0.0 } else { 1.0 };

        // In the preset's own theme.
        let own = snora::design::theme(t);
        let mut responsive = Rig::new(snora::design::responsive_render(move |_| layout(), t));
        if responsive.container_bounds("snora-dialog-card").is_none() {
            failures.push(format!(
                "{preset}: design::responsive_render drew no snora-dialog-card"
            ));
        }
        let mut direct = Rig::new(snora::design::render(layout(), t));
        let (got, want_render) = (
            pixel(&responsive.frame_scaled(&own, 1.0)),
            pixel(&direct.frame_scaled(&own, 1.0)),
        );
        let want = dim_over(token_pole, iced::Color::from_rgb(bg.r, bg.g, bg.b));
        if !near(want_render, want) {
            failures.push(format!(
                "{preset}: premise: design::render's dim is {want_render:?}, the modal dim over the background is {want:?}"
            ));
        }
        if got != want_render {
            failures.push(format!(
                "{preset}: design::responsive_render's dim is {got:?}, design::render's is {want_render:?}"
            ));
        }

        // Under the stock theme of the other darkness: the tokens' pole and the theme's differ.
        let other = if light_page {
            Theme::Dark
        } else {
            Theme::Light
        };
        let page_bg = other.palette().background;
        let theme_pole = if light_page { 1.0 } else { 0.0 };
        let mut design_rig = Rig::new(snora::design::responsive_render(move |_| layout(), t));
        let mut engine_rig = Rig::new(snora::responsive_render(move |_| layout()));
        let (design_dim, engine_dim) = (
            pixel(&design_rig.frame_scaled(&other, 1.0)),
            pixel(&engine_rig.frame_scaled(&other, 1.0)),
        );
        let (want_design, want_engine) =
            (dim_over(token_pole, page_bg), dim_over(theme_pole, page_bg));
        if !near(engine_dim, want_engine) {
            failures.push(format!(
                "{preset} under {other:?}: premise: the engine path's dim is {engine_dim:?}, the theme's pole over its page is {want_engine:?}"
            ));
        }
        if !near(design_dim, want_design) {
            failures.push(format!(
                "{preset} under {other:?}: design::responsive_render's dim is {design_dim:?}; derived from the tokens it is {want_design:?} (the engine's, from the theme, is {want_engine:?})"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}
