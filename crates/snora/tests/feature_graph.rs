//! Coverage tranche 4, P87 and P88 (B1-004, B1-022, B1-023, B1-020): **the Flags table and the feature graph of
//! `reference/feature-flags.md` say what the manifests and the sources do.**
//!
//! The page's **Flags** table lists six flags with a default mark each, and what each activates; its prose says which prefab widgets
//! style themselves with `snora-style` ("its own prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style themselves with
//! it internally"). `scripts/check-book-defaults.py` reads the page's `default = [..]` spellings, and the matrix compiles each flag
//! combination; **neither reads the table's Default column** (a ✅ turned ❌ passes), **nor compares the list "only when `widgets` is
//! *also* on" with the items `design.rs` actually gates**, which is how a card could stop needing `widgets` (or the page keep a name
//! the source dropped) with every build green.
//!
//! # What it reads
//!
//! - **P87, the table against `crates/snora/Cargo.toml`** (read by `source_scan`): the flags are exactly the features other than
//!   `default`; each ✅ is in `default` and each ❌ is not; `widgets` activates `dep:snora-widgets` and its row names the crate;
//!   `lucide-icons` and `svg-icons` are "Independent of `design`" on the page, and in the manifest neither names `design`, its crates
//!   or each other's, nor does `design` name an icon feature.
//! - **P87, the list against `design.rs`:** the names the row gives for "only when `widgets` is *also* on" (six names and "the five form
//!   controls") are **exactly** the items `design.rs` puts under `#[cfg(feature = "widgets")]`, in both directions.
//! - **P88, the prefab widgets and the style bridge:** each of the page's five widgets (`button`, `card`, `notice`, `chip`,
//!   `progress`) has a source file in `snora-widgets/src/design/` that imports `snora_style`; the modules `snora-widgets/src/design.rs`
//!   declares are the page's five **plus `form` and `widget`**, which the page does not list, and the reason each is not is written
//!   below and checked to be true.
//! - **The rules, on literal sources:** each rule is a pure function and is shown to fail on the edit it names.
//!
//! # What it would not catch
//!
//! That a table cell says anything true beyond the feature it names (what "Activates" means is the page's prose); and a style import
//! that is present and unused (clippy's). The page's *Four expressible configurations* table is held by the matrix and
//! `engine_only.rs` / `design_only.rs`.

mod source_scan;
use source_scan::{entries, feature, item_named, items, read};

/// The five form controls the page's "only when `widgets` is also on" list counts: written out, not read from the source.
const FORM_CONTROLS: [&str; 5] = ["checkbox", "radio_group", "select", "slider", "toggler"];

/// The prefab widgets of the page's list, which style themselves with `snora-style` (P88).
const BOOK_WIDGETS: [&str; 5] = ["button", "card", "notice", "chip", "progress"];

/// The two modules of `snora-widgets/src/design.rs` the page's sentence does not list, with why they are not (P88: "agree, or the
/// omission is explicit"). Each reason is checked: the file named holds the `snora_style::` path the reason says it does.
const OMITTED: [(&str, &str, &str); 2] = [
    (
        "form",
        "crates/snora-widgets/src/form.rs",
        "the five form controls are built in `snora-widgets/src/form.rs`, which reaches `snora_style::form::row` and `snora_style::color` by full path, so `design/form.rs` has no style import of its own",
    ),
    (
        "widget",
        "crates/snora-widgets/src/design/widget.rs",
        "the chrome (header, side bar, tab bar, footer, breadcrumb) calls `snora_style::{container, tab, text}` by full path, so `design/widget.rs` has no style import",
    ),
];

// ---- P87: the Flags table against the manifest ---------------------------------------------------------------------------

/// One row of the Flags table: the flag, whether it is marked on by default, and the Activates cell.
struct Flag {
    name: String,
    on: bool,
    activates: String,
}

/// The rows of the table under `## Flags`, in order.
fn flags(page: &str) -> Vec<Flag> {
    let mut out = Vec::new();
    let mut in_table = false;
    for line in page.lines() {
        if line.starts_with("## ") {
            in_table = line.trim() == "## Flags";
            continue;
        }
        if !in_table || !line.starts_with("| `") {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // `| a | b | c |` splits to ["", a, b, c, ""]
        let name = cells[1].trim_matches('`').to_owned();
        out.push(Flag {
            name,
            on: cells[2].contains('✅'),
            activates: cells[3].to_owned(),
        });
    }
    out
}

fn table_problems(page: &str, snora_manifest: &str) -> Vec<String> {
    let mut p = Vec::new();
    let table = flags(page);
    let real: Vec<String> = entries(snora_manifest, "features")
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| k != "default")
        .collect();
    for f in &real {
        if !table.iter().any(|t| &t.name == f) {
            p.push(format!("`{f}` is a feature of `crates/snora/Cargo.toml` and is not a row of the Flags table"));
        }
    }
    let default = feature(snora_manifest, "default").unwrap_or_default();
    for t in &table {
        if !real.contains(&t.name) {
            p.push(format!(
                "the Flags table lists `{}`, which `crates/snora/Cargo.toml` has no feature of",
                t.name
            ));
            continue;
        }
        let in_default = default.contains(&t.name);
        if t.on != in_default {
            p.push(format!(
                "the Flags table marks `{}` {}, and `default` {} it ({default:?})",
                t.name,
                if t.on {
                    "✅ (on by default)"
                } else {
                    "❌ (off by default)"
                },
                if in_default {
                    "contains"
                } else {
                    "does not contain"
                }
            ));
        }
    }
    match table.iter().find(|t| t.name == "widgets") {
        Some(w) if w.activates.contains("`snora-widgets`") => {}
        _ => p.push("the `widgets` row must say it activates the `snora-widgets` crate".to_owned()),
    }
    if !feature(snora_manifest, "widgets")
        .unwrap_or_default()
        .contains(&"dep:snora-widgets".to_owned())
    {
        p.push("`widgets` must activate `dep:snora-widgets`".to_owned());
    }
    for icon in ["lucide-icons", "svg-icons"] {
        match table.iter().find(|t| t.name == icon) {
            Some(r) if r.activates.contains("Independent of `design`") => {}
            _ => p.push(format!(
                "the `{icon}` row must say \"Independent of `design`\""
            )),
        }
        for s in feature(snora_manifest, icon).unwrap_or_default() {
            if s.contains("design") || s.contains("snora-style") {
                p.push(format!("the manifest's `{icon}` names `{s}`: an icon feature must not name `design` or its crates (the page: independent)"));
            }
        }
    }
    for s in feature(snora_manifest, "design").unwrap_or_default() {
        if s.contains("lucide") || s.contains("svg") {
            p.push(format!("the manifest's `design` names `{s}`: `design` must not name an icon feature (the page: independent)"));
        }
    }
    p
}

// ---- P87: the list against design.rs --------------------------------------------------------------------------------------

/// The names of `design.rs` under `#[cfg(feature = "widgets")]`, and the page's "only when `widgets` is also on" list; problems if
/// they differ in either direction.
fn only_with_widgets_problems(page: &str, design_rs: &str) -> Vec<String> {
    let mut p = Vec::new();
    let row = page
        .lines()
        .find(|l| l.starts_with("| `design` |"))
        .unwrap_or("");
    let activates = row.split('|').nth(3).unwrap_or("");
    let Some((_, tail)) = activates.split_once("only when `widgets` is *also* on") else {
        return vec!["the `design` row of the Flags table lost its \"only when `widgets` is *also* on\" list".to_owned()];
    };
    let listed: Vec<&str> = tail.split('`').skip(1).step_by(2).collect();
    let five = tail.contains("the five form controls");
    let mut gated: Vec<String> = items(design_rs)
        .into_iter()
        .filter(|i| i.gated_on("widgets"))
        .flat_map(|i| i.names)
        .collect();
    gated.sort();
    for name in &gated {
        let ok =
            listed.contains(&name.as_str()) || (five && FORM_CONTROLS.contains(&name.as_str()));
        if !ok {
            p.push(format!(
                "`{name}` is under `#[cfg(feature = \"widgets\")]` in design.rs and the Flags table's \"only when `widgets` is also on\" list does not name it"
            ));
        }
    }
    for name in &listed {
        if !gated.iter().any(|g| g == name) {
            p.push(format!("the page lists `{name}` as available only with `widgets`, and design.rs has no such item under that gate"));
        }
    }
    if !five {
        p.push("the list lost \"the five form controls\"".to_owned());
    }
    for control in FORM_CONTROLS {
        if !gated.iter().any(|g| g == control) {
            p.push(format!("the form control `{control}` is not under `#[cfg(feature = \"widgets\")]` in design.rs"));
        }
    }
    p
}

// ---- P88: the prefab widgets and the style bridge ------------------------------------------------------------------------

/// Whether `src` imports `snora_style` (a `use` line naming it; `//` comments dropped).
fn imports_style(src: &str) -> bool {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]).trim())
        .any(|l| (l.starts_with("use ") || l.starts_with("pub use ")) && l.contains("snora_style"))
}

/// The names the page's sentence "its own prefab widgets (`a`, `b`, ..) style themselves with it internally" lists.
fn book_widgets(page: &str) -> Vec<String> {
    let flat = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = flat
        .find("prefab widgets (")
        .expect("the sentence \"its own prefab widgets (..)\" in feature-flags.md");
    let inside = &flat[at + "prefab widgets (".len()..];
    let inside = &inside[..inside.find(')').expect("its closing parenthesis")];
    inside
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// `modules`: the `pub mod` names of `snora-widgets/src/design.rs`; `sources`: (module, its source text) for each.
fn style_import_problems(
    book: &[String],
    modules: &[String],
    sources: &[(String, String)],
) -> Vec<String> {
    let mut p = Vec::new();
    for m in book {
        match sources.iter().find(|(n, _)| n == m) {
            Some((_, src)) if imports_style(src) => {}
            Some(_) => p.push(format!("snora-widgets/src/design/{m}.rs does not import `snora_style`, and the page says `{m}` styles itself with it")),
            None => p.push(format!("the page lists `{m}` and snora-widgets/src/design.rs has no such module")),
        }
    }
    for m in modules {
        if !book.contains(m) && !OMITTED.iter().any(|(o, _, _)| o == m) {
            p.push(format!("snora-widgets/src/design.rs declares `pub mod {m}`, which the page's list does not name and OMITTED does not explain"));
        }
    }
    for (o, _, _) in OMITTED {
        if book.iter().any(|b| b == o) {
            p.push(format!("the page now lists `{o}` among the widgets that style themselves with snora-style: remove it from OMITTED"));
        }
        if !modules.iter().any(|m| m == o) {
            p.push(format!("OMITTED names `{o}`, which snora-widgets/src/design.rs no longer declares: remove it"));
        }
    }
    p
}

fn assert_none(problems: Vec<String>) {
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

fn page() -> String {
    read("docs/src/reference/feature-flags.md")
}

/// **P87 (B1-022, B1-023): the Flags table's flags, defaults and independence are the manifest's.**
/// The page: "| `widgets` | ✅ |", "| `design` | ❌ |", "Independent of `design`".
///
/// **What it would not catch:** a cell whose words are wrong and whose mark is right; and a feature added to the manifest *with* a
/// matching row that nobody checked (the table and the manifest then agree).
#[test]
fn the_flags_table_is_the_manifests() {
    assert_none(table_problems(&page(), &read("crates/snora/Cargo.toml")));
}

/// **P87 (B1-004): the list "only when `widgets` is also on" is what `design.rs` gates.** `cards.md` names no feature, and the table
/// does: this is where a card that stopped needing `widgets` (or the table keeping a name the source dropped) is seen.
///
/// **What it would not catch:** that an item the list names does what its own page says.
#[test]
fn the_only_with_widgets_list_is_what_design_rs_gates() {
    assert_none(only_with_widgets_problems(
        &page(),
        &read("crates/snora/src/design.rs"),
    ));
}

/// **P88 (B1-020): the five prefab widgets import the style bridge, and the two modules the page does not list are named and explained.**
/// The page: "its own prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style themselves with it internally — not to
/// re-export it". `snora-widgets/src/design.rs` declares **seven** modules; the page lists five, and this holds that the other two
/// are a stated omission with a reason that is true today.
///
/// **What it would not catch:** a widget that imports `snora_style` and draws a color of its own anyway (the drawn tests do).
#[test]
fn the_five_prefab_widgets_import_snora_style_and_the_other_two_modules_say_why_not() {
    let book = book_widgets(&page());
    assert_eq!(
        book, BOOK_WIDGETS,
        "the page's list, read from its sentence, is not the one this test names"
    );
    let design = read("crates/snora-widgets/src/design.rs");
    let modules: Vec<String> = items(&design)
        .into_iter()
        .filter(|i| i.head.starts_with("pub mod "))
        .flat_map(|i| i.names)
        .collect();
    let sources: Vec<(String, String)> = modules
        .iter()
        .map(|m| {
            (
                m.clone(),
                read(&format!("crates/snora-widgets/src/design/{m}.rs")),
            )
        })
        .collect();
    assert_none(style_import_problems(&book, &modules, &sources));
    assert_eq!(
        modules.len(),
        7,
        "snora-widgets/src/design.rs declares seven modules (the page's five, `form` and `widget`): {modules:?}"
    );
    for (module, file, reason) in OMITTED {
        assert!(
            read(file).contains("snora_style::"),
            "{module}: the reason given for its omission is \"{reason}\", and {file} no longer has a `snora_style::` path"
        );
    }
}

/// The premise: the page, the manifest and the sources are read, and have what the rules look for.
#[test]
fn the_page_and_the_sources_are_read_and_have_what_the_rules_look_for() {
    let table = flags(&page());
    assert_eq!(
        table.len(),
        6,
        "the Flags table has six rows (`system-appearance` joined in RFC-144 step 3): {:?}",
        table.iter().map(|f| &f.name).collect::<Vec<_>>()
    );
    assert!(
        table.iter().any(|f| f.on) && table.iter().any(|f| !f.on),
        "the table's marks were not read"
    );
    assert!(
        items(&read("crates/snora/src/design.rs"))
            .iter()
            .any(|i| i.gated_on("widgets"))
    );
}

// ---- the rules, shown to see what they are for, on literal sources -----------------------------------------------------

const GOOD_PAGE: &str = "\
## Flags

| Flag | Default | Activates |
|---|---|---|
| `widgets` | ✅ | `snora-widgets` crate; `snora::widget::*` re-exports |
| `iced-default` | ✅ | iced's own default features |
| `design` | ❌ | `snora-design`; and, only when `widgets` is *also* on, `widget`, `button`, `card`, `notice`, `chip`, `progress`, `text_input` and the five form controls |
| `lucide-icons` | ❌ | `Icon::Lucide`. Independent of `design`. |
| `svg-icons` | ❌ | `Icon::Svg`. Independent of `design`. |

## Four expressible configurations

| `widgets` | `design` | What you get |
| `x` | ✅ | not a flag row |

its own
prefab widgets (`button`, `card`, `notice`,
`chip`, `progress`) style themselves with it internally.
";

const GOOD_MANIFEST: &str = r#"
[features]
default = ["widgets", "iced-default"]
iced-default = ["iced/default"]
widgets = ["dep:snora-widgets"]
design = ["dep:snora-design", "dep:snora-style", "snora-widgets?/design"]
lucide-icons = ["snora-core/lucide-icons", "snora-widgets?/lucide-icons"]
svg-icons = ["snora-core/svg-icons", "iced/svg"]
"#;

const GOOD_DESIGN: &str = r#"
pub use snora_design::Tokens;
#[cfg(feature = "widgets")]
pub mod widget {}
#[cfg(feature = "widgets")]
pub mod button {}
#[cfg(feature = "widgets")]
pub mod card {}
#[cfg(feature = "widgets")]
pub mod notice {}
#[cfg(feature = "widgets")]
pub mod chip {}
#[cfg(feature = "widgets")]
pub mod progress {}
#[cfg(feature = "widgets")]
pub use snora_widgets::design::form::{checkbox, radio_group, select, slider, text_input, toggler};
"#;

#[test]
fn the_table_rule_passes_a_good_page_and_fails_each_edit() {
    assert_none(table_problems(GOOD_PAGE, GOOD_MANIFEST));
    let cases: [(&str, String, String, &str); 6] = [
        (
            "a tick turned into a cross",
            GOOD_PAGE.replace("| `widgets` | ✅", "| `widgets` | ❌"),
            GOOD_MANIFEST.into(),
            "marks `widgets` ❌",
        ),
        (
            "a cross turned into a tick",
            GOOD_PAGE.replace("| `design` | ❌", "| `design` | ✅"),
            GOOD_MANIFEST.into(),
            "marks `design` ✅",
        ),
        (
            "a feature with no row",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("[features]", "[features]\nextra = []"),
            "`extra` is a feature",
        ),
        (
            "a row with no feature",
            GOOD_PAGE.replace("| `svg-icons` |", "| `phantom` |"),
            GOOD_MANIFEST.into(),
            "`phantom`, which",
        ),
        (
            "an icon feature naming design",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("\"iced/svg\"]", "\"iced/svg\", \"snora-widgets?/design\"]"),
            "an icon feature must not name `design`",
        ),
        (
            "widgets no longer activating its crate",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("widgets = [\"dep:snora-widgets\"]", "widgets = []"),
            "`widgets` must activate",
        ),
    ];
    for (what, page, manifest, expect) in cases {
        let found = table_problems(&page, &manifest);
        assert!(
            found.iter().any(|f| f.contains(expect)),
            "{what}: expected a problem naming {expect:?}, got {found:?}"
        );
    }
}

#[test]
fn the_list_rule_passes_a_good_pair_and_fails_each_edit_in_both_directions() {
    assert_none(only_with_widgets_problems(GOOD_PAGE, GOOD_DESIGN));
    let w = "#[cfg(feature = \"widgets\")]\n";
    let ungated = GOOD_DESIGN.replace(&format!("{w}pub mod card {{}}"), "pub mod card {}");
    assert!(
        only_with_widgets_problems(GOOD_PAGE, &ungated)
            .iter()
            .any(|f| f.contains("lists `card` as available only with `widgets`")),
        "design::card gated on `design` alone: the page lists it, the source does not gate it"
    );
    let extra = format!("{GOOD_DESIGN}{w}pub mod banner {{}}\n");
    assert!(
        only_with_widgets_problems(GOOD_PAGE, &extra)
            .iter()
            .any(|f| f.contains("`banner` is under")),
        "an item gated on `widgets` that the list does not name"
    );
    let dropped_form = GOOD_PAGE.replace(" and the five form controls", "");
    assert!(
        only_with_widgets_problems(&dropped_form, GOOD_DESIGN)
            .iter()
            .any(|f| f.contains("lost \"the five form controls\""))
    );
    let unlisted = GOOD_PAGE.replace("`progress`, `text_input` and", "`text_input` and");
    assert!(
        only_with_widgets_problems(&unlisted, GOOD_DESIGN)
            .iter()
            .any(|f| f.contains("`progress` is under"))
    );
}

#[test]
fn the_style_rule_passes_a_good_set_and_fails_each_edit() {
    let book: Vec<String> = BOOK_WIDGETS.iter().map(|s| (*s).to_owned()).collect();
    let modules: Vec<String> = [
        "button", "card", "notice", "chip", "progress", "form", "widget",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let good = |m: &String| (m.clone(), "use snora_style as style;\n".to_owned());
    let sources: Vec<(String, String)> = modules.iter().map(good).collect();
    assert_none(style_import_problems(&book, &modules, &sources));

    let mut local = sources.clone();
    local[3].1 = "// use snora_style as style;\nconst CHIP_FILL: u32 = 0xff00ff;\n".to_owned();
    assert!(
        style_import_problems(&book, &modules, &local)
            .iter()
            .any(|f| f.contains("design/chip.rs does not import `snora_style`")),
        "chip styled with a local color: the commented-out import does not count"
    );
    let mut extra = modules.clone();
    extra.push("banner".to_owned());
    assert!(
        style_import_problems(&book, &extra, &sources)
            .iter()
            .any(|f| f.contains("`pub mod banner`")),
        "a module nobody explained"
    );
    let mut listed = book.clone();
    listed.push("form".to_owned());
    assert!(
        style_import_problems(&listed, &modules, &sources)
            .iter()
            .any(|f| f.contains("remove it from OMITTED")),
        "the page now lists `form`"
    );
    assert!(
        imports_style("pub use snora_style::button;\n")
            && !imports_style("let x = snora_style::button::primary;\n"),
        "an import is a `use` line"
    );
    assert_eq!(
        item_named(&items("pub mod a;\n"), "a").map(|i| i.line),
        Some(1)
    );
}

// ---- RFC-155 C1 (B2-042): the three usage paths of `design/overview.md` resolve the way the page labels them -------------------

/// One `snora = { .. }` line of a usage-path block: whether snora's own default features are on, and the features it names.
#[derive(Debug, PartialEq)]
struct Usage {
    label: String,
    default_features: bool,
    features: Vec<String>,
}

/// The usage paths under `## Three usage paths`: for each bold label (`**Minimal**`, ...), the `snora = { .. }` line of the `toml`
/// block that follows it.
fn usage_paths(page: &str) -> Vec<Usage> {
    let section = page.split("## Three usage paths").nth(1).unwrap_or("");
    let section = section.split("\n## ").next().unwrap_or("");
    let mut out = Vec::new();
    let mut label = None;
    let mut in_block = false;
    for line in section.lines() {
        if let Some(rest) = line.strip_prefix("**")
            && let Some(end) = rest.find("**")
        {
            label = Some(rest[..end].to_owned());
        } else if line.starts_with("```toml") {
            in_block = true;
        } else if line.starts_with("```") {
            in_block = false;
        } else if in_block && line.trim_start().starts_with("snora = ") {
            let line = source_scan::strip_comment(line);
            let compact = source_scan::compact(line);
            let features = compact
                .split("features=[")
                .nth(1)
                .and_then(|rest| rest.split(']').next())
                .map(source_scan::strings)
                .unwrap_or_default();
            out.push(Usage {
                label: label.take().unwrap_or_default(),
                default_features: !compact.contains("default-features=false"),
                features,
            });
        }
    }
    out
}

/// What cargo resolves for `snora` with `usage`'s features: the workspace crates it turns on, and the features of `iced` it asks
/// for, read from the manifests by following each feature's list (`dep:x` switches a dependency on, `x/f` switches it on and asks
/// for `f` in it, `x?/f` asks for `f` only if `x` is already on, a bare name is another feature of the same crate). Only the
/// workspace crates' own manifests are followed; a dependency's default features are not (the workspace root names none of them).
#[derive(Debug, Default, PartialEq)]
struct Resolved {
    crates: std::collections::BTreeSet<String>,
    iced: std::collections::BTreeSet<String>,
}

fn resolve(manifests: &[(String, String)], usage: &Usage) -> Resolved {
    use std::collections::{BTreeMap, BTreeSet};
    let manifest = |name: &str| {
        manifests
            .iter()
            .find(|(d, _)| d == name)
            .map(|(_, t)| t.as_str())
    };
    let mut on: BTreeMap<String, BTreeSet<String>> = BTreeMap::new(); // crate -> its features asked for
    on.entry("snora".into()).or_default();
    let ask = |on: &mut BTreeMap<String, BTreeSet<String>>, krate: &str, f: &str| -> bool {
        on.entry(krate.to_owned()).or_default().insert(f.to_owned())
    };
    if usage.default_features {
        ask(&mut on, "snora", "default");
    }
    for f in &usage.features {
        ask(&mut on, "snora", f);
    }
    let mut out = Resolved::default();
    // Dependencies that are not optional are on whenever their crate is.
    loop {
        let mut changed = false;
        let crates: Vec<String> = on.keys().cloned().collect();
        for krate in crates {
            let Some(text) = manifest(&krate) else {
                continue;
            };
            for (dep, value) in entries(text, "dependencies") {
                if dep.starts_with("snora")
                    && !value.contains("optional=true")
                    && !on.contains_key(&dep)
                {
                    on.entry(dep).or_default();
                    changed = true;
                }
            }
            let asked: Vec<String> = on[&krate].iter().cloned().collect();
            for f in asked {
                for item in feature(text, &f).unwrap_or_default() {
                    if let Some(dep) = item.strip_prefix("dep:") {
                        if dep.starts_with("snora") && !on.contains_key(dep) {
                            on.entry(dep.to_owned()).or_default();
                            changed = true;
                        }
                    } else if let Some((dep, sub)) = item.split_once('/') {
                        let (dep, weak) = dep.strip_suffix('?').map_or((dep, false), |d| (d, true));
                        if dep == "iced" {
                            out.iced.insert(sub.to_owned());
                        } else if dep.starts_with("snora") && (!weak || on.contains_key(dep)) {
                            changed |= ask(&mut on, dep, sub);
                        }
                    } else {
                        changed |= ask(&mut on, &krate, &item);
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    out.crates = on.into_keys().collect();
    out
}

/// The rule: each path resolves the crates its label promises. `Minimal` (no design feature; iced's default theme only) turns on
/// neither `snora-widgets`, `snora-style` nor `snora-design`, and asks nothing of iced; `Default` turns on `snora-widgets` and iced's
/// defaults, and not `snora-design`; `Design` turns on all three.
fn usage_path_problems(page: &str, manifests: &[(String, String)]) -> Vec<String> {
    let mut p = Vec::new();
    let paths = usage_paths(page);
    let labels: Vec<&str> = paths.iter().map(|u| u.label.as_str()).collect();
    if labels != ["Minimal", "Default", "Design"] {
        p.push(format!(
            "the page's usage paths are {labels:?}, expected Minimal, Default, Design in that order"
        ));
    }
    for u in &paths {
        let r = resolve(manifests, u);
        let has = |c: &str| r.crates.contains(c);
        let mut want = |ok: bool, what: &str| {
            if !ok {
                p.push(format!(
                    "{}: {what} (resolved crates {:?}, iced features {:?})",
                    u.label, r.crates, r.iced
                ));
            }
        };
        match u.label.as_str() {
            "Minimal" => {
                want(
                    !has("snora-widgets") && !has("snora-style") && !has("snora-design"),
                    "turns on a widget, style or design crate",
                );
                want(
                    r.iced.is_empty(),
                    "asks iced for features (the label says iced's own default theme only, by an application that names its own)",
                );
            }
            "Default" => {
                want(has("snora-widgets"), "does not turn on snora-widgets");
                want(
                    r.iced.contains("default"),
                    "does not ask for iced's default features",
                );
                want(!has("snora-design"), "turns on snora-design");
            }
            "Design" => {
                want(
                    has("snora-widgets") && has("snora-style") && has("snora-design"),
                    "does not turn on all of snora-widgets, snora-style and snora-design",
                );
            }
            _ => {}
        }
    }
    p
}

/// **RFC-155 C1, B2-042: the three TOML blocks of `design/overview.md`, "Three usage paths", resolve the way their labels say.**
/// "**Minimal** — no design feature; iced's default theme only" is `default-features = false`; **Default** is snora's existing layout
/// and prefab widgets; **Design** adds the tokens. Held here: **read the page's three `snora = { .. }` lines and follow the
/// features through `crates/snora/Cargo.toml` and the crates it names**; Minimal turns on none of `snora-widgets`, `snora-style`,
/// `snora-design` and asks iced for nothing, Default turns on `snora-widgets` and iced's `default` and not `snora-design`, Design
/// turns on all three. The version is held by `scripts/check-version-snippets.sh`. **What it would not catch:** what a crate
/// *builds* with its features on (the matrix and `check-dependency-edges.sh` hold that); a dependency's own default features (the
/// workspace root names none of them); that "iced's default theme" is what a build without the design feature draws.
#[test]
fn the_three_usage_paths_resolve_the_way_the_page_labels_them() {
    let page = read("docs/src/design/overview.md");
    let paths = usage_paths(&page);
    assert_eq!(
        paths.len(),
        3,
        "premise: the page has three usage paths, read: {paths:?}"
    );
    assert!(
        paths[1].default_features
            && paths[1].features.is_empty()
            && !paths[0].default_features
            && paths[2].features == ["widgets", "design"],
        "premise: the blocks are read as written: {paths:?}"
    );
    let manifests = source_scan::crate_manifests();
    assert_none(usage_path_problems(&page, &manifests));
}

#[test]
fn the_usage_path_rule_sees_each_edit_it_names() {
    let manifests = source_scan::crate_manifests();
    let page = read("docs/src/design/overview.md");
    let good = usage_path_problems(&page, &manifests);
    assert!(
        good.is_empty(),
        "premise: the real page and manifests pass: {good:?}"
    );
    // `MINOR` in an edit is the version the page gives now, so a minor bump breaks no edit (found at the 0.74 cut).
    let minor = env!("CARGO_PKG_VERSION").rsplit_once('.').expect("X.Y.Z").0;
    let edit_page = |from: &str, to: &str| {
        let (from, to) = (&from.replace("MINOR", minor), &to.replace("MINOR", minor));
        assert_eq!(
            page.matches(from).count(),
            1,
            "premise: `{from}` occurs once on the page"
        );
        page.replace(from, to)
    };
    let edit_manifest = |krate: &str, from: &str, to: &str| -> Vec<(String, String)> {
        manifests
            .iter()
            .map(|(d, t)| {
                if d == krate {
                    assert_eq!(
                        t.matches(from).count(),
                        1,
                        "premise: `{from}` occurs once in {krate}'s manifest"
                    );
                    (d.clone(), t.replace(from, to))
                } else {
                    (d.clone(), t.clone())
                }
            })
            .collect()
    };
    let sees = |problems: Vec<String>, needle: &str| {
        assert!(
            problems.iter().any(|p| p.contains(needle)),
            "expected a problem naming `{needle}`, got {problems:?}"
        )
    };
    // The page: Minimal loses `default-features = false` (it then turns on widgets and iced's defaults); Default gains it.
    sees(
        usage_path_problems(
            &edit_page(
                "snora = { version = \"MINOR\", default-features = false }",
                "snora = { version = \"MINOR\" }",
            ),
            &manifests,
        ),
        "Minimal: turns on a widget",
    );
    sees(
        usage_path_problems(
            &edit_page(
                "snora = { version = \"MINOR\" }   #",
                "snora = { version = \"MINOR\", default-features = false }   #",
            ),
            &manifests,
        ),
        "Default: does not turn on snora-widgets",
    );
    // Design loses `design`.
    sees(
        usage_path_problems(
            &edit_page(
                "features = [\"widgets\", \"design\"]",
                "features = [\"widgets\"]",
            ),
            &manifests,
        ),
        "Design: does not turn on all",
    );
    // The manifests: `default` gains `design` (Default then turns snora-design on); `widgets` stops pulling the crate.
    sees(
        usage_path_problems(
            &page,
            &edit_manifest(
                "snora",
                "default = [\"widgets\", \"iced-default\"]",
                "default = [\"widgets\", \"design\", \"iced-default\"]",
            ),
        ),
        "Default: turns on snora-design",
    );
    sees(
        usage_path_problems(
            &page,
            &edit_manifest("snora", "widgets = [\"dep:snora-widgets\"]", "widgets = []"),
        ),
        "Default: does not turn on snora-widgets",
    );
    // `design` turns nothing on: Design no longer turns on all three. (Dropping only `dep:snora-design` or only `dep:snora-style`
    // is not an edit this sees, and rightly: with `widgets` on, `snora-widgets?/design` reaches both through `snora-widgets`' own
    // `design`, which names them.)
    sees(
        usage_path_problems(
            &page,
            &edit_manifest(
                "snora",
                "design = [\"dep:snora-design\", \"dep:snora-style\", \"snora-widgets?/design\"]",
                "design = []",
            ),
        ),
        "Design: does not turn on all",
    );
    // A non-optional `snora-design` dependency: Minimal turns it on.
    sees(
        usage_path_problems(
            &page,
            &edit_manifest(
                "snora",
                "snora-design = { workspace = true, optional = true }",
                "snora-design = { workspace = true }",
            ),
        ),
        "Minimal: turns on a widget, style or design crate",
    );
    // The page loses a path.
    sees(
        usage_path_problems(&page.replace("**Design** —", "**Designs** —"), &manifests),
        "usage paths are",
    );
}
