//! RFC-158: every name is shown whole, and a name never takes the room of what comes after it.
//!
//! > **Every name snora draws is shown whole. It breaks between words, and inside a word only when it must. It never takes the room of
//! > what comes after it.**
//!
//! Unit 0 measured 1740 cells on `origin/main` and found a name cut in 654 and something beside it out of the window in 482. This is
//! that grid as a guard, at a size that runs in seconds: **a surface, on one path (engine `snora::widget`, design `snora::design`),
//! in one direction, at one of the five text steps, in a window 320, 480 or 800 px wide, with one name** (one 66-character word, ordinary
//! words, or a Japanese sentence, which has no spaces and which the shaper breaks anywhere).
//!
//! What is read, and how (laid out by iced's own interface, as the page is, inside `Inert`):
//! - **cut:** the name's laid-out run is shorter than the same text shown whole (the run's own string, at the size the surface drew it, in
//!   a box as wide as the run, broken inside a word when it must). A word wider than its box that `Wrapping::Word` did not break leaves
//!   exactly this difference.
//! - **gone:** a text beside the name, or a control, under 2 px inside the window.
//! - **squeezed:** a text beside the name narrower than it is when nothing competes for the room.
//!
//! The reading is first shown able to see each (`the_reading_sees_what_it_looks_for`): a planted cut, a planted vanished neighbor, and the
//! cases that must read clean.

#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::{Rig, answered};
use iced::widget::{container, row, text};
use iced::{Element, Length, Rectangle, Size};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TextScale, Tokens, Tone, button, chip, notice::Notice, progress};
use snora::{BreadcrumbAction, Crumb, Menu, MenuAction, MenuItem, Tab, TabAction, TabBar};
use snora_interaction::Inert;

#[derive(Clone, Debug, PartialEq)]
enum M {
    Go,
    #[allow(dead_code)]
    Menu(MenuAction<u8, u8>),
    #[allow(dead_code)]
    Crumb(BreadcrumbAction<u8>),
    #[allow(dead_code)]
    Tab(TabAction<u8>),
}
static ON_MENU: fn(MenuAction<u8, u8>) -> M = M::Menu;
static ON_CRUMB: fn(BreadcrumbAction<u8>) -> M = M::Crumb;
static ON_TAB: fn(TabAction<u8>) -> M = M::Tab;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Path {
    Engine,
    Design,
}

/// One cell's inputs.
#[derive(Clone, Copy)]
struct Cx {
    path: Path,
    dir: LayoutDirection,
    tokens: &'static Tokens,
    name: &'static str,
    scale: TextScale,
}

const LONG: &str = "Konfigurationsverwaltungsoberflaechenkonfiguration_2026_final.toml";
const PROSE: &str = "Quarterly results for the northern region, second revision";
/// A Japanese sentence: no spaces, so a rule that splits on white space takes it for one word.
const JA: &str = "変更内容を共有フォルダーに保存しました。オンラインになったときに送信されます。";
const WINDOWS: [f32; 3] = [320.0, 480.0, 800.0];
const HEIGHT: f32 = 1200.0;
const WIDE: f32 = 4000.0;
const SENTENCE_ACTION: &str = "Open the settings page";
const SHORT_ACTION: &str = "Retry";
/// The message the architect measured (RFC-158 Unit 0 review): 82 characters.
const MESSAGE: &str =
    "Your changes were saved to the shared folder and will be sent when you are online.";
const SHORT_MESSAGE: &str = "Your changes were saved.";
const KINDS: [(&str, &str); 3] = [("word", LONG), ("words", PROSE), ("ja", JA)];

fn leak<T>(v: T) -> &'static T {
    Box::leak(Box::new(v))
}

fn tokens_at(scale: TextScale) -> &'static Tokens {
    use std::sync::Mutex;
    static CACHE: Mutex<Vec<(u16, &'static Tokens)>> = Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, t)) = cache.iter().find(|(p, _)| *p == scale.percent()) {
        return t;
    }
    let t = leak(Tokens::light().with_text_scale(scale));
    cache.push((scale.percent(), t));
    t
}

fn menu(id: u8, label: &'static str, item: &'static str) -> Menu<u8, u8> {
    Menu {
        id,
        label: label.into(),
        icon: None,
        items: vec![MenuItem {
            menu_id: id,
            id: 0,
            label: item.into(),
            icon: None,
        }],
    }
}

fn end_control(dir: LayoutDirection) -> Element<'static, M> {
    snora::control(text("End"), dir).on_press(M::Go).into()
}

fn header(
    cx: &Cx,
    menus: Vec<Menu<u8, u8>>,
    title: &'static str,
    active: Option<&u8>,
) -> Element<'static, M> {
    match cx.path {
        Path::Engine => snora::widget::app_header(
            title,
            menus,
            &ON_MENU,
            active,
            Some(end_control(cx.dir)),
            cx.dir,
        ),
        Path::Design => snora::design::widget::app_header(
            cx.tokens,
            title,
            menus,
            &ON_MENU,
            active,
            Some(end_control(cx.dir)),
            cx.dir,
        ),
    }
}

fn two_menus() -> Vec<Menu<u8, u8>> {
    vec![menu(0, "File", "Open"), menu(1, "Edit", "Undo")]
}

fn crumbs(cx: &Cx, trail: Vec<Crumb<u8>>) -> Element<'static, M> {
    match cx.path {
        Path::Engine => snora::widget::app_breadcrumb(trail, &ON_CRUMB, cx.dir),
        Path::Design => snora::design::widget::app_breadcrumb(cx.tokens, trail, &ON_CRUMB, cx.dir),
    }
}

fn tabs(cx: &Cx, names: [&'static str; 3]) -> Element<'static, M> {
    let bar = TabBar {
        tabs: names
            .iter()
            .enumerate()
            .map(|(i, l)| Tab {
                id: i as u8,
                label: (*l).to_owned(),
                icon: None,
            })
            .collect(),
        active: 0,
    };
    match cx.path {
        Path::Engine => snora::widget::app_tab_bar(bar, &ON_TAB, cx.dir),
        Path::Design => snora::design::widget::app_tab_bar(cx.tokens, bar, &ON_TAB, cx.dir),
    }
}

/// How a surface is built, and what is beside its name.
struct Surface {
    key: &'static str,
    engine: bool,
    /// What else the surface holds, by the text it draws: each must stay at least 2 px wide and inside the window.
    neighbors: &'static [&'static str],
    /// Whether the name is drawn in bold (the header's title), for the plain text it is compared with.
    bold: bool,
    /// A parent narrower than the window, in px (a chip in a narrow parent), or 0.
    parent: f32,
    /// Names beside the three kinds this surface is also read with.
    extra: &'static [(&'static str, &'static str)],
    /// What is beside the name is prose that may wrap in a narrow window: it is read for being gone, not for being narrower.
    wraps: bool,
    build: fn(&Cx) -> Element<'static, M>,
}

fn s(
    key: &'static str,
    neighbors: &'static [&'static str],
    build: fn(&Cx) -> Element<'static, M>,
) -> Surface {
    Surface {
        key,
        engine: false,
        neighbors,
        bold: false,
        parent: 0.0,
        extra: &[],
        wraps: false,
        build,
    }
}

impl Surface {
    fn both(mut self) -> Self {
        self.engine = true;
        self
    }
    fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    fn parent(mut self, px: f32) -> Self {
        self.parent = px;
        self
    }
    fn extra(mut self, extra: &'static [(&'static str, &'static str)]) -> Self {
        self.extra = extra;
        self
    }
    fn wraps(mut self) -> Self {
        self.wraps = true;
        self
    }
}

/// The surfaces whose name is cut today by a long word, in the order of RFC-158 F-1, with the two the architect asked to be measured
/// beyond Unit 0's: five menus and no menus, seven crumbs, and a notice with a title line.
fn surfaces() -> Vec<Surface> {
    vec![
        s("header: the title", &["File", "Edit", "End"], |cx| {
            header(cx, two_menus(), cx.name, None)
        })
        .both()
        .bold(),
        s(
            "header: a menu's title",
            &["Workspace", "Edit", "End"],
            |cx| {
                header(
                    cx,
                    vec![menu(0, cx.name, "Open"), menu(1, "Edit", "Undo")],
                    "Workspace",
                    None,
                )
            },
        )
        .both(),
        s(
            "header: a menu's item (menu open)",
            &["Workspace", "End"],
            |cx| {
                header(
                    cx,
                    vec![menu(0, "File", cx.name)],
                    "Workspace",
                    Some(leak(0u8)),
                )
            },
        )
        .both(),
        s(
            "header: five menus",
            &["File", "Edit", "View", "Tools", "Help", "End"],
            |cx| {
                header(
                    cx,
                    vec![
                        menu(0, "File", "Open"),
                        menu(1, "Edit", "Undo"),
                        menu(2, "View", "Zoom"),
                        menu(3, "Tools", "Check"),
                        menu(4, "Help", "About"),
                    ],
                    cx.name,
                    None,
                )
            },
        )
        .both()
        .bold(),
        s("header: no menus", &["End"], |cx| {
            header(cx, Vec::new(), cx.name, None)
        })
        .both()
        .bold(),
        s("breadcrumb: the first crumb", &["Projects", "Here"], |cx| {
            crumbs(
                cx,
                vec![
                    Crumb::ancestor(0u8, cx.name),
                    Crumb::ancestor(1, "Projects"),
                    Crumb::leaf(2, "Here"),
                ],
            )
        })
        .both(),
        s("breadcrumb: a middle crumb", &["Root", "Here"], |cx| {
            crumbs(
                cx,
                vec![
                    Crumb::ancestor(0u8, "Root"),
                    Crumb::ancestor(1, cx.name),
                    Crumb::leaf(2, "Here"),
                ],
            )
        })
        .both(),
        s(
            "breadcrumb: the last crumb (the page the reader is on)",
            &["Root", "Projects"],
            |cx| {
                crumbs(
                    cx,
                    vec![
                        Crumb::ancestor(0u8, "Root"),
                        Crumb::ancestor(1, "Projects"),
                        Crumb::leaf(2, cx.name),
                    ],
                )
            },
        )
        .both(),
        s(
            "breadcrumb: seven crumbs",
            &["Root", "Projects", "Archive", "2026", "Reports", "Here"],
            |cx| {
                crumbs(
                    cx,
                    vec![
                        Crumb::ancestor(0u8, "Root"),
                        Crumb::ancestor(1, "Projects"),
                        Crumb::ancestor(2, "Archive"),
                        Crumb::ancestor(3, "2026"),
                        Crumb::ancestor(4, "Reports"),
                        Crumb::ancestor(5, cx.name),
                        Crumb::leaf(6, "Here"),
                    ],
                )
            },
        )
        .both(),
        s("tab bar: a tab", &["Overview", "Members"], |cx| {
            tabs(cx, ["Overview", cx.name, "Members"])
        })
        .both(),
        s("button: primary", &[], |cx| {
            button::primary(cx.tokens, cx.name, M::Go).into()
        }),
        s("button: secondary", &[], |cx| {
            button::secondary(cx.tokens, cx.name, M::Go).into()
        }),
        s("button: ghost", &[], |cx| {
            button::ghost(cx.tokens, cx.name, M::Go).into()
        }),
        s("button: danger", &[], |cx| {
            button::danger(cx.tokens, cx.name, M::Go).into()
        }),
        s("chip: tag", &[], |cx| chip::tag(cx.tokens, cx.name)),
        s("chip: filter", &[], |cx| {
            chip::filter(cx.tokens, cx.name, false, M::Go, cx.dir).into()
        }),
        s("chip: removable", &[], |cx| {
            chip::removable(cx.tokens, cx.name, false, M::Go, M::Go, cx.dir).into()
        }),
        s("chip: removable in a 140 px parent", &[], |cx| {
            chip::removable(cx.tokens, cx.name, false, M::Go, M::Go, cx.dir).into()
        })
        .parent(140.0),
        s("progress: the label", &[], |cx| {
            progress::row(cx.tokens, cx.name, Some(0.42), Tone::Info, cx.dir)
        }),
        s(
            "notice: the action button's label",
            &[SHORT_MESSAGE],
            |cx| {
                Notice::new(cx.tokens, Tone::Info, SHORT_MESSAGE, cx.dir)
                    .action(cx.name, M::Go)
                    .dismiss(M::Go)
                    .render()
            },
        )
        .extra(&[
            ("action-sentence", SENTENCE_ACTION),
            ("action-short", SHORT_ACTION),
        ])
        .wraps(),
        s(
            "notice: the message (with an action and a dismiss button)",
            &[SENTENCE_ACTION],
            |cx| {
                Notice::new(cx.tokens, Tone::Info, cx.name, cx.dir)
                    .action(SENTENCE_ACTION, M::Go)
                    .dismiss(M::Go)
                    .render()
            },
        )
        .extra(&[("message", MESSAGE)])
        .wraps(),
        s("notice: the title line", &[SENTENCE_ACTION], |cx| {
            Notice::new(cx.tokens, Tone::Info, SHORT_MESSAGE, cx.dir)
                .title(cx.name)
                .action(SENTENCE_ACTION, M::Go)
                .dismiss(M::Go)
                .render()
        })
        .wraps(),
    ]
}

// ---- reading ------------------------------------------------------------------------------------------------------------------

struct Read {
    runs: Vec<(String, Rectangle)>,
    targets: Vec<Rectangle>,
}

fn host_for(cx: &Cx) -> f32 {
    match cx.path {
        Path::Engine => 16.0 * cx.scale.factor(),
        Path::Design => 16.0,
    }
}

/// The page puts what it holds inside `Inert` (the tracker that takes focus off a pressed control and gives it back), so a test lays
/// it out there too.
fn page(el: Element<'static, M>) -> Element<'static, M> {
    Inert::new(el, false).into()
}

fn read(cx: &Cx, el: Element<'static, M>, width: f32) -> Read {
    let mut rig = Rig::sized_hosted(page(el), Size::new(width, HEIGHT), host_for(cx));
    let runs = rig.text_runs();
    let targets = rig.targets().into_iter().map(|t| t.bounds).collect();
    Read { runs, targets }
}

fn find<'a>(runs: &'a [(String, Rectangle)], name: &str) -> Option<&'a Rectangle> {
    runs.iter().find(|(s, _)| s.contains(name)).map(|(_, b)| b)
}

fn run_with<'a>(runs: &'a [(String, Rectangle)], name: &str) -> Option<(&'a str, &'a Rectangle)> {
    runs.iter()
        .find(|(s, _)| s.contains(name))
        .map(|(s, b)| (s.as_str(), b))
}

/// How much of `b` lies inside a window of `w` px (horizontally), never negative.
fn inside(b: &Rectangle, w: f32) -> f32 {
    ((b.x + b.width).min(w) - b.x.max(0.0)).max(0.0)
}

/// How many lines the run's **own text** takes when every character is shown: the same text, at the size the surface drew it (read from
/// the one-line run: iced's line is 1.3 times the size), in a box as wide as the run, broken inside a word when it must, in bold where
/// the surface is. A run with fewer lines than that has lost something.
fn whole_lines(bold: bool, cx: &Cx, content: &str, one_line_height: f32, run_width: f32) -> f32 {
    use iced::widget::text::Wrapping::WordOrGlyph;
    let size = one_line_height / 1.3;
    let content: &'static str = leak(content.to_owned());
    let make = |c: &'static str| {
        let mut t = text(c).size(size).wrapping(WordOrGlyph);
        if bold {
            t = t.font(iced::Font {
                weight: iced::font::Weight::Bold,
                ..Default::default()
            });
        }
        t
    };
    let line = find(&read(cx, make("Hg").into(), WIDE).runs, "Hg").map_or(1.0, |b| b.height);
    let r = read(cx, make(content).into(), run_width.ceil().max(1.0) + 3.0);
    find(&r.runs, content).map_or(0.0, |b| b.height) / line
}

/// What a cell showed: the name cut, and what is gone or squeezed.
#[derive(Debug, Default)]
struct Verdict {
    cut: bool,
    gone: Vec<String>,
    /// A text beside the name narrower than it is when nothing competes for the room: it lost room to the name.
    squeezed: Vec<String>,
}

impl Verdict {
    fn clean(&self) -> bool {
        !self.cut && self.gone.is_empty() && self.squeezed.is_empty()
    }
}

fn with_parent(sf: &Surface, el: Element<'static, M>) -> Element<'static, M> {
    if sf.parent > 0.0 {
        container(el).width(Length::Fixed(sf.parent)).into()
    } else {
        el
    }
}

/// One cell: laid out in a window of `width` and read.
fn cell(sf: &Surface, cx: &Cx, width: f32, one_line: &Read) -> Verdict {
    let r = read(cx, with_parent(sf, (sf.build)(cx)), width);
    let mut v = Verdict::default();
    let reference = run_with(&one_line.runs, cx.name);
    match (run_with(&r.runs, cx.name), reference) {
        (Some((content, b)), Some((_, one))) => {
            let whole = whole_lines(sf.bold, cx, content, one.height, b.width);
            v.cut = (b.height / one.height).round() < whole.round();
        }
        _ => v.cut = true,
    }
    for n in sf.neighbors {
        match find(&r.runs, n) {
            None => v.gone.push(format!("{n} (absent)")),
            Some(b) => {
                let natural = find(&one_line.runs, n).map_or(0.0, |b| b.width);
                if inside(b, width) < 2.0 {
                    v.gone.push(format!("{n} ({:.0} px)", inside(b, width)));
                } else if !sf.wraps && b.width < natural - 0.5 {
                    v.squeezed
                        .push(format!("{n} ({:.0} of {natural:.0} px)", b.width));
                }
            }
        }
    }
    for t in &r.targets {
        if inside(t, width) < 2.0 || t.height < 2.0 {
            v.gone.push(format!("a control {t:?}"));
        }
    }
    v
}

fn cx_for(path: Path, dir: LayoutDirection, scale: TextScale, name: &'static str) -> Cx {
    Cx {
        path,
        dir,
        tokens: tokens_at(scale),
        name,
        scale,
    }
}

/// Every cell of the grid for the surfaces `keep` names: a description and its verdict.
fn grid(keep: impl Fn(&Surface) -> bool) -> Vec<(String, Verdict)> {
    let mut cells = Vec::new();
    for sf in surfaces().into_iter().filter(|sf| keep(sf)) {
        let paths: &[Path] = if sf.engine {
            &[Path::Engine, Path::Design]
        } else {
            &[Path::Design]
        };
        for &path in paths {
            for dir in [Ltr, Rtl] {
                for scale in TextScale::ALL {
                    for (kind, name) in KINDS.iter().chain(sf.extra) {
                        let (kind, name) = (*kind, *name);
                        let cx = cx_for(path, dir, scale, name);
                        // The reference is the surface alone in a wide window: its name on one line, and what is beside it at its natural width.
                        let one_line = read(&cx, (sf.build)(&cx), WIDE);
                        for width in WINDOWS {
                            let v = cell(&sf, &cx, width, &one_line);
                            cells.push((
                                format!(
                                    "{} | {path:?} {dir:?} {} % {} px | {kind}",
                                    sf.key,
                                    scale.percent(),
                                    width as u32
                                ),
                                v,
                            ));
                        }
                    }
                }
            }
        }
    }
    cells
}

/// Fails with the first cells of `bad`, naming how many of `total` there were.
fn assert_none(what: &str, total: usize, bad: Vec<String>) {
    assert!(total > 500, "the grid has its cells: {total}");
    let mut per: Vec<(String, usize)> = Vec::new();
    for b in &bad {
        let key = b.split(" | ").next().unwrap_or("").to_owned();
        match per.iter_mut().find(|(k, _)| *k == key) {
            Some((_, n)) => *n += 1,
            None => per.push((key, 1)),
        }
    }
    assert!(
        bad.is_empty(),
        "{what}: {} of {total} cells ({}); the first {}:\n{}",
        bad.len(),
        per.iter()
            .map(|(k, n)| format!("{k}: {n}"))
            .collect::<Vec<_>>()
            .join("; "),
        per.len() * 2,
        per.iter()
            .flat_map(|(k, _)| bad.iter().filter(|b| b.starts_with(k.as_str())).take(2))
            .map(|b| b.chars().take(400).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ---- the reading is shown able to see ----------------------------------------------------------------------------------------

fn plain_row(
    first: &'static str,
    width: Length,
    wrap: iced::widget::text::Wrapping,
) -> Element<'static, M> {
    row![text(first).wrapping(wrap).width(width), text("Here")].into()
}

/// A cut and a vanished neighbor are **planted**, and the reading must see them; and the cases that must read clean are read clean.
#[test]
fn the_reading_sees_what_it_looks_for() {
    use iced::widget::text::Wrapping::{Word, WordOrGlyph};
    let cx = cx_for(Path::Engine, Ltr, TextScale::Percent100, LONG);
    let one_line = |name: &'static str| {
        find(
            &read(&Cx { name, ..cx }, text(name).into(), WIDE).runs,
            name,
        )
        .copied()
        .unwrap()
    };
    let is_cut = |name: &'static str, el: Element<'static, M>, w: f32| -> (bool, Rectangle, f32) {
        let c = Cx { name, ..cx };
        let b = find(&read(&c, el, w).runs, name).copied().unwrap();
        let hw = whole_lines(false, &c, name, one_line(name).height, b.width);
        (
            (b.height / one_line(name).height).round() < hw.round(),
            b,
            hw,
        )
    };

    // (1) planted CUTS: one long word in a 200 px box, and ordinary words with one wider than the box, under iced's default wrapping.
    let (cut, b, hw) = is_cut(
        LONG,
        container(text(LONG).wrapping(Word))
            .width(Length::Fixed(200.0))
            .into(),
        300.0,
    );
    assert!(
        cut,
        "PLANT 1: one long word, `Word` wrapping, 200 px: the reading sees the cut: run {b:?}, whole {hw}"
    );
    let (cut, b, hw) = is_cut(
        PROSE,
        container(text(PROSE).wrapping(Word))
            .width(Length::Fixed(60.0))
            .into(),
        300.0,
    );
    assert!(
        cut,
        "PLANT 1b: ordinary words, one wider than the box: the reading sees the cut: run {b:?}, whole {hw}"
    );

    // (2) NOT cut: the same boxes with `WordOrGlyph`, and ordinary words that wrap between words.
    let (cut, b, hw) = is_cut(
        LONG,
        container(text(LONG).wrapping(WordOrGlyph))
            .width(Length::Fixed(200.0))
            .into(),
        300.0,
    );
    assert!(
        !cut && b.height > 40.0,
        "NOT PLANTED: one long word broken inside itself is not cut, and is several lines: {b:?}, whole {hw}"
    );
    let (cut, b, hw) = is_cut(
        PROSE,
        container(text(PROSE).wrapping(WordOrGlyph))
            .width(Length::Fixed(60.0))
            .into(),
        300.0,
    );
    assert!(
        !cut,
        "NOT PLANTED: ordinary words in 60 px, `WordOrGlyph`: not cut: run {b:?}, whole {hw}"
    );
    let (cut, b, hw) = is_cut(
        PROSE,
        container(text(PROSE).wrapping(Word))
            .width(Length::Fixed(300.0))
            .into(),
        300.0,
    );
    assert!(
        !cut,
        "NOT PLANTED: ordinary words that wrap between words are not cut: run {b:?}, whole {hw}"
    );
    // The Japanese sentence breaks anywhere, so `Word` does not cut it either: the reading must not see a cut that is not there.
    let (cut, b, hw) = is_cut(
        JA,
        container(text(JA).wrapping(Word))
            .width(Length::Fixed(120.0))
            .into(),
        300.0,
    );
    assert!(
        !cut && b.height > 40.0,
        "NOT PLANTED: a Japanese sentence wraps in 120 px and is not cut: run {b:?}, whole {hw}"
    );

    // (3) planted VANISHED NEIGHBORS: a row of a long word and `Here` in 300 px, and of a Japanese sentence and `Here`, under iced's row.
    for (what, first) in [("one long word", LONG), ("a Japanese sentence", JA)] {
        let planted = read(&cx, plain_row(first, Length::Shrink, Word), 300.0);
        let here = find(&planted.runs, "Here").unwrap();
        let natural = find(
            &read(&cx, plain_row("Short", Length::Shrink, Word), WIDE).runs,
            "Here",
        )
        .unwrap()
        .width;
        assert!(
            inside(here, 300.0) < 2.0 || here.width < natural - 0.5,
            "PLANT 2, {what}: `Here` is gone or squeezed ({} of {natural} px): {here:?}",
            here.width
        );
    }
    // (4) NOT planted: a short first text leaves `Here` whole, and the fix leaves it beside the broken word.
    let fine = read(&cx, plain_row("Short", Length::Shrink, Word), 300.0);
    let natural = find(
        &read(&cx, plain_row("Short", Length::Shrink, Word), WIDE).runs,
        "Here",
    )
    .unwrap()
    .width;
    assert!(
        find(&fine.runs, "Here").unwrap().width >= natural - 0.5,
        "NOT PLANTED: `Here` is whole"
    );
    let broken = read(&cx, plain_row(LONG, Length::Fill, WordOrGlyph), 300.0);
    assert!(
        find(&broken.runs, LONG).unwrap().height > 30.0,
        "the word is broken over several lines"
    );
}

// ---- the grid ----------------------------------------------------------------------------------------------------------------

/// **No name is cut and nothing beside it is pushed out** (RFC-158 R-1, R-2): the whole grid, for the header, the breadcrumb, the tab
/// bar and the controls.
#[test]
fn no_name_is_cut_and_nothing_beside_it_is_pushed_out() {
    let cells = grid(|_| true);
    let total = cells.len();
    let bad = cells
        .into_iter()
        .filter(|(_, v)| !v.clean())
        .map(|(d, v)| format!("{d}: {v:?}"))
        .collect();
    assert_none(
        "a name is cut, or something beside it is pushed out",
        total,
        bad,
    );
}

// ---- what the bars do when they continue on a further line --------------------------------------------------------------------

fn centre(b: &Rectangle) -> iced::Point {
    iced::Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
}

/// The start edge of a box: its left edge under left to right, its right edge under right to left.
fn start_edge(b: &Rectangle, dir: LayoutDirection) -> f32 {
    match dir {
        Ltr => b.x,
        Rtl => b.x + b.width,
    }
}

/// The distance from `from`'s start edge to `to`'s, **toward the end**: positive when `to` is further along the line.
fn along(from: &Rectangle, to: &Rectangle, dir: LayoutDirection) -> f32 {
    match dir {
        Ltr => to.x - from.x,
        Rtl => from.x + from.width - (to.x + to.width),
    }
}

/// The focus target whose box holds the text run `name`: the control that text is in.
fn control_of(r: &mut Rig<M>, name: &str) -> Option<Rectangle> {
    let runs = r.text_runs();
    let at = centre(find(&runs, name)?);
    r.targets()
        .into_iter()
        .rev()
        .map(|t| t.bounds)
        .find(|b| b.contains(at))
}

const STEPS: [(f32, TextScale); 3] = [
    (800.0, TextScale::Percent100),
    (480.0, TextScale::Percent200),
    (320.0, TextScale::Percent200),
];

/// **An open menu sits under its own title wherever the title is** (RFC-158 R-2): on the second line of a header that did not fit,
/// the menu's first item is where it is under the title of a header that is on one line: the same distance from the title's start
/// edge (both directions), the same distance below the title's bottom, at the same text step. The header is shown to have continued on a second line (the
/// menus are below the title) in the cells that are meant to.
#[test]
fn an_open_menu_sits_under_its_own_title_on_the_second_line() {
    for path in [Path::Engine, Path::Design] {
        for dir in [Ltr, Rtl] {
            for (which, label, item) in [(0u8, "File", "Open"), (1u8, "Edit", "Undo")] {
                for (width, scale) in STEPS {
                    let cx = cx_for(path, dir, scale, PROSE);
                    let here = format!(
                        "{path:?} {dir:?} menu {label} at {width} px {} %",
                        scale.percent()
                    );
                    // Where the menu is, in a window that is wide enough for one line (at the same text step: the offsets grow with it).
                    let place = |width: f32| {
                        let el = header(&cx, two_menus(), PROSE, Some(leak(which)));
                        let mut rig =
                            Rig::sized_hosted(page(el), Size::new(width, HEIGHT), host_for(&cx));
                        let runs = rig.text_runs();
                        let title = *find(&runs, PROSE).expect("the title is drawn");
                        let t = control_of(&mut rig, label)
                            .unwrap_or_else(|| panic!("{here}: the title is a control"));
                        let i = control_of(&mut rig, item)
                            .unwrap_or_else(|| panic!("{here}: the item is a control"));
                        (title, t, i)
                    };
                    let (_, rt, ri) = place(WIDE);
                    let reference = (along(&rt, &ri, dir), ri.y - (rt.y + rt.height));
                    let (title, t, i) = place(width);
                    let on_second_line = t.y > title.y + title.height - 1.0;
                    assert_eq!(
                        on_second_line,
                        width < 800.0,
                        "{here}: the menus are on a second line exactly where the header does not fit (title {title:?}, menu {t:?})"
                    );
                    let offsets = (along(&t, &i, dir), i.y - (t.y + t.height));
                    assert!(
                        (offsets.0 - reference.0).abs() < 0.5
                            && (offsets.1 - reference.1).abs() < 0.5,
                        "{here}: the first item is {offsets:?} from its title, on one line it is {reference:?}"
                    );
                    assert!(
                        i.x >= -0.5 && i.x + i.width <= width + 0.5,
                        "{here}: the item is inside the window {i:?}"
                    );
                }
            }
        }
    }
}

/// **Tab and Shift+Tab go through a bar that continues on a further line in the order it is read** (RFC-158 R-2): line by line,
/// from the start edge to the end edge, and back the same way. The bars are shown to have more than one line.
#[test]
fn tab_and_shift_tab_follow_the_lines_of_a_wrapped_header_and_trail() {
    type Build = fn(&Cx) -> Element<'static, M>;
    fn h(cx: &Cx) -> Element<'static, M> {
        header(
            cx,
            vec![
                menu(0, "File", "Open"),
                menu(1, "Edit", "Undo"),
                menu(2, "View", "Zoom"),
            ],
            PROSE,
            None,
        )
    }
    fn c(cx: &Cx) -> Element<'static, M> {
        crumbs(
            cx,
            vec![
                Crumb::ancestor(0u8, "Reports"),
                Crumb::ancestor(1, "Customer survey results"),
                Crumb::ancestor(2, "Northern region"),
                Crumb::leaf(3, PROSE),
            ],
        )
    }
    let builds: [(&str, Build); 2] = [("header", h), ("trail", c)];
    for (what, build) in builds {
        for path in [Path::Engine, Path::Design] {
            for dir in [Ltr, Rtl] {
                let cx = cx_for(path, dir, TextScale::Percent150, PROSE);
                let here = format!("{what}, {path:?} {dir:?}");
                let mut rig = Rig::sized_hosted(
                    answered(page(build(&cx))),
                    Size::new(320.0, HEIGHT),
                    host_for(&cx),
                );
                let targets: Vec<Rectangle> = rig.targets().into_iter().map(|t| t.bounds).collect();
                let mut lines: Vec<f32> = Vec::new();
                for t in &targets {
                    if !lines.iter().any(|y| (y - t.y).abs() < 1.0) {
                        lines.push(t.y);
                    }
                }
                assert!(
                    lines.len() >= 2 && targets.len() >= 3,
                    "{here}: the bar continues on a further line ({} lines, {} controls)",
                    lines.len(),
                    targets.len()
                );
                for pair in targets.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    if (a.y - b.y).abs() < 1.0 {
                        assert!(
                            along(&a, &b, dir) > 0.0,
                            "{here}: on one line the next control is further toward the end: {a:?} {b:?}"
                        );
                    } else {
                        assert!(
                            b.y > a.y,
                            "{here}: the next control is on a later line: {a:?} {b:?}"
                        );
                    }
                }
                let mut forward = Vec::new();
                for _ in 0..targets.len() {
                    rig.tab(false);
                    forward.push(rig.focused());
                }
                let expected: Vec<Vec<usize>> = (0..targets.len()).map(|i| vec![i]).collect();
                assert_eq!(
                    forward, expected,
                    "{here}: Tab visits the controls in the order of the tree, which is the order they are read"
                );
                let mut backward = Vec::new();
                for _ in 0..targets.len() - 1 {
                    rig.tab(true);
                    backward.push(rig.focused());
                }
                let expected: Vec<Vec<usize>> =
                    (0..targets.len() - 1).rev().map(|i| vec![i]).collect();
                assert_eq!(
                    backward, expected,
                    "{here}: Shift+Tab goes back through them the same way"
                );
            }
        }
    }
}

/// **When a line of the trail begins with the current page, its words start where the words of the crumbs above it start** (RFC-158
/// R-2): the crumbs are buttons with padding and the current page is plain text, so without care they are out of line by the padding.
/// Both directions, both paths, and the five text steps. A trail that is on one line is **not** moved: the current page follows its
/// separator one gap after it, as a crumb follows its own.
#[test]
fn the_current_page_lines_up_with_the_crumbs_above_it() {
    for path in [Path::Engine, Path::Design] {
        for dir in [Ltr, Rtl] {
            for scale in TextScale::ALL {
                let cx = cx_for(path, dir, scale, PROSE);
                let here = format!("{path:?} {dir:?} {} %", scale.percent());
                let trail = |leaf: &'static str| {
                    crumbs(
                        &cx,
                        vec![
                            Crumb::ancestor(0u8, "Reports"),
                            Crumb::ancestor(1, "Customer survey results"),
                            Crumb::leaf(2, leaf),
                        ],
                    )
                };
                // wrapped: the leaf is too long to follow the second crumb
                let mut rig =
                    Rig::sized_hosted(page(trail(PROSE)), Size::new(320.0, HEIGHT), host_for(&cx));
                let runs = rig.text_runs();
                let root = *find(&runs, "Reports").unwrap();
                let leaf = *find(&runs, PROSE).unwrap();
                assert!(
                    leaf.y > root.y + root.height - 1.0,
                    "{here}: the current page begins a further line (root {root:?}, page {leaf:?})"
                );
                assert!(
                    (start_edge(&leaf, dir) - start_edge(&root, dir)).abs() < 0.5,
                    "{here}: the current page's words start at {} and the root crumb's at {}",
                    start_edge(&leaf, dir),
                    start_edge(&root, dir)
                );
                // on one line: the page follows its separator one gap after it, the gap a crumb has after its separator
                let mut rig =
                    Rig::sized_hosted(page(trail("Here")), Size::new(800.0, HEIGHT), host_for(&cx));
                let runs = rig.text_runs();
                let seps: Vec<Rectangle> = runs
                    .iter()
                    .filter(|(s, _)| s == "›" || s == "‹")
                    .map(|(_, b)| *b)
                    .collect();
                let page_run = *find(&runs, "Here").unwrap();
                let second_sep = seps[1];
                let second_crumb = control_of(&mut rig, "Customer survey results").unwrap();
                let after_sep = match dir {
                    Ltr => page_run.x - (second_sep.x + second_sep.width),
                    Rtl => second_sep.x - (page_run.x + page_run.width),
                };
                let crumb_to_sep = match dir {
                    Ltr => second_sep.x - (second_crumb.x + second_crumb.width),
                    Rtl => second_crumb.x - (second_sep.x + second_sep.width),
                };
                assert!(
                    (after_sep - crumb_to_sep).abs() < 0.5,
                    "{here}: on one line the page is {after_sep} after its separator and the crumb is {crumb_to_sep} before it"
                );
            }
        }
    }
}

/// **What fits keeps its pixels** (RFC-158 R-2): a header that fits is the title at the start padding, the first menu one title gap
/// after it (the gap, the 20 px, the gap), the menus one gap apart, and the end control at the end padding: the places a header had
/// before it could wrap. In both directions, on both paths. (The pixels themselves are compared with the tree before the change in
/// the README's evidence: a golden cannot be kept in a test that runs on both CI fonts and this machine's.)
#[test]
fn a_header_that_fits_keeps_its_places() {
    for path in [Path::Engine, Path::Design] {
        for dir in [Ltr, Rtl] {
            let cx = cx_for(path, dir, TextScale::Percent100, "");
            let (gap, pad) = match path {
                Path::Engine => (12.0, 16.0),
                Path::Design => (cx.tokens.spacing.md, cx.tokens.spacing.lg),
            };
            let here = format!("{path:?} {dir:?}");
            let el = header(&cx, two_menus(), "Workspace", None);
            let mut rig = Rig::sized_hosted(page(el), Size::new(800.0, HEIGHT), host_for(&cx));
            let runs = rig.text_runs();
            let title = *find(&runs, "Workspace").unwrap();
            let file = control_of(&mut rig, "File").unwrap();
            let edit = control_of(&mut rig, "Edit").unwrap();
            let end = control_of(&mut rig, "End").unwrap();
            let window = Rectangle::new(iced::Point::ORIGIN, Size::new(800.0, HEIGHT));
            let edge = |b: &Rectangle| match dir {
                Ltr => b.x,
                Rtl => 800.0 - (b.x + b.width),
            };
            let end_edge = |b: &Rectangle| match dir {
                Ltr => 800.0 - (b.x + b.width),
                Rtl => b.x,
            };
            assert!(
                (edge(&title) - pad).abs() < 0.5,
                "{here}: the title is {} from the start edge, not {pad}",
                edge(&title)
            );
            assert!(
                (along(&title, &file, dir) - title.width - (2.0 * gap + 20.0)).abs() < 0.5,
                "{here}: the first menu is not one title gap after the title"
            );
            assert!(
                (along(&file, &edit, dir) - file.width - gap).abs() < 0.5,
                "{here}: the menus are not one gap apart"
            );
            assert!(
                (end_edge(&end) - pad).abs() < 0.5,
                "{here}: the end control is {} from the end edge, not {pad}",
                end_edge(&end)
            );
            assert!(
                window.contains(centre(&end)),
                "{here}: and it is in the window"
            );
        }
    }
}

// ---- the notice: its buttons beside the message, or below it -------------------------------------------------------------------

/// A notice, as the page holds it, in a container the test can find: the message, an action and a dismiss button, and (when `title`) a
/// title line.
fn notice(
    cx: &Cx,
    message: &'static str,
    action: &'static str,
    title: Option<&'static str>,
) -> Element<'static, M> {
    let mut n = Notice::new(cx.tokens, Tone::Info, message, cx.dir)
        .action(action, M::Go)
        .dismiss(M::Go);
    if let Some(title) = title {
        n = n.title(title);
    }
    container(n.render())
        .id("notice")
        .width(Length::Fill)
        .into()
}

/// What a notice laid out in `width` px is: its height, the message's and the action's boxes, and the dismiss button's.
struct Laid {
    height: f32,
    message: Rectangle,
    action: Rectangle,
    dismiss: Rectangle,
}

fn lay(
    cx: &Cx,
    message: &'static str,
    action: &'static str,
    title: Option<&'static str>,
    width: f32,
) -> Laid {
    let mut rig = Rig::sized_hosted(
        page(notice(cx, message, action, title)),
        Size::new(width, HEIGHT),
        host_for(cx),
    );
    let whole = rig
        .container_bounds("notice")
        .expect("the notice is a container with its id");
    let runs = rig.text_runs();
    let message = *find(&runs, message).expect("the message is drawn");
    let targets: Vec<Rectangle> = rig.targets().into_iter().map(|t| t.bounds).collect();
    assert_eq!(
        targets.len(),
        2,
        "an action and a dismiss button: two controls"
    );
    Laid {
        height: whole.height,
        message,
        action: targets[0],
        dismiss: targets[1],
    }
}

/// The notice's own widths: a window from 320 to 800 px in steps of 40.
fn widths() -> impl Iterator<Item = f32> {
    (0..=12).map(|i| 320.0 + 40.0 * i as f32)
}

/// **A wider window never makes a notice taller** (RFC-158 A-2). The architect measured it on the prototype: the 82-character message
/// with "Open the settings page" at 200 % was 125 px tall in 560 px, **499 px tall in 640 px**, 208 px in 800 px. Every message, every
/// action, with and without a title line, in both directions, at the five text steps: from 320 to 800 px the notice's height never
/// grows with the window.
#[test]
fn a_wider_window_never_makes_a_notice_taller() {
    let mut cells = 0;
    let mut grown = Vec::new();
    for dir in [Ltr, Rtl] {
        for scale in TextScale::ALL {
            for (message, action, title) in [
                (MESSAGE, SENTENCE_ACTION, None),
                (MESSAGE, SHORT_ACTION, None),
                (SHORT_MESSAGE, SENTENCE_ACTION, None),
                (JA, SHORT_ACTION, None),
                (JA, SENTENCE_ACTION, None),
                (MESSAGE, SENTENCE_ACTION, Some("Saved")),
                (SHORT_MESSAGE, SENTENCE_ACTION, Some(PROSE)),
            ] {
                let cx = cx_for(Path::Design, dir, scale, message);
                let mut before: Option<(f32, f32)> = None;
                for w in widths() {
                    cells += 1;
                    let h = lay(&cx, message, action, title, w).height;
                    if let Some((w0, h0)) = before
                        && h > h0 + 0.5
                    {
                        grown.push(format!(
                                "{dir:?} {} % {:?} + {action:?}{}: {h0:.0} px tall at {w0} px, {h:.0} px at {w} px",
                                scale.percent(),
                                message.chars().take(12).collect::<String>(),
                                title.map_or(String::new(), |t| format!(" with the title {:?}", t.chars().take(8).collect::<String>()))
                            ));
                    }
                    before = Some((w, h));
                }
            }
        }
    }
    assert!(cells > 800, "the grid has its cells: {cells}");
    assert!(
        grown.is_empty(),
        "{} notices grew taller in a wider window; the first:\n{}",
        grown.len(),
        grown
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// **The same, in small steps, with a message that is one word** (RFC-158 A-2, the architect's review of Unit 1, C-1). A step of 40 px
/// does not see a notice that is taller in a wider window by a few px of width: the 66-character word as the message at 100 % was
/// 58 px tall at 608 px and **81 px at 615 px**, because from 615 px the word fits the line below, so the buttons went there. A
/// word that must be broken beside the buttons puts them below, whether or not it would fit the line there. Steps of 7 px from
/// 300 to 1000 px: no step is taller than the one before.
#[test]
fn a_wider_window_never_makes_a_notice_taller_in_small_steps_with_a_one_word_message() {
    let mut cells = 0;
    let mut grown = Vec::new();
    for dir in [Ltr, Rtl] {
        for scale in TextScale::ALL {
            for (action, title) in [
                (SENTENCE_ACTION, None),
                (SHORT_ACTION, None),
                (SHORT_ACTION, Some("Saved")),
            ] {
                let cx = cx_for(Path::Design, dir, scale, LONG);
                let mut before: Option<(f32, f32)> = None;
                for i in 0..=100 {
                    let w = 300.0 + 7.0 * i as f32;
                    cells += 1;
                    let h = lay(&cx, LONG, action, title, w).height;
                    if let Some((w0, h0)) = before
                        && h > h0 + 0.5
                    {
                        grown.push(format!(
                            "{dir:?} {} % + {action:?}{}: {h0:.0} px tall at {w0} px, {h:.0} px at {w} px",
                            scale.percent(),
                            title.map_or(String::new(), |_| " with a title".into())
                        ));
                    }
                    before = Some((w, h));
                }
            }
        }
    }
    assert!(cells > 2500, "the grid has its cells: {cells}");
    assert!(
        grown.is_empty(),
        "{} notices grew taller in a wider window; the first:\n{}",
        grown.len(),
        grown
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// **The buttons are beside the message unless it keeps no room for its words, or the notice is shorter below** (RFC-158 A-1, A-2):
/// where a message fits its buttons on one line they are beside it, and where they go below they are at the end edge, with the
/// dismiss button at the end edge of the group (also when the group needs two lines). Read on the architect's own cells.
#[test]
fn the_buttons_are_beside_where_they_fit_and_below_at_the_end_edge_where_they_do_not() {
    for dir in [Ltr, Rtl] {
        let end = |b: &Rectangle, width: f32| match dir {
            Ltr => width - (b.x + b.width),
            Rtl => b.x,
        };
        // A short message and a short action: beside at 800 px and at 100 % (and so a notice that fits keeps its pixels).
        let cx = cx_for(Path::Design, dir, TextScale::Percent100, SHORT_MESSAGE);
        let l = lay(&cx, SHORT_MESSAGE, SHORT_ACTION, None, 800.0);
        assert!(
            l.action.y < l.message.y + l.message.height,
            "{dir:?}: at 800 px the buttons are beside a short message"
        );
        assert!(
            (end(&l.dismiss, 800.0) - cx.tokens.spacing.sm).abs() < 0.5,
            "{dir:?}: the dismiss button is one padding from the notice's end edge"
        );

        // The long message with the long action at 200 %: below at 560 px, and the buttons are at the end edge, the dismiss button
        // at the group's end edge.
        let cx = cx_for(Path::Design, dir, TextScale::Percent200, MESSAGE);
        let l = lay(&cx, MESSAGE, SENTENCE_ACTION, None, 560.0);
        assert!(
            l.action.y >= l.message.y + l.message.height - 0.5,
            "{dir:?}: at 200 % in 560 px the buttons are below the message"
        );
        let edge = match dir {
            Ltr => (l.action.x + l.action.width).max(l.dismiss.x + l.dismiss.width),
            Rtl => l.action.x.min(l.dismiss.x),
        };
        let dismiss_edge = match dir {
            Ltr => l.dismiss.x + l.dismiss.width,
            Rtl => l.dismiss.x,
        };
        assert!(
            (edge - dismiss_edge).abs() < 0.5,
            "{dir:?}: the dismiss button is at the end edge of its group (group {edge}, button {dismiss_edge})"
        );
        assert!(
            (end(&l.dismiss, 560.0) - cx.tokens.spacing.sm).abs() < 0.5,
            "{dir:?}: and the group is one padding from the notice's end edge ({} px from it)",
            end(&l.dismiss, 560.0)
        );
    }
}

/// **A Japanese message is not taken for one word** (RFC-158 A-1, F-1 of the Unit 0 review): it has no spaces but it wraps, so where it
/// wraps beside its buttons into no more height than it would take below them, the buttons are beside it.
#[test]
fn a_japanese_message_stays_beside_its_buttons_where_it_wraps_there() {
    for dir in [Ltr, Rtl] {
        for width in [480.0, 640.0] {
            let cx = cx_for(Path::Design, dir, TextScale::Percent100, JA);
            let l = lay(&cx, JA, SHORT_ACTION, None, width);
            assert!(
                l.action.y < l.message.y + l.message.height,
                "{dir:?} {width} px: the buttons are beside the Japanese message (message {:?}, action {:?})",
                l.message,
                l.action
            );
        }
    }
}

/// **No word of the message is broken inside itself for the buttons** (RFC-158 A-1): the message takes as many lines as it would if
/// it broke only between words, in the width it was given, wherever its longest word fits the whole line. (A word wider than the
/// whole line is broken wherever the buttons are.) Both directions, the five text steps, 320 to 800 px.
#[test]
fn no_word_of_the_message_is_broken_for_the_buttons() {
    use iced::widget::text::Wrapping::Word;
    let mut cells = 0;
    let mut broken = Vec::new();
    for dir in [Ltr, Rtl] {
        for scale in TextScale::ALL {
            for (message, action) in [
                (MESSAGE, SENTENCE_ACTION),
                (MESSAGE, SHORT_ACTION),
                (SHORT_MESSAGE, SENTENCE_ACTION),
            ] {
                let cx = cx_for(Path::Design, dir, scale, message);
                for w in widths() {
                    cells += 1;
                    let l = lay(&cx, message, action, None, w);
                    let size = snora::design::style::text::body_size(cx.tokens).0;
                    let content: &'static str = message;
                    let make = |c: &'static str| text(c).size(size).wrapping(Word);
                    let line = find(&read(&cx, make("Hg").into(), WIDE).runs, "Hg")
                        .map_or(1.0, |b| b.height);
                    let r = read(&cx, make(content).into(), l.message.width);
                    let word_lines = find(&r.runs, content).map_or(0.0, |b| b.height) / line;
                    let drawn_lines = l.message.height / line;
                    if drawn_lines.round() > word_lines.round() {
                        broken.push(format!("{dir:?} {} % {w} px: {drawn_lines:.0} lines drawn, {word_lines:.0} between words, in {:.0} px", scale.percent(), l.message.width));
                    }
                }
            }
        }
    }
    assert!(cells > 300, "the grid has its cells: {cells}");
    assert!(
        broken.is_empty(),
        "{} notices broke a word the buttons did not need broken; the first:\n{}",
        broken.len(),
        broken
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// **A word that fits the line is not broken for the buttons** (RFC-158 A-1, the first condition): a message that is one word, 24
/// characters, with a short action. Beside the buttons the word is wider than the room and would be broken inside itself into two
/// lines, which is no taller than the message with the buttons below it, so the height alone would leave the buttons beside; the
/// word is wider than the room beside and fits below, so they go below. From 320 to 800 px at 100 %, both directions.
#[test]
fn a_word_that_fits_the_line_is_not_broken_for_the_buttons() {
    const WORD: &str = "Konfigurationsverwaltung";
    let mut below = 0;
    for dir in [Ltr, Rtl] {
        let cx = cx_for(Path::Design, dir, TextScale::Percent100, WORD);
        for w in (0..=24).map(|i| 320.0 + 20.0 * i as f32) {
            let l = lay(&cx, WORD, SHORT_ACTION, None, w);
            let line = l.message.height.min(1000.0);
            assert!(
                line < 30.0,
                "{dir:?} {w} px: the word is on one line, not broken ({line} px tall)"
            );
            below += usize::from(l.action.y >= l.message.y + l.message.height - 0.5);
        }
    }
    assert!(
        below > 0,
        "the buttons went below the word in some window, or the test never met the case it is for"
    );
}
