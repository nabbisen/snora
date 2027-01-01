//! RFC-133 R-3: **every snora widget function that returns an element takes a direction, or says why
//! it has no reading order.**
//!
//! Without this, the next widget with a reading order ships left-to-right under RTL, which is how
//! eight functions came to (RFC-132's second audit found them). The guard is built from the
//! **exports**, not from rows: a list of "public functions with a `row`" misses the footers (a
//! container whose content hugs the left) and the progress widgets (a column over a bar), which is
//! four of the eight (RFC-133 Unit 0). What a widget *is*, is what it returns.
//!
//! # How the list is built
//!
//! Every non-test source file of `snora-widgets` is read. For each `pub fn` it takes the **return
//! type after the first `->` that sits outside every bracket** (a `where F: Fn(..) -> X` clause is
//! not it: the first version of this parser read it as the return type and missed `render_menu`),
//! and the type the function is an `impl` of. A function is a **widget function** if it returns an
//! `Element` or a `LogicalRow`, or if it is the `new` of a type whose `render` returns an
//! `Element` (a builder: `Notice`), **or if it returns a type that converts into an `Element`**
//! (`impl From<Checkbox> for Element`: RFC-134's five, whose constructors are `checkbox(is_checked,
//! direction)` and the others, and whose builder methods return `Self` and are not constructors).
//!
//! Each widget function either has a `LayoutDirection` in its signature, or is in
//! [`DIRECTION_FREE`] with the reason written beside it. A function that is neither fails.
//!
//! **What is not scanned, and why:** the engine's `render` and `responsive_render` (in `snora`, not
//! `snora-widgets`) carry the direction in `AppLayout`, which is the one place an application sets
//! it, so they take none of their own.
//!
//! # What the guard cannot see
//!
//! A function that takes a `LayoutDirection` and ignores it passes **this list**. Each widget's own test
//! (`five_widgets_mirrored.rs`, `mirrored_layout.rs`) is what reads the pixels and the bounds, and
//! [`MIRROR_TESTS`] (below) is how the guard knows each widget has one: see "A widget with a signature and
//! no test".
//! And a widget that is built from a function this list calls "direction-free" and has a reading
//! order after all is a wrong entry: every entry is checked to be live and to carry a reason, so a
//! reviewer reads each reason once, here.

use std::collections::BTreeSet;

#[derive(Debug, Clone)]
struct Func {
    /// Path under `snora-widgets/src`.
    file: String,
    owner: Option<String>,
    name: String,
    sig: String,
}

impl Func {
    fn id(&self) -> String {
        match &self.owner {
            Some(o) => format!("{}::{o}::{}", self.file, self.name),
            None => format!("{}::{}", self.file, self.name),
        }
    }
    fn takes_a_direction(&self) -> bool {
        self.sig.contains("LayoutDirection")
    }
}

/// The widget functions with **no reading order**, each with why. A reader checks each reason once.
const DIRECTION_FREE: [(&str, &str); 12] = [
    (
        "design/button.rs::primary",
        "one centred label in one button",
    ),
    (
        "design/button.rs::secondary",
        "one centred label in one button",
    ),
    ("design/button.rs::ghost", "one centred label in one button"),
    ("design/button.rs::link", "one centred label in one button"),
    (
        "design/button.rs::danger",
        "one centred label in one button",
    ),
    (
        "design/card.rs::surface",
        "a container around the caller's content; it lays out nothing of its own",
    ),
    (
        "design/card.rs::raised",
        "a container around the caller's content; it lays out nothing of its own",
    ),
    (
        "design/card.rs::selected",
        "a container around the caller's content; it lays out nothing of its own",
    ),
    (
        "design/chip.rs::tag",
        "one label in a container; a single label has nothing to order",
    ),
    (
        "design/notice.rs::Notice::render",
        "the builder: `Notice::new` takes the direction",
    ),
    ("icon.rs::icon_element", "one glyph"),
    ("icon.rs::icon_element_sized", "one glyph"),
];

// ---- reading the source ---------------------------------------------------------------------------------------------------------

/// Every `fn` in a source file with its visibility, owner type (the `impl` it sits in) and signature.
fn parse(file: &str, src: &str) -> Vec<Func> {
    // `impl` blocks: (start of body, end of body, owner type).
    let mut impls: Vec<(usize, usize, String)> = Vec::new();
    for (i, _) in src.match_indices("impl") {
        let line_start = src[..i].rfind('\n').map_or(0, |p| p + 1);
        if !src[line_start..i].trim().is_empty() {
            continue;
        }
        let Some(brace) = src[i..].find('{') else {
            continue;
        };
        let header = &src[i..i + brace];
        let owner: String = if header.contains(" for ") {
            header.rsplit(" for ").next().unwrap_or("")
        } else {
            // `impl<'a, M> Name<'a, M>`: the first identifier after the generics.
            let after = header.trim_start_matches("impl").trim_start();
            if after.starts_with('<') {
                let mut depth = 0;
                let mut end = 0;
                for (k, c) in after.char_indices() {
                    match c {
                        '<' => depth += 1,
                        '>' => {
                            depth -= 1;
                            if depth == 0 {
                                end = k + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                &after[end..]
            } else {
                after
            }
        }
        .trim()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
        let start = i + brace;
        impls.push((start, matching_brace(src, start), owner));
    }

    let mut out = Vec::new();
    for (i, _) in src.match_indices("fn ") {
        let before = &src[..i];
        if before
            .chars()
            .last()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let line_start = before.rfind('\n').map_or(0, |p| p + 1);
        let prefix = src[line_start..i].trim();
        if prefix.contains("//") {
            continue;
        }
        // `pub fn` and `pub const fn`, but not `pub(crate) fn` or `pub(super) fn`.
        let public = prefix == "pub" || (prefix.starts_with("pub ") && !prefix.starts_with("pub("));
        if !public {
            continue;
        }
        let rest = &src[i + 3..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let Some(open) = rest.find(['{', ';']) else {
            continue;
        };
        let owner = impls
            .iter()
            .find(|(s, e, _)| i > *s && i < *e)
            .map(|x| x.2.clone());
        out.push(Func {
            file: file.to_owned(),
            owner,
            name,
            sig: rest[..open].to_owned(),
        });
    }
    out
}

fn matching_brace(src: &str, start: usize) -> usize {
    let mut depth = 0i32;
    for (j, c) in src[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return start + j;
                }
            }
            _ => {}
        }
    }
    src.len()
}

/// The return type: after the first `->` outside every bracket (a `where F: Fn(..) -> X` is not it).
fn return_type(sig: &str) -> String {
    let cs: Vec<char> = sig.chars().collect();
    let (mut depth, mut seen_params) = (0i32, false);
    for i in 0..cs.len() {
        match cs[i] {
            '(' | '<' | '[' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    seen_params = true;
                }
            }
            '>' if i > 0 && cs[i - 1] == '-' => {
                if depth == 0 && seen_params {
                    let rest: String = cs[i + 1..].iter().collect();
                    return rest
                        .split("where")
                        .next()
                        .unwrap_or("")
                        .trim()
                        .replace('\n', " ");
                }
            }
            '>' | ']' => depth -= 1,
            _ => {}
        }
    }
    String::new()
}

fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let name = p.to_string_lossy().to_string();
            // Test modules: `tests.rs`, `tests/`, and the registers the tests read.
            if name.contains("/tests")
                || name.ends_with("tests.rs")
                || name.contains("contrast_tests")
                || name.contains("channel_register")
                || name.contains("state_register")
            {
                continue;
            }
            out.push(p);
        }
    }
}

fn widget_crate_functions() -> Vec<Func> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("snora-widgets")
        .join("src");
    let mut files = Vec::new();
    walk(&src, &mut files);
    assert!(!files.is_empty(), "no source files under {}", src.display());
    let mut all = Vec::new();
    for p in files {
        let rel = p
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        all.extend(parse(&rel, &std::fs::read_to_string(&p).unwrap()));
    }
    all
}

/// The types that convert into an `Element`: `impl<..> From<Name<..>> for Element<..>`, read from the
/// source text.
fn element_types_in(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, _) in src.match_indices("for Element<") {
        // The header is what precedes it on the `impl` line(s): `impl<'a, M> From<Name<'a, M>> `.
        let header_start = src[..i].rfind("impl").unwrap_or(0);
        let header = &src[header_start..i];
        if let Some(at) = header.find("From<") {
            let name: String = header[at + 5..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                out.insert(name);
            }
        }
    }
    out
}

fn element_types() -> BTreeSet<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("snora-widgets")
        .join("src");
    let mut files = Vec::new();
    walk(&src, &mut files);
    files
        .iter()
        .flat_map(|p| element_types_in(&std::fs::read_to_string(p).unwrap()))
        .collect()
}

/// The widget functions: those that return an element (or a `LogicalRow`, or a type that becomes an
/// element), and the constructor of a builder whose `render` does.
fn widget_functions(all: &[Func]) -> Vec<Func> {
    widget_functions_of(all, &element_types())
}

fn widget_functions_of(all: &[Func], types: &BTreeSet<String>) -> Vec<Func> {
    let builders: BTreeSet<(String, String)> = all
        .iter()
        .filter(|f| f.name == "render" && return_type(&f.sig).contains("Element"))
        .filter_map(|f| f.owner.clone().map(|o| (f.file.clone(), o)))
        .collect();
    all.iter()
        .filter(|f| {
            let r = return_type(&f.sig);
            r.contains("Element")
                || r.contains("LogicalRow")
                || types
                    .iter()
                    .any(|t| r == *t || r.starts_with(&format!("{t}<")))
                || (f.name == "new"
                    && f.owner
                        .clone()
                        .is_some_and(|o| builders.contains(&(f.file.clone(), o))))
        })
        .cloned()
        .collect()
}

/// Every widget function that takes no direction and is not on the direction-free list.
fn unclassified(widgets: &[Func]) -> Vec<String> {
    widgets
        .iter()
        .filter(|f| !f.takes_a_direction())
        .filter(|f| !DIRECTION_FREE.iter().any(|(id, _)| *id == f.id()))
        .map(Func::id)
        .collect()
}

// ---- the guard --------------------------------------------------------------------------------------------------------------------

#[test]
fn every_widget_function_takes_a_direction_or_says_why_it_has_none() {
    let widgets = widget_functions(&widget_crate_functions());
    assert!(
        widgets.len() >= 30,
        "the parser found {} widget functions; it found 36 when it was written, and 46 with RFC-134's \
         ten. It has stopped reading the source",
        widgets.len()
    );
    let missing = unclassified(&widgets);
    println!(
        "{} widget functions: {} take a direction, {} are direction-free",
        widgets.len(),
        widgets.iter().filter(|f| f.takes_a_direction()).count(),
        DIRECTION_FREE.len()
    );
    assert!(
        missing.is_empty(),
        "these widget functions return an element and take no `LayoutDirection`, and are not on \
         `DIRECTION_FREE`:\n  {}\n\
         A widget with a reading order (a row, a bar that fills, content at one edge, text that \
         aligns) takes a required `direction: LayoutDirection` as its last argument and lays out \
         with `LogicalRow` (RFC-133). A widget with none (one label, one glyph, a container around \
         the caller's content) goes on `DIRECTION_FREE` with its reason.",
        missing.join("\n  ")
    );
}

/// An entry that names no function, or a function that now takes a direction, is stale; and every
/// entry carries a reason.
#[test]
fn the_direction_free_list_is_live_and_every_entry_has_a_reason() {
    let widgets = widget_functions(&widget_crate_functions());
    let ids: Vec<(String, bool)> = widgets
        .iter()
        .map(|f| (f.id(), f.takes_a_direction()))
        .collect();
    for (id, reason) in DIRECTION_FREE {
        assert!(
            !reason.trim().is_empty(),
            "{id}: a direction-free entry needs a reason"
        );
        let found = ids.iter().find(|(i, _)| i == id);
        let (_, takes) = found.unwrap_or_else(|| {
            panic!(
                "`DIRECTION_FREE` names `{id}`, which is not a widget function: remove the entry"
            )
        });
        assert!(
            !takes,
            "`{id}` takes a `LayoutDirection` now: remove it from `DIRECTION_FREE`"
        );
    }
}

/// R-3 asks the guard to be shown able to fail: a ninth function with a reading order and no
/// direction is reported, with the id a reader looks for. (The same check on the real tree is
/// planted in the breakage script, which edits a source file.)
#[test]
fn a_planted_widget_with_no_direction_is_found() {
    let mut all = widget_crate_functions();
    let before = unclassified(&widget_functions(&all));
    all.push(Func {
        file: "design/toolbar.rs".into(),
        owner: None,
        name: "toolbar".into(),
        sig: "toolbar<'a, Message>(items: Vec<Element<'a, Message>>) -> Element<'a, Message> "
            .into(),
    });
    let after = unclassified(&widget_functions(&all));
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    assert_eq!(
        after.last().map(String::as_str),
        Some("design/toolbar.rs::toolbar")
    );

    // A builder whose `render` returns an element is a widget too, and its constructor is where the
    // direction goes.
    let mut all = widget_crate_functions();
    all.push(Func {
        file: "design/banner.rs".into(),
        owner: Some("Banner".into()),
        name: "render".into(),
        sig: "render(self) -> Element<'a, Message> ".into(),
    });
    all.push(Func {
        file: "design/banner.rs".into(),
        owner: Some("Banner".into()),
        name: "new".into(),
        sig: "new(tokens: &Tokens) -> Self ".into(),
    });
    let after = unclassified(&widget_functions(&all));
    assert!(
        after.contains(&"design/banner.rs::Banner::new".to_owned()),
        "a builder's constructor without a direction is not found: {after:?}"
    );
}

/// RFC-134: a function that returns a **builder type** that converts into an element is a widget
/// function, though it does not return an `Element` itself, and so is checked for a direction. The real
/// tree's ten (five on each path) are found, and a planted eleventh with no direction is reported.
#[test]
fn a_constructor_returning_a_type_that_becomes_an_element_is_a_widget_function() {
    let types = element_types();
    for t in ["Checkbox", "Toggler", "RadioGroup", "Select", "Slider"] {
        assert!(
            types.contains(t),
            "{t} is not read as converting into an element: {types:?}"
        );
    }
    let all = widget_crate_functions();
    let found = widget_functions_of(&all, &types);
    for f in [
        "form.rs::checkbox",
        "form.rs::toggler",
        "form.rs::radio_group",
        "form.rs::select",
        "form.rs::slider",
        "design/form.rs::checkbox",
        "design/form.rs::toggler",
        "design/form.rs::radio_group",
        "design/form.rs::select",
        "design/form.rs::slider",
    ] {
        assert!(
            found.iter().any(|w| w.id() == f && w.takes_a_direction()),
            "{f} is not read as a widget function that takes a direction"
        );
    }
    // THE PLANT: a sixth builder, with a reading order and no direction.
    let mut types = types;
    types.extend(element_types_in(
        "impl<'a, M> From<Dial<'a, M>> for Element<'a, M> { fn from(d: Dial<'a, M>) -> Self { todo!() } }",
    ));
    let mut all = all;
    all.push(Func {
        file: "form.rs".into(),
        owner: None,
        name: "dial".into(),
        sig: "dial<'a, M>(value: f32) -> Dial<'a, M> ".into(),
    });
    let missing = unclassified(&widget_functions_of(&all, &types));
    assert_eq!(missing, vec!["form.rs::dial".to_owned()], "{missing:?}");
}

/// The parser reads the return type after the first `->` outside every bracket, not the last one: a
/// `where` clause with an `Fn(..) -> X` follows it. (`render_menu` was missed by the first version of
/// this parser, which took the `where` clause's.)
#[test]
fn the_return_type_is_not_a_where_clauses_closure() {
    let sig = "render_menu<'a, Message, F>(menu: Menu, on_action: &'a F, is_active: bool, \
               direction: LayoutDirection) -> Element<'a, Message> where F: Fn(MenuAction) -> Message + 'a ";
    assert_eq!(return_type(sig), "Element<'a, Message>");
}

// ---- A2-004 (coverage tranche 4, P76): every design widget takes the tokens, or says why it does not -------------------------------

/// The design widgets (those under `snora-widgets/src/design/`) that return an element and take no `&Tokens`, each with why. A
/// reader checks each reason once. **A design widget is the one that reads its colors, spacing and radii from the tokens**
/// (`design.rs`: "each function takes `&Tokens` first"), so a function here that takes none must have its tokens by another route.
const TOKENLESS: [(&str, &str); 1] = [(
    "design/notice.rs::Notice::render",
    "the builder: `Notice::new` takes the tokens, and `render` draws what they made (as `DIRECTION_FREE` says of the direction)",
)];

/// The widget functions of `snora-widgets`' design layer: those whose file is under `design/`.
fn design_widgets(widgets: &[Func]) -> Vec<Func> {
    widgets
        .iter()
        .filter(|f| f.file.starts_with("design/"))
        .cloned()
        .collect()
}

/// Whether the signature has a `&Tokens` parameter (a `Tokens` anywhere in it: the parameter is `tokens: &Tokens`, or `&Tokens` in a
/// pair).
fn takes_tokens(f: &Func) -> bool {
    f.sig.contains("Tokens")
}

/// Every design widget function that takes no tokens and is not on [`TOKENLESS`].
fn tokenless_unlisted(widgets: &[Func]) -> Vec<String> {
    design_widgets(widgets)
        .iter()
        .filter(|f| !takes_tokens(f))
        .filter(|f| !TOKENLESS.iter().any(|(id, _)| *id == f.id()))
        .map(Func::id)
        .collect()
}

/// **A2-004: "colors are baked into the type signatures"** (the audit's wording of the design path's promise; the book says it
/// as: *"Each function takes `&Tokens` first, then the same parameters as its unstyled `snora::widget::*` counterpart"*, `design.rs`'s
/// doc of `snora::design::widget`, and the design pages: a design widget reads its colors, spacing and radii from the tokens it is
/// given). The direction half of the same sentence is `every_widget_function_takes_a_direction_or_says_why_it_has_none`, above.
/// This is the same scan, on the design layer: **every `pub fn` of `snora-widgets/src/design/` that returns an element (or a type that
/// becomes one, or is the constructor of a builder whose `render` does) has `&Tokens` in its signature, or is on [`TOKENLESS`] with
/// its reason.** A design widget added with no tokens would draw from nothing the application chose, and nothing says so today.
///
/// **What it would not catch:** a function that takes the tokens and ignores them (each widget's own tests read the pixels), and a
/// design widget whose file is not under `design/`.
#[test]
fn every_design_widget_takes_the_tokens_or_says_why_it_has_none() {
    let widgets = widget_functions(&widget_crate_functions());
    let design = design_widgets(&widgets);
    assert!(
        design.len() >= 25,
        "the parser found {} design widget functions; it found 31 when this guard was written: it has stopped reading the design layer",
        design.len()
    );
    let missing = tokenless_unlisted(&widgets);
    println!(
        "{} design widget functions: {} take the tokens, {} are on TOKENLESS",
        design.len(),
        design.iter().filter(|f| takes_tokens(f)).count(),
        TOKENLESS.len()
    );
    assert!(
        missing.is_empty(),
        "these design widget functions return an element and take no `&Tokens`, and are not on `TOKENLESS`:\n  {}\n\
         A design widget reads its colors, spacing and radii from the tokens it is given (RFC-028, `design.rs`). A function that \
         has them by another route goes on `TOKENLESS` with its reason.",
        missing.join("\n  ")
    );
}

/// An entry that names no function, or a function that now takes the tokens, is stale; and every entry carries a reason.
#[test]
fn the_tokenless_list_is_live_and_every_entry_has_a_reason() {
    let widgets = design_widgets(&widget_functions(&widget_crate_functions()));
    for (id, reason) in TOKENLESS {
        assert!(
            !reason.trim().is_empty(),
            "{id}: a tokenless entry needs a reason"
        );
        let found = widgets.iter().find(|f| f.id() == id).unwrap_or_else(|| {
            panic!(
                "`TOKENLESS` names `{id}`, which is not a design widget function: remove the entry"
            )
        });
        assert!(
            !takes_tokens(found),
            "`{id}` takes the tokens now: remove it from `TOKENLESS`"
        );
    }
}

/// The scan is shown able to fail: a `pub fn` added to the design layer that returns an element and takes no tokens is reported, with
/// the id a reader looks for; the same function taking `&Tokens` is not; and a function outside `design/` is not in this scan at all.
/// (The same check on the real tree is planted in the breakage script, which edits `design/notice.rs`.)
#[test]
fn a_planted_design_widget_with_no_tokens_is_found() {
    let mut all = widget_crate_functions();
    let before = tokenless_unlisted(&widget_functions(&all));
    all.push(Func {
        file: "design/notice.rs".into(),
        owner: None,
        name: "banner".into(),
        sig: "banner<'a, Message>(text: &str, direction: LayoutDirection) -> Element<'a, Message> "
            .into(),
    });
    let after = tokenless_unlisted(&widget_functions(&all));
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    assert_eq!(
        after.last().map(String::as_str),
        Some("design/notice.rs::banner")
    );

    let mut with_tokens = widget_crate_functions();
    with_tokens.push(Func {
        file: "design/notice.rs".into(),
        owner: None,
        name: "banner".into(),
        sig: "banner<'a, Message>(tokens: &Tokens, text: &str) -> Element<'a, Message> ".into(),
    });
    assert_eq!(
        tokenless_unlisted(&widget_functions(&with_tokens)),
        before,
        "a design widget that takes the tokens is reported"
    );

    let mut outside = widget_crate_functions();
    outside.push(Func {
        file: "toolbar.rs".into(),
        owner: None,
        name: "toolbar".into(),
        sig: "toolbar<'a, Message>(direction: LayoutDirection) -> Element<'a, Message> ".into(),
    });
    assert_eq!(
        tokenless_unlisted(&widget_functions(&outside)),
        before,
        "a widget outside `design/` is not this scan's"
    );
}

// ---- a widget with a signature and no test (0.69 coverage, tranche 3, K3) -----------------------------------------------------------

/// **Every widget function that takes a direction, and the test that reads its mirror image.**
///
/// The guard above stops a widget from being added with no direction. It does not stop one from being added
/// with a direction and **no test of what the direction does**, which is the same failure one step later: the
/// parameter is there, the layout is left-to-right under it, and nothing fails. This table is that step.
///
/// One row per function the guard's own parser lists as taking a `LayoutDirection` (30 on the day it was
/// written, 35 from 0.74, when the four `*_maybe` buttons and `chip::filter` took one: RFC-151), as `(function, "file::test", call)`, **sorted by the function's file**, with a comment line before
/// each file's group. It is a literal list, **not derived from the source it guards** (a table built from the
/// functions would pass for a function with no test, which is the row). Reading it is a reviewer's job once.
///
/// What is checked, for each row:
/// - the test file exists and has a `#[test]` of that name;
/// - the test, **with the helper functions and constants of its own file that it names, and theirs in turn**,
///   reads `Rtl`, makes the call (`call`, a literal, because the design and the unstyled path share a function
///   name and one test could otherwise stand for both), and uses a mirror law ([`MIRROR_LAWS`]);
///
/// and, for the table as a whole, that it names every direction-taking function and no other (a function with
/// no row fails, a row with no function is dead), is sorted, and has the length the parser lists.
///
/// **A name in a body is not a law, and this says so:** a test that mentions `Rtl`, the call and a helper called
/// `assert_mirrored`, and then never calls it on that widget, passes. What the table stops is a widget with a
/// signature and **no test at all**, and a test that is renamed, moved or emptied of its law. That the law is
/// *applied to the widget* is what the planted-defect rows of each widget's own commit showed.
/// `(function, "file::test", call)`: thirty-nine rows.
type MirrorTable = [(&'static str, &'static str, &'static str); 39];

const MIRROR_TESTS: MirrorTable = [
    // snora-widgets/src/crumb.rs
    (
        "crumb.rs::app_breadcrumb",
        "mirrored_layout.rs::the_breadcrumb_is_a_mirror_image_and_its_separator_flips",
        "snora::widget::app_breadcrumb(",
    ),
    // snora-widgets/src/design/button.rs
    (
        "design/button.rs::danger_maybe",
        "disabled_button_look.rs::the_slash_is_beside_the_label_and_never_across_it",
        "button::danger_maybe(",
    ),
    (
        "design/button.rs::ghost_maybe",
        "disabled_button_look.rs::the_slash_is_beside_the_label_and_never_across_it",
        "button::ghost_maybe(",
    ),
    (
        "design/button.rs::primary_maybe",
        "disabled_button_look.rs::the_slash_is_beside_the_label_and_never_across_it",
        "button::primary_maybe(",
    ),
    (
        "design/button.rs::secondary_maybe",
        "disabled_button_look.rs::the_slash_is_beside_the_label_and_never_across_it",
        "button::secondary_maybe(",
    ),
    // snora-widgets/src/design/chip.rs
    (
        "design/chip.rs::filter",
        "disabled_button_look.rs::the_slash_is_beside_the_label_and_never_across_it",
        "chip::filter(",
    ),
    (
        "design/chip.rs::removable",
        "five_widgets_mirrored.rs::the_removable_chip_is_a_mirror_image",
        "chip::removable(",
    ),
    (
        "design/chip.rs::removable_with_tooltip",
        "five_widgets_mirrored.rs::the_removable_chip_is_a_mirror_image",
        "chip::removable_with_tooltip(",
    ),
    // snora-widgets/src/design/form.rs
    (
        "design/form.rs::checkbox",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::design::checkbox(",
    ),
    (
        "design/form.rs::radio_group",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::design::radio_group(",
    ),
    (
        "design/form.rs::select",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::design::select(",
    ),
    (
        "design/form.rs::slider",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::design::slider(",
    ),
    (
        "design/form.rs::text_input",
        "text_input.rs::the_field_is_a_mirror_image_and_something_moves",
        "snora::design::text_input(",
    ),
    (
        "design/form.rs::toggler",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::design::toggler(",
    ),
    // snora-widgets/src/design/notice.rs
    (
        "design/notice.rs::Notice::new",
        "five_widgets_mirrored.rs::a_notice_is_a_mirror_image_in_every_combination",
        "Notice::new(",
    ),
    // snora-widgets/src/design/progress.rs
    (
        "design/progress.rs::card",
        "five_widgets_mirrored.rs::the_progress_row_and_card_are_mirror_images",
        "progress::card(",
    ),
    (
        "design/progress.rs::row",
        "five_widgets_mirrored.rs::the_progress_row_and_card_are_mirror_images",
        "progress::row(",
    ),
    // snora-widgets/src/design/widget.rs
    (
        "design/widget.rs::app_breadcrumb",
        "mirrored_layout.rs::the_design_breadcrumb_is_a_mirror_image_and_its_separator_flips",
        "dw::app_breadcrumb(",
    ),
    (
        "design/widget.rs::app_footer",
        "five_widgets_mirrored.rs::both_footers_put_their_content_at_the_start_edge",
        "dw::app_footer(",
    ),
    (
        "design/widget.rs::app_header",
        "mirrored_layout.rs::the_header_is_a_mirror_image_in_every_variant",
        "dw::app_header(",
    ),
    (
        "design/widget.rs::app_side_bar",
        "mirrored_layout.rs::the_default_rail_is_a_mirror_image_on_both_paths",
        "dw::app_side_bar(",
    ),
    (
        "design/widget.rs::app_side_bar_with",
        "sidebar_labels.rs::beside_mirrors_under_rtl_design",
        "design::widget::app_side_bar_with(",
    ),
    (
        "design/widget.rs::app_tab_bar",
        "mirrored_layout.rs::the_tab_bar_is_a_mirror_image_and_so_is_each_tab",
        "dw::app_tab_bar(",
    ),
    (
        "design/widget.rs::context_menu",
        "menu_overlay/context.rs::a_menu_opens_at_the_start_edge_and_mirrors_under_rtl",
        "snora::design::widget::context_menu(",
    ),
    // snora-widgets/src/direction.rs
    (
        "direction.rs::row_dir",
        "mirrored_layout.rs::row_dir_and_row_dir_three_keep_logical_order_and_mirror_the_positions",
        "row_dir(",
    ),
    (
        "direction.rs::row_dir_three",
        "mirrored_layout.rs::row_dir_and_row_dir_three_keep_logical_order_and_mirror_the_positions",
        "row_dir_three(",
    ),
    // snora-widgets/src/footer.rs
    (
        "footer.rs::app_footer",
        "mirrored_layout.rs::the_skeleton_is_a_mirror_image",
        "snora::widget::app_footer(",
    ),
    // snora-widgets/src/form.rs
    (
        "form.rs::checkbox",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::checkbox(",
    ),
    (
        "form.rs::radio_group",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::radio_group(",
    ),
    (
        "form.rs::select",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::select(",
    ),
    (
        "form.rs::slider",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::slider(",
    ),
    (
        "form.rs::toggler",
        "form_controls.rs::each_of_the_five_is_a_mirror_image_and_something_moves",
        "snora::toggler(",
    ),
    // snora-widgets/src/form/text_input.rs
    (
        "form/text_input.rs::text_input",
        "text_input.rs::the_field_is_a_mirror_image_and_something_moves",
        "snora::text_input(",
    ),
    // snora-widgets/src/header.rs
    (
        "header.rs::app_header",
        "mirrored_layout.rs::the_header_is_a_mirror_image_in_every_variant",
        "snora::widget::app_header(",
    ),
    // snora-widgets/src/menu.rs
    (
        "menu.rs::context_menu",
        "menu_overlay/context.rs::a_menu_opens_at_the_start_edge_and_mirrors_under_rtl",
        "snora::widget::context_menu(",
    ),
    (
        "menu.rs::render_menu",
        "five_widgets_mirrored.rs::a_bare_render_menu_lays_out_its_icon_and_label_for_the_direction",
        "render_menu(",
    ),
    // snora-widgets/src/sidebar.rs
    (
        "sidebar.rs::app_side_bar",
        "mirrored_layout.rs::the_default_rail_is_a_mirror_image_on_both_paths",
        "snora::widget::app_side_bar(",
    ),
    (
        "sidebar.rs::app_side_bar_with",
        "mirrored_layout.rs::the_labelled_rail_mirrors_inside_itself",
        "snora::widget::app_side_bar_with(",
    ),
    // snora-widgets/src/tab.rs
    (
        "tab.rs::app_tab_bar",
        "mirrored_layout.rs::the_tab_bar_is_a_mirror_image_and_so_is_each_tab",
        "snora::widget::app_tab_bar(",
    ),
];

/// The helpers that assert the mirror law, each defined in the test files and each named for what it asserts:
/// a box at `lo + hi - x - w` under RTL, a drawn frame that is the other's reflection, or an order that reverses.
const MIRROR_LAWS: [&str; 6] = [
    "assert_mirrored",
    "assert_all_texts_mirrored",
    "assert_a_mirror_image",
    "assert_a_mirror_image_without_motion",
    "assert_beside_mirrors",
    "assert_order_mirrors",
];

/// A `fn`, `const` or `static` of a test file, with its text up to the next one. Nested items split a body,
/// which is harmless here: the reading below follows every name a text mentions.
struct Item {
    name: String,
    text: String,
    /// A `#[test]` is within the few lines before it.
    is_test: bool,
}

fn items_of(src: &str) -> Vec<Item> {
    let lines: Vec<&str> = src.lines().collect();
    let mut starts: Vec<(usize, String)> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let t = t
            .strip_prefix("pub(crate) ")
            .or_else(|| t.strip_prefix("pub "))
            .unwrap_or(t);
        for kw in ["fn ", "const ", "static "] {
            if let Some(rest) = t.strip_prefix(kw) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    starts.push((i, name));
                }
                break;
            }
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(k, (i, name))| {
            let end = starts.get(k + 1).map_or(lines.len(), |next| next.0);
            Item {
                name: name.clone(),
                text: lines[*i..end].join("\n"),
                is_test: lines[i.saturating_sub(6)..*i]
                    .iter()
                    .any(|l| l.trim() == "#[test]"),
            }
        })
        .collect()
}

fn contains_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(ident)
            && !text[i + word.len()..].chars().next().is_some_and(ident)
    })
}

/// A test's text, and the text of every item of its file that the text names, and so on until nothing new is
/// named.
fn reachable_text(items: &[Item], start: usize) -> String {
    let mut seen = vec![false; items.len()];
    seen[start] = true;
    let mut text = items[start].text.clone();
    loop {
        let mut grew = false;
        for (i, item) in items.iter().enumerate() {
            if !seen[i] && contains_word(&text, &item.name) {
                seen[i] = true;
                text.push('\n');
                text.push_str(&item.text);
                grew = true;
            }
        }
        if !grew {
            return text;
        }
    }
}

/// Why the test `test` in a file whose source is `src` does not hold the widget function, if it does not.
fn why_not_a_mirror_test(src: &str, test: &str, call: &str) -> Option<String> {
    let items = items_of(src);
    let Some(at) = items.iter().position(|i| i.name == test && i.is_test) else {
        return Some(format!("there is no `#[test] fn {test}` in the file"));
    };
    let text = reachable_text(&items, at);
    if !contains_word(&text, "Rtl") {
        return Some("the test never reads `Rtl`".to_owned());
    }
    if !text.contains(call) {
        return Some(format!("the test never makes the call `{call}`"));
    }
    if !MIRROR_LAWS.iter().any(|law| contains_word(&text, law)) {
        return Some(format!(
            "the test asserts none of the mirror laws ({})",
            MIRROR_LAWS.join(", ")
        ));
    }
    None
}

fn test_source(file: &str) -> Option<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(file);
    std::fs::read_to_string(path).ok()
}

/// What is wrong with a table, against the functions the parser lists: the whole check, so that a planted table
/// can be put through it. `source_of` returns a test file's text.
fn mirror_table_problems(
    table: &[(&str, &str, &str)],
    direction_taking: &BTreeSet<String>,
    source_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let ids: Vec<&str> = table.iter().map(|r| r.0).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    if sorted != ids {
        problems.push(
            "the table is not sorted by function (so by file): keep each file's group together"
                .to_owned(),
        );
    }
    for id in &ids {
        if !direction_taking.contains(*id) {
            problems.push(format!(
                "`{id}` is in the table and is not a widget function that takes a direction: remove the row"
            ));
        }
    }
    for id in direction_taking {
        if !ids.contains(&id.as_str()) {
            problems.push(format!(
                "`{id}` takes a `LayoutDirection` and has no row: add one naming the test that reads its mirror image, \
                 or write that test"
            ));
        }
    }
    for (id, named, call) in table {
        let Some((file, test)) = named.split_once("::") else {
            problems.push(format!("`{id}`: `{named}` is not `file::test`"));
            continue;
        };
        match source_of(file) {
            None => problems.push(format!("`{id}`: there is no test file `{file}`")),
            Some(src) => {
                if let Some(why) = why_not_a_mirror_test(&src, test, call) {
                    problems.push(format!("`{id}` -> `{named}`: {why}"));
                }
            }
        }
    }
    problems
}

fn direction_taking_ids() -> BTreeSet<String> {
    widget_functions(&widget_crate_functions())
        .iter()
        .filter(|f| f.takes_a_direction())
        .map(Func::id)
        .collect()
}

/// Every direction-taking widget function has a row, every row has its function, and each row's test reads
/// `Rtl`, makes the call and asserts a mirror law.
#[test]
fn every_direction_taking_widget_function_has_a_mirror_test() {
    let taking = direction_taking_ids();
    // The premise: the parser sees what it saw when the table was written, so an empty or short list cannot
    // make an empty or short table pass.
    assert_eq!(
        taking.len(),
        39,
        "the parser lists {} direction-taking widget functions, and the table was written for 39: {taking:?}",
        taking.len()
    );
    assert_eq!(MIRROR_TESTS.len(), 39);
    let problems = mirror_table_problems(&MIRROR_TESTS, &taking, &test_source);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// The check is shown able to fail, on a table put through it: a function with no row, a row with no function, a
/// test that does not exist, a file that does not exist, a test with no `Rtl`, no call or no law, and an unsorted
/// table. (The same checks on the real tree, by planting in a source file and renaming a test, are in the
/// breakage rows.)
#[test]
fn the_mirror_table_check_can_fail() {
    let taking = direction_taking_ids();
    let real = |file: &str| test_source(file);

    let problems_of = |table: &[(&str, &str, &str)], taking: &BTreeSet<String>| {
        mirror_table_problems(table, taking, &real)
    };
    // The real table is clean (the premise: every failure below is a change from it).
    assert!(problems_of(&MIRROR_TESTS, &taking).is_empty());

    // A widget function added with a direction and no row.
    let mut more = taking.clone();
    more.insert("design/toolbar.rs::toolbar".to_owned());
    let p = problems_of(&MIRROR_TESTS, &more);
    assert!(
        p.iter()
            .any(|m| m.contains("design/toolbar.rs::toolbar") && m.contains("has no row")),
        "{p:?}"
    );

    // A row for a function that is not there.
    let mut fewer = taking.clone();
    fewer.remove("tab.rs::app_tab_bar");
    let p = problems_of(&MIRROR_TESTS, &fewer);
    assert!(
        p.iter()
            .any(|m| m.contains("tab.rs::app_tab_bar") && m.contains("remove the row")),
        "{p:?}"
    );

    // One row changed at a time.
    let row = |i: usize, with: (&'static str, &'static str, &'static str)| -> MirrorTable {
        let mut t = MIRROR_TESTS;
        t[i] = with;
        t
    };
    let (id, named, call) = MIRROR_TESTS[0];
    let cases: [(&str, MirrorTable, &str); 6] = [
        (
            "a test renamed",
            row(
                0,
                (id, "mirrored_layout.rs::the_breadcrumb_was_renamed", call),
            ),
            "there is no `#[test] fn",
        ),
        (
            "an empty test name",
            row(0, (id, "mirrored_layout.rs::", call)),
            "there is no `#[test] fn",
        ),
        (
            "a file that is not there",
            row(0, (id, "no_such_file.rs::a_test", call)),
            "there is no test file",
        ),
        (
            "a call the test does not make",
            row(0, (id, named, "snora::widget::app_nothing(")),
            "never makes the call",
        ),
        (
            "a test with no direction (a count of tabs, no `Rtl`)",
            row(
                0,
                (id, "tab_bar_edges.rs::unstyled_bar_has_a_bottom_rule", call),
            ),
            "never reads `Rtl`",
        ),
        (
            "not a file::test",
            row(0, (id, "just_a_name", call)),
            "is not `file::test`",
        ),
    ];
    for (what, table, want) in cases {
        let p = problems_of(&table, &taking);
        assert!(
            !p.is_empty() && p.iter().any(|m| m.contains(want)),
            "{what}: the check found {p:?}, wanted one saying {want:?}"
        );
    }

    // An unsorted table.
    let mut swapped = MIRROR_TESTS;
    swapped.swap(0, 29);
    let p = problems_of(&swapped, &taking);
    assert!(p.iter().any(|m| m.contains("not sorted")), "{p:?}");

    // The three things a test must hold, on source text of their own.
    let law = "#[test]\nfn t() {\n    let d = LayoutDirection::Rtl;\n    snora::widget::thing(d);\n    assert_mirrored(a, b);\n}\nfn assert_mirrored() {}\n";
    assert_eq!(
        why_not_a_mirror_test(law, "t", "snora::widget::thing("),
        None
    );
    let no_rtl = law.replace("Rtl", "Ltr");
    assert!(
        why_not_a_mirror_test(&no_rtl, "t", "snora::widget::thing(")
            .unwrap()
            .contains("Rtl")
    );
    let no_law = law
        .replace("    assert_mirrored(a, b);\n", "")
        .replace("fn assert_mirrored() {}\n", "");
    assert!(
        why_not_a_mirror_test(&no_law, "t", "snora::widget::thing(")
            .unwrap()
            .contains("mirror laws")
    );
    // A helper the test names carries the reading: `Rtl` and the law behind a scene function.
    let via = "#[test]\nfn t() {\n    scene();\n}\nfn scene() {\n    let d = LayoutDirection::Rtl;\n    snora::widget::thing(d);\n    assert_mirrored(a, b);\n}\n";
    assert_eq!(
        why_not_a_mirror_test(via, "t", "snora::widget::thing("),
        None
    );
    // A function that is not a `#[test]` is not one.
    let not_a_test = law.replace("#[test]\n", "");
    assert!(
        why_not_a_mirror_test(&not_a_test, "t", "snora::widget::thing(")
            .unwrap()
            .contains("no `#[test] fn t`")
    );
}
