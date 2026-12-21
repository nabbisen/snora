//! RFC-155 C1 (A2-101, D2-12, D2-15, D2-19, D2-22, D2-20, C2-B15): **the pipeline that measures the two budgets, and the figures it
//! is read against, are what the budget pages say they are.**
//!
//! Two CSVs (`binary-size.csv`, `compile-time.csv`) are written by two workflows on a release tag, and three pages say what that
//! pipeline guarantees: that the measurement is cold (`build-cost-budget.md`), that a row is appended per tag and by nobody else
//! (`binary-size-budget.md`), that the figures are internally consistent, and that the 150 KiB bar is one number. Nothing read them
//! together; `check-budget-prose.py` reads the *prose against the last row*, and holds no more than its header lists.
//!
//! This file reads the CSV, the two workflows, `measure-compile-time.sh` and `append-binary-size-row.sh` as text, and runs the
//! append script and `check-budget-csv-commits.sh` on fixtures in `CARGO_TARGET_TMPDIR` (never on the real CSV or the real history).
//!
//! # What these do not hold
//!
//! That a measurement is *right* (the probes' bodies; RFC-041/043 are records), what a release should do about a bar crossing (the
//! workflow warns and never fails, the page says so), and a **ceiling** on `engine_bytes` (it needs a number only the owner can name:
//! see the README's open question). The cut-time "this tag has a row" check is not here either: a test cannot see the tags a CI
//! checkout lacks.

mod source_scan;
use source_scan::read;

const SIZE_CSV: &str = "docs/src/reference/binary-size-budget/binary-size.csv";

// ---- A2-101: the engine-only build is the smaller one, and the CSV's own arithmetic holds ----------------------------------------

/// One measured row of `binary-size.csv`.
#[derive(Debug, Clone, PartialEq)]
struct SizeRow {
    version: String,
    engine: i64,
    widgets: i64,
    widgets_diff: i64,
    design: i64,
    design_diff: i64,
}

/// The rows with numbers (the three `N/A` rows are the pre-measurement ones). `Err` names a row that is neither.
fn size_rows(csv: &str) -> Result<Vec<SizeRow>, String> {
    let mut out = Vec::new();
    for line in csv.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 9 {
            return Err(format!("`{line}` has {} fields, not 9", f.len()));
        }
        if f[1..6].iter().all(|c| *c == "N/A") {
            continue;
        }
        let n = |i: usize| {
            f[i].parse::<i64>()
                .map_err(|_| format!("{}: `{}` is not a number", f[0], f[i]))
        };
        out.push(SizeRow {
            version: f[0].to_owned(),
            engine: n(1)?,
            widgets: n(2)?,
            widgets_diff: n(3)?,
            design: n(4)?,
            design_diff: n(5)?,
        });
    }
    Ok(out)
}

/// Rows allowed to have `engine_bytes` equal to `widgets_bytes`, each with its reason (and each must really be so: an entry that
/// the data does not need is itself a problem).
const ENGINE_EQUALS_WIDGETS: [(&str, &str); 1] = [(
    "0.25.3",
    "the first measured row: its widgets probe did not call the widget layer (RFC-041 N-1; `binary-size-budget.md` records it as a discontinuity and does not repair it)",
)];

/// The rule: on every measured row, `widgets_diff = widgets - engine` and `design_diff = design - widgets`, and the engine-only build
/// is **smaller** than the one with the widget layer (`engine < widgets`), apart from [`ENGINE_EQUALS_WIDGETS`].
fn size_problems(rows: &[SizeRow], exempt: &[(&str, &str)]) -> Vec<String> {
    let mut p = Vec::new();
    for r in rows {
        if r.widgets_diff != r.widgets - r.engine {
            p.push(format!(
                "{}: widgets_diff_bytes {} is not widgets {} - engine {}",
                r.version, r.widgets_diff, r.widgets, r.engine
            ));
        }
        if r.design_diff != r.design - r.widgets {
            p.push(format!(
                "{}: design_diff_bytes {} is not design {} - widgets {}",
                r.version, r.design_diff, r.design, r.widgets
            ));
        }
        let exempted = exempt.iter().any(|(v, _)| *v == r.version);
        if r.engine > r.widgets || (r.engine == r.widgets && !exempted) {
            p.push(format!(
                "{}: engine_bytes {} is not below widgets_bytes {}",
                r.version, r.engine, r.widgets
            ));
        }
    }
    for (v, why) in exempt {
        match rows.iter().find(|r| r.version == *v) {
            None => p.push(format!("the exemption for {v} matches no row ({why})")),
            Some(r) if r.engine != r.widgets => p.push(format!(
                "the exemption for {v} is not needed: its engine_bytes is below its widgets_bytes"
            )),
            Some(_) => {}
        }
    }
    p
}

/// **RFC-155 C1, A2-101: the engine-only build stays the small one.** `guides/icons.md` ("Keeping both optional means engine-only builds
/// (`--no-default-features`) stay small") and `binary-size-budget.md` (the engine probe's `engine_bytes` is the floor `widgets_diff`
/// is read from). Held here: **on every measured row of `binary-size.csv`, `engine_bytes` is below `widgets_bytes`, `widgets_diff_bytes`
/// is `widgets - engine` and `design_diff_bytes` is `design - widgets`**; the one row where engine equals widgets (0.25.3) is named with
/// its reason, and the exemption fails if the data no longer needs it. **What it would not catch:** an engine build that grows with
/// the others (no ceiling is stated: "small" has no number in any page; the open question), and a row that is wrong in all of its
/// three columns consistently. The arithmetic part is the CSV's own definition (`binary-size-budget.md`, "widgets_diff_bytes").
#[test]
fn the_engine_only_size_is_below_widgets_and_the_diff_columns_are_the_differences() {
    let rows = size_rows(&read(SIZE_CSV)).expect("binary-size.csv reads");
    assert!(
        rows.len() >= 60,
        "premise: the measured rows are read ({} of them)",
        rows.len()
    );
    assert!(
        rows.iter().any(|r| r.version == "0.25.3") && rows.iter().any(|r| r.version == "0.73.0"),
        "premise: the first and the recent rows are there"
    );
    let problems = size_problems(&rows, &ENGINE_EQUALS_WIDGETS);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

#[test]
fn the_size_rule_passes_a_good_row_and_fails_each_edit() {
    let good = SizeRow {
        version: "1.0.0".into(),
        engine: 100,
        widgets: 150,
        widgets_diff: 50,
        design: 170,
        design_diff: 20,
    };
    assert!(
        size_problems(std::slice::from_ref(&good), &[]).is_empty(),
        "the control passes"
    );
    let sees = |rows: Vec<SizeRow>, exempt: &[(&str, &str)], needle: &str| {
        let p = size_problems(&rows, exempt);
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "expected `{needle}` in {p:?}"
        );
    };
    sees(
        vec![SizeRow {
            engine: 150,
            widgets_diff: 0,
            ..good.clone()
        }],
        &[],
        "is not below widgets_bytes",
    );
    sees(
        vec![SizeRow {
            engine: 160,
            widgets_diff: -10,
            ..good.clone()
        }],
        &[],
        "is not below widgets_bytes",
    );
    sees(
        vec![SizeRow {
            widgets_diff: 51,
            ..good.clone()
        }],
        &[],
        "widgets_diff_bytes 51 is not widgets 150 - engine 100",
    );
    sees(
        vec![SizeRow {
            design_diff: 21,
            ..good.clone()
        }],
        &[],
        "design_diff_bytes 21 is not design 170 - widgets 150",
    );
    // The exemption: allowed only for the row it names, only while the data needs it, and only if the row exists.
    let flat = SizeRow {
        version: "0.9.9".into(),
        engine: 150,
        widgets: 150,
        widgets_diff: 0,
        ..good.clone()
    };
    assert!(size_problems(std::slice::from_ref(&flat), &[("0.9.9", "why")]).is_empty());
    sees(
        vec![flat.clone()],
        &[("0.8.8", "why")],
        "is not below widgets_bytes",
    );
    sees(vec![good.clone()], &[("1.0.0", "why")], "is not needed");
    sees(vec![good.clone()], &[("2.0.0", "why")], "matches no row");
    // The reader: the `N/A` rows are skipped, a short row is an error.
    let csv = "version,e,w,wd,d,dd,rustc,os,date\n0.1.0,N/A,N/A,N/A,N/A,N/A,r,u,d\n1.0.0,100,150,50,170,20,r,u,d\n";
    assert_eq!(size_rows(csv).unwrap(), vec![good]);
    assert!(size_rows("h\n1.0.0,1,2\n").is_err());
}
