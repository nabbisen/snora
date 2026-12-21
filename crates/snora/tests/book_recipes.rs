//! RFC-155 C1 (B3-005, B3-001, B3-006, B3-007): **the recipes' catalog, primitives, format and status key are what the pages
//! say they are.**
//!
//! `docs/src/design/recipes/index.md` is the catalog of the recipes (`contributing/recipes.md`: "The catalog, with each recipe's status,
//! is the recipe index"), and `contributing/recipes.md` defines the nine-section format and the three statuses. Nothing read them:
//! `check-built-links.py` guards `SUMMARY.md`'s wiring and no script mentions the index, a heading or a status. This file reads the
//! pages as text (a guard must not add a markdown parser; the little read here is lines, table cells and backticks).
//!
//! # What these do not hold
//!
//! That a recipe's prose is true or its snippet is good (the compiled snippet is `examples/book_snippets`'s, and an advisor reads the
//! prose); the "Added" column and the version in a page's status line are records (a release's date), not held here.

mod source_scan;
use source_scan::read;

const RECIPES_DIR: &str = "docs/src/design/recipes";

// ---- B3-005: the catalog lists every recipe file ---------------------------------------------------------------------------

/// One row of the index's Catalog table: the link text, the link target (a file name), the Primitives cell, the Promotion status
/// cell and the Added cell, each as written (trimmed).
#[derive(Debug, Clone, PartialEq)]
struct Row {
    title: String,
    file: String,
    primitives: String,
    status: String,
    added: String,
}

/// The rows of the table under `## Catalog` (up to the next heading).
fn index_rows(index: &str) -> Vec<Row> {
    let section = index.split("## Catalog").nth(1).unwrap_or("");
    let section = section.split("\n## ").next().unwrap_or("");
    let mut rows = Vec::new();
    for line in section.lines().filter(|l| l.trim_start().starts_with('|')) {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split(" | ")
            .map(str::trim)
            .collect();
        // A link cell: `[Title](file.md)`.
        let Some(link) = cells.first().and_then(|c| c.strip_prefix('[')) else {
            continue;
        };
        let Some((title, rest)) = link.split_once("](") else {
            continue;
        };
        let Some(file) = rest.strip_suffix(')') else {
            continue;
        };
        if cells.len() != 4 {
            continue;
        }
        rows.push(Row {
            title: title.to_owned(),
            file: file.to_owned(),
            primitives: cells[1].to_owned(),
            status: cells[2].to_owned(),
            added: cells[3].to_owned(),
        });
    }
    rows
}

/// The recipe entries of `SUMMARY.md`: every `[Title](design/recipes/<file>.md)` that is not the index, as (title, file).
fn summary_entries(summary: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in summary.lines() {
        let Some(at) = line.find("](design/recipes/") else {
            continue;
        };
        let Some(open) = line[..at].rfind('[') else {
            continue;
        };
        let title = &line[open + 1..at];
        let file = line[at + "](design/recipes/".len()..].trim_end_matches(')');
        if file != "index.md" {
            out.push((title.to_owned(), file.to_owned()));
        }
    }
    out
}

/// The catalog rule over what was read: the recipe files, the index's rows, `SUMMARY.md`'s entries and each page's title (the text
/// after `# Recipe: `). **The sets are equal, each row's link text is the page's title, and `SUMMARY.md` lists each with the same
/// text.**
fn catalog_problems(
    files: &[String],
    rows: &[Row],
    summary: &[(String, String)],
    titles: &[(String, String)],
) -> Vec<String> {
    let mut p = Vec::new();
    let mut want = files.to_vec();
    want.sort();
    let mut in_index: Vec<String> = rows.iter().map(|r| r.file.clone()).collect();
    in_index.sort();
    let mut in_summary: Vec<String> = summary.iter().map(|(_, f)| f.clone()).collect();
    in_summary.sort();
    for f in &want {
        if !in_index.contains(f) {
            p.push(format!(
                "the recipe page `{f}` is not a row of the index's catalog"
            ));
        }
        if !in_summary.contains(f) {
            p.push(format!(
                "the recipe page `{f}` is not an entry of SUMMARY.md"
            ));
        }
    }
    for f in &in_index {
        if !want.contains(f) {
            p.push(format!(
                "the index's catalog lists `{f}`, which is not a file of the recipes directory"
            ));
        }
    }
    for f in &in_summary {
        if !want.contains(f) {
            p.push(format!(
                "SUMMARY.md lists `{f}`, which is not a file of the recipes directory"
            ));
        }
    }
    if in_index.windows(2).any(|w| w[0] == w[1]) {
        p.push("the index's catalog lists a recipe twice".to_owned());
    }
    for r in rows {
        match titles.iter().find(|(f, _)| *f == r.file) {
            Some((_, t)) if *t != r.title => p.push(format!(
                "the index calls `{}` \"{}\", its page is titled \"{t}\"",
                r.file, r.title
            )),
            _ => {}
        }
        if let Some((t, _)) = summary.iter().find(|(_, f)| *f == r.file)
            && *t != r.title
        {
            p.push(format!(
                "the index calls `{}` \"{}\", SUMMARY.md \"{t}\"",
                r.file, r.title
            ));
        }
    }
    p
}

fn recipe_files() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(source_scan::root().join(RECIPES_DIR))
        .expect("the recipes directory")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".md") && n != "index.md")
        .collect();
    v.sort();
    v
}

fn page_title(text: &str) -> String {
    text.lines()
        .next()
        .and_then(|l| l.strip_prefix("# Recipe: "))
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn read_titles(files: &[String]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|f| (f.clone(), page_title(&read(&format!("{RECIPES_DIR}/{f}")))))
        .collect()
}

/// **RFC-155 C1, B3-005: the catalog lists every recipe file.** The index (`design/recipes/index.md`, "Catalog") is where a reader finds
/// the recipes (`contributing/recipes.md`: "The catalog, with each recipe's status, is the recipe index"). Held here: **the files
/// of `docs/src/design/recipes/` other than `index.md`, the index's rows and `SUMMARY.md`'s recipe entries are the same set, none
/// twice; each row's link text is its page's title (`# Recipe: ...`); and `SUMMARY.md` uses the same text.** `check-built-links.py`
/// holds only that a page on disk is wired into the built book. **What it would not catch:** a row whose cells are wrong (the
/// primitives, B3-001; the status, B3-007), the "Added" version (a record), and a recipe that is a good page in the wrong place.
#[test]
fn the_catalog_lists_every_recipe_file() {
    let files = recipe_files();
    assert!(
        files.len() >= 6,
        "premise: the recipes directory is read and holds the six recipes: {files:?}"
    );
    let rows = index_rows(&read(&format!("{RECIPES_DIR}/index.md")));
    assert!(
        rows.len() >= 5,
        "premise: the catalog's rows are read: {rows:?}"
    );
    let summary = summary_entries(&read("docs/src/SUMMARY.md"));
    assert!(
        summary.len() >= 5,
        "premise: SUMMARY.md's recipe entries are read: {summary:?}"
    );
    let titles = read_titles(&files);
    assert!(
        titles.iter().all(|(_, t)| !t.is_empty()),
        "premise: every page has a `# Recipe:` title: {titles:?}"
    );
    let problems = catalog_problems(&files, &rows, &summary, &titles);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

#[test]
fn the_catalog_rule_passes_a_good_set_and_fails_each_edit() {
    let row = |title: &str, file: &str| Row {
        title: title.into(),
        file: file.into(),
        primitives: String::new(),
        status: "Recipe".into(),
        added: "v0.1".into(),
    };
    let files: Vec<String> = ["a.md", "b.md"].map(String::from).to_vec();
    let rows = vec![row("A", "a.md"), row("B", "b.md")];
    let summary: Vec<(String, String)> =
        vec![("A".into(), "a.md".into()), ("B".into(), "b.md".into())];
    let titles: Vec<(String, String)> =
        vec![("a.md".into(), "A".into()), ("b.md".into(), "B".into())];
    assert!(
        catalog_problems(&files, &rows, &summary, &titles).is_empty(),
        "the control passes"
    );
    let sees = |p: Vec<String>, needle: &str| {
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "expected `{needle}` in {p:?}"
        )
    };
    // A recipe page the index does not list; one SUMMARY.md does not list.
    let more: Vec<String> = ["a.md", "b.md", "c.md"].map(String::from).to_vec();
    sees(
        catalog_problems(&more, &rows, &summary, &titles),
        "`c.md` is not a row of the index",
    );
    sees(
        catalog_problems(&more, &rows, &summary, &titles),
        "`c.md` is not an entry of SUMMARY.md",
    );
    // A row for a file that is not there; an entry for one.
    let ghost_rows = vec![row("A", "a.md"), row("B", "b.md"), row("Z", "z.md")];
    sees(
        catalog_problems(&files, &ghost_rows, &summary, &titles),
        "lists `z.md`, which is not a file",
    );
    let ghost_summary: Vec<(String, String)> = vec![
        ("A".into(), "a.md".into()),
        ("B".into(), "b.md".into()),
        ("Z".into(), "z.md".into()),
    ];
    sees(
        catalog_problems(&files, &rows, &ghost_summary, &titles),
        "SUMMARY.md lists `z.md`",
    );
    // A row twice.
    let twice = vec![row("A", "a.md"), row("A", "a.md"), row("B", "b.md")];
    sees(catalog_problems(&files, &twice, &summary, &titles), "twice");
    // A title that differs: the page's, and SUMMARY.md's.
    let retitled: Vec<(String, String)> = vec![
        ("a.md".into(), "A, renamed".into()),
        ("b.md".into(), "B".into()),
    ];
    sees(
        catalog_problems(&files, &rows, &summary, &retitled),
        "its page is titled \"A, renamed\"",
    );
    let resummary: Vec<(String, String)> = vec![
        ("A, renamed".into(), "a.md".into()),
        ("B".into(), "b.md".into()),
    ];
    sees(
        catalog_problems(&files, &rows, &resummary, &titles),
        "SUMMARY.md \"A, renamed\"",
    );
    // The readers themselves, on literal text.
    let index = "# Recipe index\n\n## Catalog\n\n| Recipe | Primitives used | Promotion status | Added |\n|---|---|---|---|\n| [Empty state](empty-state.md) | `card::surface` | Recipe | v0.23 |\n\n## Status key\n\n| [Not a row](x.md) | a | b | c |\n";
    assert_eq!(
        index_rows(index),
        vec![Row {
            title: "Empty state".into(),
            file: "empty-state.md".into(),
            primitives: "`card::surface`".into(),
            status: "Recipe".into(),
            added: "v0.23".into()
        }]
    );
    assert_eq!(
        summary_entries(
            "- [Recipes](design/recipes/index.md)\n  - [Empty state](design/recipes/empty-state.md)\n- [Other](design/x.md)\n"
        ),
        vec![("Empty state".to_owned(), "empty-state.md".to_owned())]
    );
}

// ---- B3-001: the "Primitives used" cell is what the recipe's compiled snippet uses ----------------------------------------------

use std::collections::BTreeSet;

/// The modules of `snora::design` the catalog's cell names primitives of.
const MODULES: [&str; 5] = ["card", "button", "chip", "progress", "notice"];

/// The primitive a path names, if it names one: `card::surface` (a function of one of [`MODULES`], reached as `design::card::surface`,
/// or as `card::surface` after a `use`), `notice::Notice`, `control` (`design::control`) or `radio_group`. A path such as
/// `iced::widget::button::Style` names none: a module of [`MODULES`] counts only at the start of the path or right after `design`.
fn primitive_of(path: &str) -> Option<String> {
    let segs: Vec<&str> = path.split("::").filter(|s| !s.is_empty()).collect();
    if segs.last() == Some(&"radio_group") {
        return Some("radio_group".to_owned());
    }
    if segs.len() >= 2 && segs[segs.len() - 2..] == ["design", "control"] {
        return Some("control".to_owned());
    }
    for (i, seg) in segs.iter().enumerate() {
        if MODULES.contains(seg)
            && (i == 0 || segs[i - 1] == "design")
            && let Some(next) = segs.get(i + 1)
        {
            let item: String = next
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !item.is_empty() {
                return Some(format!("{seg}::{item}"));
            }
        }
    }
    None
}

/// The primitives a piece of Rust source uses: every path token (letters, digits, `_` and `::`) that names one.
fn primitives_of_source(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut token = String::new();
    for c in src.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || c == '_' || c == ':' {
            token.push(c);
        } else {
            out.extend(primitive_of(&token));
            token.clear();
        }
    }
    out
}

/// The backticked spans of `text`, with `outside`: those not inside parentheses, and `inside`: those inside.
fn spans(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut outside, mut inside) = (Vec::new(), Vec::new());
    let (mut depth, mut open): (i32, Option<String>) = (0, None);
    for c in text.chars() {
        match (c, open.as_mut()) {
            ('`', Some(_)) => {
                let s = open.take().unwrap();
                if depth > 0 {
                    inside.push(s)
                } else {
                    outside.push(s)
                }
            }
            ('`', None) => open = Some(String::new()),
            (c, Some(s)) => s.push(c),
            ('(', None) => depth += 1,
            (')', None) => depth -= 1,
            _ => {}
        }
    }
    (outside, inside)
}

/// A recipe page's section 5, "Snora primitives used": the text between `## 5.` and `## 6.`.
fn section_five(page: &str) -> String {
    let after = page.split("\n## 5.").nth(1).unwrap_or("");
    after.split("\n## 6.").next().unwrap_or("").to_owned()
}

/// The snippet file a page includes: the file name in `{{#include ../../../../examples/book_snippets/src/<file>:<anchor>}}`.
fn snippet_of(page: &str) -> Option<String> {
    let at = page.find("examples/book_snippets/src/")? + "examples/book_snippets/src/".len();
    let rest = &page[at..];
    Some(rest[..rest.find(':')?].to_owned())
}

/// The rule for one recipe: the primitives its cell names **outside parentheses** are exactly the primitives its compiled snippet
/// uses; those it names inside parentheses ("and optionally `chip::filter`") are named by the page's section 5 or used by the
/// snippet. `cell` is the row's Primitives cell, `page` the recipe page, `snippet` the compiled snippet's source.
fn primitives_problems(file: &str, cell: &str, page: &str, snippet: &str) -> Vec<String> {
    let mut p = Vec::new();
    let (outside, inside) = spans(cell);
    let required: BTreeSet<String> = outside.iter().filter_map(|s| primitive_of(s)).collect();
    let optional: BTreeSet<String> = inside.iter().filter_map(|s| primitive_of(s)).collect();
    let used = primitives_of_source(snippet);
    let named = primitives_of_source(&section_five(page).replace('`', " "));
    for r in required.difference(&used) {
        p.push(format!(
            "{file}: the index lists `{r}`, the compiled snippet does not use it"
        ));
    }
    for u in used.difference(&required) {
        p.push(format!(
            "{file}: the compiled snippet uses `{u}`, the index's cell does not list it"
        ));
    }
    for o in &optional {
        if !named.contains(o) && !used.contains(o) {
            p.push(format!("{file}: the index lists `{o}` as optional, neither section 5 nor the snippet names it"));
        }
    }
    if required.is_empty() {
        p.push(format!(
            "{file}: the index's cell names no primitive (read: {cell:?})"
        ));
    }
    p
}

/// **RFC-155 C1, B3-001: the index's "Primitives used" cell is the primitives the recipe's compiled snippet uses.** The index says,
/// for each recipe, which `snora::design` primitives it is built from ("Empty state: `card::surface`, `button::primary`"), and
/// `6b4876f` had to correct three of the four cells by hand, because nothing compared them with the code. Held here, **for each of
/// the index's rows: the primitives its cell names outside parentheses (`card::`, `button::`, `chip::`, `progress::`, `notice::`
/// functions, `design::control`, `radio_group`) are exactly the ones the snippet the recipe's page includes uses; those named inside
/// parentheses ("and optionally ...") are named by the page's section 5 or used by the snippet.** `style::*` helpers (text sizes,
/// colors) are not primitives of the cell and are left out on both sides. **What it would not catch:** a primitive used by the
/// recipe's prose and not by its snippet; a cell whose words are wrong around the names; a snippet that uses a primitive in a way
/// the page's prose contradicts.
#[test]
fn each_recipes_primitives_cell_is_what_its_snippet_uses() {
    let rows = index_rows(&read(&format!("{RECIPES_DIR}/index.md")));
    assert!(
        rows.len() >= 5,
        "premise: the catalog's rows are read: {rows:?}"
    );
    let mut all = Vec::new();
    for r in &rows {
        let page = read(&format!("{RECIPES_DIR}/{}", r.file));
        let snippet_file =
            snippet_of(&page).unwrap_or_else(|| panic!("{} includes no compiled snippet", r.file));
        let snippet = read(&format!("examples/book_snippets/src/{snippet_file}"));
        all.extend(primitives_problems(&r.file, &r.primitives, &page, &snippet));
    }
    assert!(all.is_empty(), "\n  {}\n", all.join("\n  "));
}

#[test]
fn the_primitives_rule_reads_what_it_is_for_and_fails_each_edit() {
    // The readers, on literal text: the control that they see what they are for.
    assert_eq!(
        primitive_of("snora::design::card::surface").as_deref(),
        Some("card::surface")
    );
    assert_eq!(
        primitive_of("card::surface").as_deref(),
        Some("card::surface")
    );
    assert_eq!(
        primitive_of("notice::Notice").as_deref(),
        Some("notice::Notice")
    );
    assert_eq!(primitive_of("design::control").as_deref(), Some("control"));
    assert_eq!(
        primitive_of("snora::design::control").as_deref(),
        Some("control")
    );
    assert_eq!(
        primitive_of("snora::radio_group").as_deref(),
        Some("radio_group")
    );
    assert_eq!(
        primitive_of("iced::widget::button::Style"),
        None,
        "an iced widget's own path is not a snora primitive"
    );
    assert_eq!(primitive_of("style::text::body_size"), None);
    let (out, inside) = spans(
        "`card::surface`, `button::ghost` (and optionally `chip::filter` for a pause toggle)",
    );
    assert_eq!(
        (out, inside),
        (
            vec!["card::surface".into(), "button::ghost".into()],
            vec!["chip::filter".into()]
        )
    );
    // A good recipe: the control passes.
    let page = "# Recipe: X\n\n## 5. Snora primitives used\n\n- `snora::design::card::surface`\n- `snora::design::chip::filter` (optional)\n\n## 6. Accessibility\n";
    let snippet = "use snora::design::{card, button};\nfn f() { card::surface(); button::ghost(); iced::widget::button::Style::default(); }\n";
    let cell = "`card::surface`, `button::ghost` (and optionally `chip::filter`)";
    let page = page.replace(
        "- `snora::design::chip::filter` (optional)",
        "- `snora::design::button::ghost`\n- `snora::design::chip::filter` (optional)",
    );
    assert!(
        primitives_problems("x.md", cell, &page, snippet).is_empty(),
        "{:?}",
        primitives_problems("x.md", cell, &page, snippet)
    );
    let sees = |p: Vec<String>, needle: &str| {
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "expected `{needle}` in {p:?}"
        )
    };
    // The cell lists a primitive the snippet does not use; the snippet uses one the cell lacks; an optional one nobody names.
    sees(
        primitives_problems(
            "x.md",
            "`card::surface`, `button::ghost`, `card::selected`",
            &page,
            snippet,
        ),
        "the compiled snippet does not use it",
    );
    sees(
        primitives_problems("x.md", "`card::surface`", &page, snippet),
        "uses `button::ghost`, the index's cell does not",
    );
    sees(
        primitives_problems(
            "x.md",
            "`card::surface`, `button::ghost` (and `progress::row`)",
            &page,
            snippet,
        ),
        "neither section 5 nor the snippet",
    );
    // The cell names nothing it can read.
    sees(
        primitives_problems("x.md", "`style::text::body_size`", &page, snippet),
        "names no primitive",
    );
}
