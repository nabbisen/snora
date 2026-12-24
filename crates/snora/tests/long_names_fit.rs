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

use common::removal::Rig;
use iced::widget::{container, row, text};
use iced::{Element, Length, Rectangle, Size};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TextScale, Tokens, Tone, button, chip, progress};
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
                } else if b.width < natural - 0.5 {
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
                    for (kind, name) in KINDS {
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
                let mut rig =
                    Rig::sized_hosted(page(build(&cx)), Size::new(320.0, HEIGHT), host_for(&cx));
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
