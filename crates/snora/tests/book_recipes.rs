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
