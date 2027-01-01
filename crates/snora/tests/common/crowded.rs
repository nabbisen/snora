//! **Crowded scenes** (RFC-159 R-4): for every snora surface that holds several things, more than fits.
//!
//! Unit 0 measured these (1560 cells) with a throwaway probe; this is the catalogue it drew, kept. Each `Surface` is a scene built for
//! the design path (`Some(tokens)`) or the engine path (`None`), in a direction. **A scene is crowded on purpose**: a dialog of 300
//! words, a side bar of 16 items, a context menu of 40, a sheet of 40 buttons, a page of 30 buttons.
//!
//! `Kind` says what a scene's author may expect of it: `Kept` surfaces are snora's own and keep **every Tab stop** (the surface scrolls,
//! wraps or shows what does not fit), and `Own` ones are an application's own layout, where all snora can promise is that **nothing
//! unseen is a Tab stop** (R-3).
#![allow(dead_code)]

use super::removal::Rig;
use super::sweep::{self, Msg};
use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Length, Padding, Size};
use snora::design::{TextScale, Tokens, button, card, widget as dw};
use snora::widget::SideBarLabels;
use snora::{
    AppLayout, Dialog, Icon, LayoutDirection, Sheet, SheetEdge, SideBar, SideBarItem, Toast,
    ToastIntent,
};

pub const STEPS: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];
pub const WINDOWS: [Size; 2] = [Size::new(800.0, 600.0), Size::new(480.0, 640.0)];

pub fn tokens(step: f32) -> &'static Tokens {
    static CACHE: std::sync::OnceLock<Vec<&'static Tokens>> = std::sync::OnceLock::new();
    let all = CACHE.get_or_init(|| {
        STEPS
            .iter()
            .map(|s| {
                let scale = *TextScale::ALL
                    .iter()
                    .find(|x| (x.factor() - s).abs() < 0.001)
                    .unwrap();
                &*Box::leak(Box::new(Tokens::light().with_text_scale(scale)))
            })
            .collect()
    });
    all[STEPS
        .iter()
        .position(|s| (*s - step).abs() < 0.001)
        .unwrap()]
}

pub type El = Element<'static, Msg>;
/// `None` is the engine path, `Some` the design path.
pub type T = Option<&'static Tokens>;

fn words(n: usize) -> String {
    "The quick brown fox jumps over the lazy dog and keeps running past the edge. "
        .repeat(n.div_ceil(14))
}

fn ctl(t: T, label: &str, d: LayoutDirection) -> El {
    match t {
        Some(t) => button::secondary(t, label.to_owned(), Msg::Go).into(),
        None => snora::control(text(label.to_owned()), d)
            .on_press(Msg::Go)
            .into(),
    }
}

fn page_of(t: T, l: AppLayout<El, Msg>) -> El {
    match t {
        Some(t) => snora::design::render(l, t),
        None => snora::render(l),
    }
}

fn body_text(t: T, s: String) -> El {
    match t {
        Some(t) => text(s).size(t.typography.body.size).into(),
        None => text(s).into(),
    }
}

fn title_text(t: T, s: &str) -> El {
    match t {
        Some(t) => text(s.to_owned()).size(t.typography.title.size).into(),
        None => text(s.to_owned()).size(24).into(),
    }
}

pub fn rig_for(
    make: &dyn Fn(T, LayoutDirection) -> El,
    engine: bool,
    step: f32,
    d: LayoutDirection,
    w: Size,
) -> Rig<Msg> {
    if engine {
        Rig::sized_hosted(make(None, d), w, 16.0 * step)
    } else {
        Rig::sized(make(Some(tokens(step)), d), w)
    }
}

/// What a scene's author may expect of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A snora surface: it keeps **every Tab stop** it has when there is room.
    Kept,
    /// An application's own layout, or a snora strip whose content is the application's (a footer of many lines), or a surface that shows
    /// only what fits and counts the rest (the toast stack): **nothing unseen is a Tab stop**, and that is all snora promises (R-3).
    Own,
}

pub struct Surface {
    pub name: String,
    pub make: Box<dyn Fn(T, LayoutDirection) -> El>,
    pub kind: Kind,
}

fn s(name: impl Into<String>, make: impl Fn(T, LayoutDirection) -> El + 'static) -> Surface {
    Surface {
        name: name.into(),
        make: Box::new(make),
        kind: Kind::Kept,
    }
}

// ---- the surfaces ----------------------------------------------------------------------------------------------------------------

fn rail(n: u8) -> SideBar<Msg, u8> {
    SideBar {
        items: (0..n)
            .map(|i| SideBarItem {
                view_id: i,
                icon: Icon::Text(format!("{}", i + 1)),
                tooltip: [
                    "Home", "Files", "Search", "Reports", "People", "Calendar", "Messages",
                    "Plugins", "Settings", "Help", "Billing", "Teams", "Audit", "Export",
                    "Imports", "Archive",
                ][i as usize % 16]
                    .into(),
                on_press: Msg::Go,
            })
            .collect(),
        active: 0,
    }
}

fn dialog_of(t: T, d: LayoutDirection, content: El) -> El {
    page_of(
        t,
        AppLayout::new(sweep::page())
            .dialog(
                Dialog::new(content),
                snora::Closes::OutsideOrEscape(Msg::Go),
            )
            .direction(d),
    )
}

fn confirm(t: T, d: LayoutDirection, n_words: usize, width: Length) -> El {
    let body = column![
        title_text(t, "Delete these files?"),
        body_text(t, words(n_words)),
        ctl(t, "Delete", d),
        ctl(t, "Cancel", d)
    ]
    .spacing(12);
    dialog_of(t, d, container(body).width(width).into())
}

pub fn surfaces() -> Vec<Surface> {
    let mut v: Vec<Surface> = Vec::new();
    // The dialog: the RFC's own case (words), a dialog of many choices, one of a radio group, and the dialogs that already scroll.
    for n in [20usize, 56, 112, 300] {
        v.push(s(format!("dialog {n} words"), move |t, d| {
            confirm(t, d, n, Length::Fixed(360.0))
        }));
    }
    v.push(s("dialog 12 buttons", |t, d| {
        let mut col = column![title_text(t, "Pick one")].spacing(8);
        for i in 0..12 {
            col = col.push(ctl(t, &format!("Choice number {i}"), d));
        }
        dialog_of(t, d, container(col).width(Length::Fixed(360.0)).into())
    }));
    v.push(s("dialog radio group of 20", |t, d| {
        let options: Vec<String> = (0..20).map(|i| format!("Option {i}")).collect();
        let g: El = match t {
            Some(t) => {
                snora::design::radio_group(t, options, Some(&"Option 0".to_owned()), |_| Msg::Go, d)
                    .into()
            }
            None => {
                snora::radio_group(options, Some(&"Option 0".to_owned()), |_| Msg::Go, d).into()
            }
        };
        dialog_of(
            t,
            d,
            container(column![title_text(t, "Pick one"), g, ctl(t, "Done", d)].spacing(8))
                .width(Length::Fixed(360.0))
                .into(),
        )
    }));
    // Content that already scrolls: the guide's workaround (words in a `scrollable` of a fixed height, buttons outside it).
    for n in [20usize, 300] {
        v.push(s(
            format!("dialog own scroll (fixed 240 px) {n} words, buttons outside"),
            move |t, d| {
                let msg = scrollable(body_text(t, words(n))).height(Length::Fixed(240.0));
                let body = column![
                    title_text(t, "Delete these files?"),
                    msg,
                    ctl(t, "Delete", d),
                    ctl(t, "Cancel", d)
                ]
                .spacing(12);
                dialog_of(t, d, container(body).width(Length::Fixed(360.0)).into())
            },
        ));
    }
    v.push(s(
        "dialog own scroll (fixed 400 px) 300 words, buttons outside",
        |t, d| {
            let msg = scrollable(body_text(t, words(300))).height(Length::Fixed(400.0));
            let body = column![
                title_text(t, "Delete these files?"),
                msg,
                ctl(t, "Delete", d),
                ctl(t, "Cancel", d)
            ]
            .spacing(12);
            dialog_of(t, d, container(body).width(Length::Fixed(360.0)).into())
        },
    ));
    v.push(s(
        "dialog fill-height content, 300 words, no scroll area",
        |t, d| {
            let body = column![
                title_text(t, "Delete these files?"),
                body_text(t, words(300)),
                iced::widget::space::vertical(),
                ctl(t, "Delete", d),
                ctl(t, "Cancel", d)
            ]
            .spacing(12);
            dialog_of(
                t,
                d,
                container(body)
                    .width(Length::Fixed(360.0))
                    .height(Length::Fill)
                    .into(),
            )
        },
    ));
    v.push(s(
        "dialog wider than the window's 480 px, 300 words",
        |t, d| confirm(t, d, 300, Length::Fixed(600.0)),
    ));
    // Content that fills the height: a column with a `Fill` scroll area and the buttons beneath it.
    v.push(s(
        "dialog fill-height content with a Fill scroll area",
        |t, d| {
            let msg = scrollable(body_text(t, words(300))).height(Length::Fill);
            let body = column![
                title_text(t, "Delete these files?"),
                msg,
                ctl(t, "Delete", d),
                ctl(t, "Cancel", d)
            ]
            .spacing(12);
            dialog_of(
                t,
                d,
                container(body)
                    .width(Length::Fixed(360.0))
                    .height(Length::Fill)
                    .into(),
            )
        },
    ));
    v.push(s(
        "dialog fill-height content, no scroll area, short text",
        |t, d| {
            let body = column![
                title_text(t, "Delete these files?"),
                body_text(t, words(14)),
                iced::widget::space::vertical(),
                ctl(t, "Delete", d),
                ctl(t, "Cancel", d)
            ]
            .spacing(12);
            dialog_of(
                t,
                d,
                container(body)
                    .width(Length::Fixed(360.0))
                    .height(Length::Fill)
                    .into(),
            )
        },
    ));
    // The side bar, in each form.
    for (name, labels) in [
        ("beneath", SideBarLabels::Beneath),
        ("beside", SideBarLabels::Beside),
        ("tooltip", SideBarLabels::Tooltip),
    ] {
        for n in [6u8, 10, 16] {
            v.push(s(format!("side bar {name} n={n}"), move |t, d| {
                let side: El = match t {
                    Some(t) => dw::app_side_bar_with(t, rail(n), d, labels),
                    None => snora::widget::app_side_bar_with(rail(n), d, labels),
                };
                page_of(t, AppLayout::new(sweep::page()).side_bar(side).direction(d))
            }));
        }
    }
    // The footer: a row of buttons (width), and a stack of lines (height).
    v.push(s("footer row of 14 buttons", |t, d| {
        let mut r = row![].spacing(8);
        for i in 0..14 {
            r = r.push(ctl(t, &format!("Action {i}"), d));
        }
        let f: El = match t {
            Some(t) => dw::app_footer(t, r.into(), d),
            None => snora::widget::app_footer(r.into(), d),
        };
        page_of(t, AppLayout::new(sweep::page()).footer(f).direction(d))
    }));
    v.push(s("footer column of 14 lines", |t, d| {
        let mut r = column![].spacing(4);
        for i in 0..14 {
            r = r.push(ctl(t, &format!("Footer line {i}"), d));
        }
        let f: El = match t {
            Some(t) => dw::app_footer(t, r.into(), d),
            None => snora::widget::app_footer(r.into(), d),
        };
        page_of(t, AppLayout::new(sweep::page()).footer(f).direction(d))
    }));
    // A header menu open with 40 items; a context menu with 40; a sheet with 40 buttons.
    v.push(s("header menu open, 40 items", |t, d| {
        let menu = sweep::menu(0, "File", 40);
        match t {
            Some(t) => {
                let h = dw::app_header(
                    t,
                    "App title",
                    vec![menu],
                    &sweep::ON_MENU,
                    Some(&0u8),
                    None,
                    d,
                );
                snora::design::render(AppLayout::new(sweep::page()).header(h).direction(d), t)
            }
            None => {
                let h = snora::widget::app_header(
                    "App title",
                    vec![menu],
                    &sweep::ON_MENU,
                    Some(&0u8),
                    None,
                    d,
                );
                snora::render(AppLayout::new(sweep::page()).header(h).direction(d))
            }
        }
    }));
    v.push(s("context menu, 40 items, at (300, 200)", |t, d| {
        let m = snora::widget::render_menu(sweep::menu(0, "Edit", 40), &sweep::ON_MENU, true, d);
        let at = container(m).padding(Padding {
            top: 200.0,
            left: 300.0,
            ..Padding::ZERO
        });
        page_of(
            t,
            AppLayout::new(sweep::page())
                .context_menu(at.into(), Msg::Go)
                .direction(d),
        )
    }));
    for (n, edge) in [("bottom", SheetEdge::Bottom), ("end", SheetEdge::End)] {
        v.push(s(format!("sheet {n}, 40 buttons"), move |t, d| {
            let mut col = column![].spacing(6);
            for i in 0..40 {
                col = col.push(ctl(t, &format!("Sheet button {i}"), d));
            }
            page_of(
                t,
                AppLayout::new(sweep::page())
                    .sheet(
                        Sheet::new(col.padding(12).into()).at(edge),
                        snora::Closes::OutsideOrEscape(Msg::Go),
                    )
                    .direction(d),
            )
        }));
    }
    // Toasts: eight at once.
    v.push(s("toast stack of 8", |t, d| {
        let toasts: Vec<Toast<Msg>> = (0..8)
            .map(|i| {
                Toast::new(
                    i,
                    ToastIntent::Info,
                    format!("Saved {i}"),
                    "Every device now has the same copy of the document.",
                    Msg::Go,
                )
            })
            .collect();
        page_of(t, AppLayout::new(sweep::page()).toasts(toasts).direction(d))
    }));
    // The page under toasts that are long (RFC-160 R-4): the toast stack stands aside from the control the keyboard is on, in every window and
    // at every text size. (An application's own page: the buttons it has are the application's.)
    v.push(s(
        "page of 30 buttons under a long toast (an application's own layout)",
        |t, d| {
            let mut col = column![].spacing(6);
            for i in 0..30 {
                col = col.push(ctl(t, &format!("Page button {i}"), d));
            }
            let toasts = vec![
                Toast::new(
                    0,
                    ToastIntent::Error,
                    "Could not save the report",
                    words(80),
                    Msg::Go,
                )
                .persistent(),
            ];
            page_of(t, AppLayout::new(col.into()).toasts(toasts).direction(d))
        },
    ));
    v.push(s(
        "page of 8 buttons under 3 long toasts at the bottom (an application's own layout)",
        |t, d| {
            let mut col = column![].spacing(6);
            for i in 0..8 {
                col = col.push(ctl(t, &format!("Page button {i}"), d));
            }
            let toasts: Vec<Toast<Msg>> = (0..3)
                .map(|i| {
                    Toast::new(
                        i,
                        ToastIntent::Error,
                        format!("Could not save {i}"),
                        words(40),
                        Msg::Go,
                    )
                    .persistent()
                })
                .collect();
            page_of(
                t,
                AppLayout::new(col.into())
                    .toasts(toasts)
                    .toast_position(snora::ToastPosition::BottomStart)
                    .direction(d),
            )
        },
    ));
    // A card of 20 controls in the page, a notice, a radio group of 30 and a list in the page.
    v.push(s("card of 20 buttons in the page", |t, d| {
        let mut col = column![].spacing(6);
        for i in 0..20 {
            col = col.push(ctl(t, &format!("Card button {i}"), d));
        }
        let card_el: El = match t {
            Some(t) => card::raised(t, col),
            None => container(col).padding(12).into(),
        };
        page_of(t, AppLayout::new(card_el).direction(d))
    }));
    v.push(s("radio group of 30 in the page", |t, d| {
        let options: Vec<String> = (0..30).map(|i| format!("Option {i}")).collect();
        let g: El = match t {
            Some(t) => {
                snora::design::radio_group(t, options, Some(&"Option 0".to_owned()), |_| Msg::Go, d)
                    .into()
            }
            None => {
                snora::radio_group(options, Some(&"Option 0".to_owned()), |_| Msg::Go, d).into()
            }
        };
        page_of(t, AppLayout::new(g).direction(d))
    }));
    v.push(s("select open, 40 options", |t, d| {
        let options: Vec<String> = (0..40).map(|i| format!("Choice {i}")).collect();
        let g: El = match t {
            Some(t) => {
                snora::design::select(t, options, Some(&"Choice 0".to_owned()), |_| Msg::Go, d)
                    .opened(true)
                    .on_open_change(|_| Msg::Go)
                    .into()
            }
            None => snora::select(options, Some(&"Choice 0".to_owned()), |_| Msg::Go, d)
                .opened(true)
                .on_open_change(|_| Msg::Go)
                .into(),
        };
        page_of(
            t,
            AppLayout::new(container(g).padding(40).into()).direction(d),
        )
    }));
    v.push(s("list of 40 rows in the page", |t, d| {
        let l = snora::list(0..40u32, |i| *i, move |i| ctl(t, &format!("Row {i}"), d));
        page_of(t, AppLayout::new(l.into()).direction(d))
    }));
    v.push(s(
        "page of 30 buttons (an application's own layout)",
        |t, d| {
            let mut col = column![].spacing(6);
            for i in 0..30 {
                col = col.push(ctl(t, &format!("Page button {i}"), d));
            }
            page_of(t, AppLayout::new(col.into()).direction(d))
        },
    ));
    for n in [6usize, 10, 14] {
        v.push(s(
            format!("context menu, {n} items, at (300, 200)"),
            move |t, d| {
                let m = snora::widget::render_menu(
                    sweep::menu(0, "Edit", n as u8),
                    &sweep::ON_MENU,
                    true,
                    d,
                );
                let at = container(m).padding(Padding {
                    top: 200.0,
                    left: 300.0,
                    ..Padding::ZERO
                });
                page_of(
                    t,
                    AppLayout::new(sweep::page())
                        .context_menu(at.into(), Msg::Go)
                        .direction(d),
                )
            },
        ));
    }
    // **20 tabs, and that is the limit this scene holds** (review of Unit 3, C-2): the tab bar wraps its tabs onto further rows, so nothing
    // is squeezed, but a bar of many tabs is taller than the window and its last rows are below the window's edge. Measured in every
    // cell of this sweep: 8, 12, 16 and 20 tabs are whole everywhere, 24 lose 2 to 4 at 175 and 200 % in 480 x 640. The limit is the
    // owner's to rule on (a recorded limit); the scene is not made to pass by being smaller than it is.
    v.push(s("tab bar of 20 tabs", |t, d| {
        let bar = snora::TabBar {
            tabs: (0..20u8)
                .map(|i| snora::Tab {
                    id: i,
                    label: format!("Section {i}"),
                    icon: None,
                })
                .collect(),
            active: 0,
        };
        let el: El = match t {
            Some(t) => dw::app_tab_bar(t, bar, &sweep::ON_TAB, d),
            None => snora::widget::app_tab_bar(bar, &sweep::ON_TAB, d),
        };
        page_of(t, AppLayout::new(el).direction(d))
    }));
    // Notices and tab bar, for completeness (their trouble is mostly width).
    v.push(s(
        "notice with a long message, an action and a dismiss",
        |t, d| match t {
            Some(t) => {
                let n = snora::design::notice::Notice::new(
                    t,
                    snora::design::Tone::Warning,
                    words(28),
                    d,
                )
                .action("Open the settings page", Msg::Go)
                .dismiss(Msg::Go)
                .render();
                page_of(Some(t), AppLayout::new(n).direction(d))
            }
            None => page_of(
                None,
                AppLayout::new(ctl(None, "(no engine notice)", d)).direction(d),
            ),
        },
    ));
    for surface in &mut v {
        surface.kind = kind_of(&surface.name);
    }
    v
}

/// What each scene is held to (see [`Kind`]). **A scene not named here is `Kept`**: a snora surface that keeps every Tab stop.
fn kind_of(name: &str) -> Kind {
    match name {
        // An application's own layout: nothing snora draws is crowded here; R-3 is all there is.
        "card of 20 buttons in the page"
        | "list of 40 rows in the page"
        | "page of 30 buttons under a long toast (an application's own layout)"
        | "page of 8 buttons under 3 long toasts at the bottom (an application's own layout)"
        | "page of 30 buttons (an application's own layout)" => Kind::Own,
        // A strip of snora's whose content is the application's: 14 lines in a footer give the last of them no room. **Not named by the RFC**
        // (R-1 is the dialog, R-2 the side bar): a question in the Unit 3 README.
        "footer column of 14 lines" => Kind::Own,
        // The stack shows what fits (at most five, fewer in a short window) and counts the rest: how many stops there are depends on the room.
        "toast stack of 8" => Kind::Own,
        // A row of buttons in the footer is the application's own row, and it can wrap (`Row::wrap`): snora promises that nothing unseen is a
        // Tab stop (R-3), and no more (review of Unit 3, C-3).
        "footer row of 14 buttons" => Kind::Own,
        _ => Kind::Kept,
    }
}
