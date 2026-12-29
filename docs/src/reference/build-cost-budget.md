# Build cost budget

Snora tracks two build-cost metrics per release:

| Metric | CSV file | Workflow |
|---|---|---|
| Stripped binary size | [`binary-size-budget/binary-size.csv`](binary-size-budget/binary-size.csv) | `binary-size.yaml` |
| Compile time (cold) | [`build-cost-budget/compile-time.csv`](build-cost-budget/compile-time.csv) | `build-cost.yaml` |

Both are trend signals, not strict gates. The goal is to catch
unintended growth before it becomes invisible.

## Compile-time measurements

`scripts/measure-compile-time.sh` records six cold-build durations:

| Column | What it measures |
|---|---|
| `check_workspace_ms` | `cargo check --workspace --all-features` |
| `build_widgets_ms` | `cargo build -p snora-widgets --release` |
| `build_engine_only_ms` | `cargo build -p snora --no-default-features --features iced-default --release` (`iced-default` since 0.54, RFC-112: without it the build has no renderer, and winit refuses the platform) |
| `example_hello_ms` | `cargo build --profile release-baseline -p snora-example-hello` |
| `build_widgets_design_ms` | `cargo build -p snora-widgets --features design --release` |
| `example_workbench_ms` | `cargo build --profile release-baseline -p snora-example-design-workbench` |
| `design_overhead_ratio` (RFC-050) | derived: `example_workbench_ms / example_hello_ms`, at 5 significant figures. **This is the trend signal** — see the note below. No new build; both inputs are already collected above. |

"Cold" means snora's six crates (`snora-core`, `snora-design`,
`snora-style`, `snora-interaction`, `snora-widgets` and `snora`) are cleaned
before each measurement, across every profile a measurement
in this run builds with — dev, `release`, and `release-baseline` — as of
the RFC-052 fix; see that note below for why this was not true before it
for two of the six columns. **And**, from the release after 0.25.3
onward (RFC-043), the CI job runs with no dependency cache at all,
so iced's transitive closure is rebuilt from scratch too. Through 0.25.3,
`build-cost.yaml` restored a
`Swatinem/rust-cache` between runs; because the per-measurement clean only
covered snora's own four crates, the cached iced build meant the "cold"
numbers were actually warm — this is what produced the 56 s → 5.5 s
"improvement" between 0.19.1 and 0.25.3, which was a caching artifact, not
a real trend (see the RFC-043 data integrity note below). Expect run times
in the minutes, not under a minute; that reflects a real cold build.
The workbench binary itself is also cleaned before `example_workbench_ms`.

### Limitations

- GitHub runner generation changes silently. Treat absolute numbers as
  rough guides and `delta` between consecutive releases as the signal.
- Wall-clock timing has ±5–15 % variance even on the same machine. A
  single data point cannot distinguish signal from noise; look at the
  trend over two or more releases.
- `build_widgets_ms` is **not** a proxy for `feature-gating-criteria.md`'s
  indicator 1: that indicator is assessed by its own measurement (RFC-062),
  and a cold `build_widgets_ms` exceeds 30 s on every row but one.

### Data integrity note (RFC-041)

`compile-time.csv` holds only two rows through 0.25.2 (0.17.0, 0.19.1), and
no row has been appended by CI on a release tag: the workflow's trigger
matched `v*.*.*`, but the project's tags carry no `v` prefix, so the
append-on-tag step never fired on any of the 38 release tags. This was
fixed in 0.25.3 (RFC-041). Rows before 0.25.3 predate the fix and were not
produced by the tag automation. The series also spans the 0.25.2
`resolver = "2"` → `"3"` workspace change; at the time of the 0.25.3
measurement, `Cargo.lock` was not yet committed for any *prior* release,
so dependency resolution was not pinned between the CI runs that produced
pre-0.25.3 rows — pre-0.25.3 and post-0.25.3 rows are **not comparable**.
`Cargo.lock` is committed as of 0.25.3 itself (RFC-042), so this caveat
does not apply going forward.

Additionally, row `0.17.0` was measured with `runner_os = unknown` (a
sandbox run, not CI) and reports `example_hello_ms = 182000` — the same
value `render-cost.csv` reports for `hello_ms` at `0.17.0`, a different
metric. Two independent measurements landing on an identical value
suggests a script or transcription fault at that data point; treat the
`0.17.0` row as suspect rather than a real signal.

### Data integrity note (RFC-043)

The 0.25.3 row is doubly transitional, the same as the binary-size
series: it is the **first** row produced by the fixed tag-automation
(RFC-041) and the **last** row produced by a warm-cache "cold" build.
`build-cost.yaml` restored a dependency cache between runs through
0.25.3, so the timed steps only ever rebuilt snora's own four small
crates, not iced's transitive closure — the 56 s → 5.5 s drop between
0.19.1 and 0.25.3 reflects that, not a real improvement. Fixed by
removing the cache entirely from the release after 0.25.3 onward. The
0.25.3 row's timings are **not comparable** to any row from the next
release onward, which reflects a genuinely cold build. RFC-043 also
attempted to stabilize `runner_os` to `ubuntu-latest` via an explicit
`RUNNER_OS` override on that release onward — see the RFC-044 note
below for why that attempt did not take effect.

### Data integrity note (RFC-044)

RFC-043's `runner_os` override did not work: GitHub Actions reserves the
`RUNNER_*` variable namespace and silently ignores any attempt to
overwrite it via a step's `env:` block. Both the 0.25.3 and 0.26.0 rows
read `Linux`, not `ubuntu-latest` — the workflow file looked correct
on inspection (the override was present and well-commented, and two
review passes confirmed it); only the emitted row revealed the defect,
and no post-fix row existed until the 0.26.0 tag. Fixed in RFC-044 by
routing the value through `SNORA_RUNNER_OS`, a name GitHub does not
reserve, consumed by `measure-compile-time.sh` as
`${SNORA_RUNNER_OS:-${RUNNER_OS:-unknown}}`. The two `Linux` rows are not
edited or back-filled — they stand as a recorded discontinuity, per
the append-only policy (RFC-041 N-1). This criterion is not closed by the
fix landing; it closes only when the next tagged release's row is
confirmed to read `ubuntu-latest`.

### Data integrity note (RFC-052)

**`cargo clean -p <package>` only reaches the dev profile.** `-r`/`--release`
and `--profile <NAME>` are separate, required flags — `cargo clean --help`
documents this directly. The script's per-measurement clean,
`cargo clean -p snora-core -p snora-design -p snora-widgets -p snora`, never
passed either, so it cleaned dev-profile artifacts only, while five of the
six measurements build `release` or `release-baseline`. Found while
answering RFC-050's Q-1 ("is `build_engine_only_ms` measuring anything?").

Confirmed directly:

```text
$ cargo build -p snora-core --release
$ ls target/release/libsnora_core.rlib          → present
$ cargo clean -p snora-core -p snora-design -p snora-widgets -p snora
     Removed 0 files                            ← the dev profile only
$ ls target/release/libsnora_core.rlib          → STILL PRESENT
```

And the consequence — reproducing the script's own step order, so a
`release`-profile measurement runs immediately after another one already
warmed the same profile:

```text
# BEFORE the fix (dev-only clean, `release` artifacts survive):
$ cargo build -p snora --no-default-features --release
   Compiling snora v0.30.0 (...)
    Finished `release` profile [optimized] target(s) in 0.18s   ← snora-core NOT among the Compiling lines

# AFTER the fix (dev + release + release-baseline all cleaned):
$ cargo build -p snora --no-default-features --release
   Compiling snora-core v0.30.0 (...)
   Compiling snora v0.30.0 (...)
    Finished `release` profile [optimized] target(s) in 0.24s   ← genuinely cold
```

`snora` itself rebuilt in both cases — its own fingerprint had already
changed for a reason unrelated to the clean (see below), so the bug did
not spare it. Only `snora-core` rode on a stale `release` artifact
before the fix, and only `snora-core` is new in the `Compiling` output
after it.

The same pattern holds for `build_widgets_design_ms`: before the fix,
`snora-design`/`snora-widgets` compiled (forced by the `design`-feature
fingerprint change, independent of the clean bug) while `snora-core`
again rode on a stale `release` artifact; after the fix, `snora-core`
compiles too.

**In both cases the fix recovers exactly one crate: `snora-core`.** It
is the only one of the three with no feature-set or package-selection
variation between measurement steps, so it is the only one cargo's own
fingerprinting left fresh regardless of the clean bug — `snora` and
`snora-widgets`/`snora-design` were already being rebuilt for reasons
unrelated to the clean (a different top-level package, or a changed
feature flag), and so were never actually spared by it.

**Which columns are affected — not all five release/release-baseline
columns, only two:** *(Corrected 2026-11-30, from the 0.68 coverage triage: this said four, here and above;
only `check_workspace_ms` is a dev build.)*

| Column | Profile | Affected? |
|---|---|---|
| `check_workspace_ms` | dev | No — the dev-only clean already reached it; confirmed unaffected (RFC-052 Q-1) |
| `build_widgets_ms` | `release` | No — the first `release`-profile build in an uncached job (RFC-043), cold regardless of the clean bug |
| `build_engine_only_ms` | `release` | **Yes** — previously a partial rebuild that silently omitted `snora-core` (`snora` itself did rebuild; only its one dependency was stale) |
| `example_hello_ms` | `release-baseline` | No — the first `release-baseline` build in the run, cold regardless |
| `build_widgets_design_ms` | `release` | **Yes** — same pattern: `snora-design`/`snora-widgets` already rebuilt via the feature-flag change; `snora-core` now correctly joins them |
| `example_workbench_ms` | `release-baseline` | No, materially — real compilation already happened via the `design`-feature difference despite the no-op clean (RFC-052 Q-2) |

A local before/after full-script comparison (two complete runs, same reset
starting point, no interleaving) put both affected columns' magnitude
change within normal run-to-run noise on this machine — `build_engine_only_ms`
moved from 190 ms to 217 ms, `build_widgets_design_ms` from 250 ms to 256 ms.
**This is not surprising and is not the evidence for the fix**: per the
mechanical account above, the fix recovers compiling exactly one crate,
`snora-core`, which has no dependencies at all — a small addition on top
of a measurement that was already compiling something else regardless of
the bug. That the total time barely moves is consistent with the fix,
not evidence against it — the same magnitude-vs-mechanism gap RFC-052's
own local run showed (248 ms against a 323–421 ms historical range, the
same order). The `Compiling` lines above are the proof; a small or noisy
local delta does not undermine that, and CI is the authority for
magnitude, not a local machine with warm rustc/target caches from
repeated testing.

**Rows before this fix and rows after it are not comparable for
`build_engine_only_ms` and `build_widgets_design_ms`.** No historical row
is edited or back-filled (RFC-041 N-1) — the discontinuity is recorded,
not repaired. This is the **third** methodology discontinuity for these
columns (after RFC-043, RFC-044), and at the time reset the
≥2-comparable-post-fix-rows clock for them again. **Gate 9b closed
anyway, at v0.37.0** — not by these absolute columns reaching two
comparable rows, but by a different metric entirely,
`design_overhead_ratio` (established below, RFC-050), which does not
depend on `build_engine_only_ms` or `build_widgets_design_ms` at all.
See [`api-freeze-review.md`](../contributing/api-freeze-review.md) for
the closure record.

RFC-050's `widgets_design_ratio` (`build_widgets_design_ms / build_widgets_ms`)
was already unsound before this fix: it divides a snora-crates-only rebuild
by an iced-plus-snora cold build, two different quantities sharing a unit.
The defect fixed here made the numerator additionally wrong in a second way
(silently omitting `snora-core` from what it rebuilt); RFC-050's ratio
selection is being re-derived on post-fix data rather than implemented on
the columns as they stood.

### Data integrity note (RFC-050) — the absolute columns are runner noise; `design_overhead_ratio` is the trend signal

**The absolute millisecond columns are not, on their own, a usable trend.**
Five rows now share runner, rustc and post-RFC-052 methodology — 0.31.0,
0.32.0, 0.33.0, 0.33.1, 0.34.0:

| Column | mean (ms) | min | max | spread |
|---|---:|---:|---:|---:|
| `check_workspace_ms` | 53 138 | 39 270 | 62 987 | **60.4%** |
| `build_widgets_ms` | 90 819 | 67 296 | 104 190 | **54.8%** |
| `build_engine_only_ms` | 448 | 355 | 506 | **42.5%** |
| `example_hello_ms` | 143 227 | 111 226 | 156 549 | **40.7%** |
| `build_widgets_design_ms` | 552 | 453 | 618 | **36.4%** |
| `example_workbench_ms` | 6 061 | 4 690 | 6 641 | **41.6%** |

Two directional controls, both against the same numbers, make the case that
this is runner noise and not signal:

- **0.33.0 → 0.33.1 changed no code at all** (RFC-057 was documentation and
  doc comments only) and every column still moved **+36.4% to +54.8%**.
- **0.33.1 → 0.34.0 changed code** (four preset color values, RFC-058) and
  every column moved **−10.9% to −21.2%** — the opposite direction, of
  comparable magnitude. The absolute columns cannot tell these two releases
  apart: one shipped nothing and jumped up sharply; the other shipped a
  real, deliberate accessibility fix and dropped sharply.

**`design_overhead_ratio` = `example_workbench_ms / example_hello_ms`
cancels this**, because the variance is common-mode (a shared runner-speed
factor moving the whole run) and a same-run ratio divides it out:

| | 0.31.0 | 0.32.0 | 0.33.0 | 0.33.1 | 0.34.0 | spread |
|---|---|---|---|---|---|---|
| `design_overhead_ratio` | 0.04268 | 0.04191 | 0.04217 | 0.04193 | 0.04295 | **2.5%** |

**A true zero-code control, 0.38.2.** That release changed **no crate code at
all** — `git diff -- crates/` empty; documentation, a `SUMMARY.md` entry, and
one manual script. Its measured moves are therefore pure measurement, with no
signal component available to confuse them:

| Metric | 0.38.1 | 0.38.2 (zero code) | move |
|---|---|---|---|
| `design_overhead_ratio` | 0.043912 | 0.042133 | **−4.05%** |
| `widgets_diff_bytes` | 46,464 B | 46,592 B | **+128 B** |

**0.38.3 is a second zero-code control** — also documentation and doc comments
only — and it moved the ratio **+2.5%** (0.042133 → 0.043206). **0.39.1 is a
third**, moving **−1.05%**.

**0.39.3 is a fourth, and the first on `rustc 1.98.0` — it moved −6.35%**
(0.044495 → 0.041670), larger than any of the three before it.

| control | compiler | move |
|---|---|---|
| 0.38.2 | 1.97.1 | −4.05% |
| 0.38.3 | 1.97.1 | +2.5% |
| 0.39.1 | 1.97.1 | −1.05% |
| **0.39.3** | **1.98.0** | **−6.35%** |

**Read the ~10% investigate threshold against −6.35%.** The threshold was set
when the largest move then believed zero-code was 4.44% (0.36.0 → 0.36.1); that
pair changed 16 files under `crates/`, so it was not zero-code. The real
zero-code moves are the four in the table, and a single observation on the new
compiler is already 6.35%, which leaves far less margin than the figure implies. **One observation is not a floor** — but it is enough
that the next release's move should not be called signal on the strength of the
old number.

**Read the ratio's ~10% investigate threshold against those**, not against a
hoped-for zero. The binary-size series reads 46,464 / 46,592 / 46,464 / 46,592 / 46,592 across
0.37.2 → 0.38.3 — a **±128 B** swing that these releases prove is not code,
since 0.38.2 and 0.38.3 changed none. Note it is **not a strict alternation**:
the two zero-code releases landed on the same value. The amplitude is the
finding, not a pattern in the sequence. 0.38.0's +128 B was recorded at the time as
"a new high"; it was not, and the correction is recorded in
[`feature-gating-criteria.md`](../contributing/feature-gating-criteria.md).
**A release that changes nothing is the only measurement that can tell you what
changing nothing looks like** — worth cutting one deliberately when the chance
arises.

A 16-fold reduction versus the raw columns' 36–60%. The pair was chosen
because both measurements are `--profile release-baseline` builds of an
example *binary* — the same kind of work under the same profile — not
because they are similarly sized (`example_workbench_ms` is 23.7× smaller
in raw magnitude, and the two nearest-in-size pairs score 6–8× worse).
0.34.0 is a genuine out-of-sample check: it was measured after this ratio
was selected, and stayed inside 0.0419–0.0430 through a release that moved
every absolute column double digits.

**`build_engine_only_ms` (~448 ms) and `build_widgets_design_ms` (~552 ms)
are raw record only — no ratio may be built from either.** At that
magnitude both are dominated by process startup, cargo metadata resolution
and timer granularity rather than by compiled code, and neither pairs with
another column under the "same kind of work, same profile" rule above.

**`widgets_design_ratio` (`build_widgets_design_ms / build_widgets_ms`) was
derived, tested, and rejected — do not re-derive it.** It divides a
snora-crates-only rebuild by an iced-plus-snora cold build, two different
quantities under different profiles. Its apparent pre-fix stability (5.9%)
was cargo's own startup consistency, not a snora signal: on post-RFC-052
data it measures **14.9%**, worse than several raw columns, and cannot
reliably detect a 10% regression.

**Columns are always appended, never inserted.** `design_overhead_ratio`
is the CSV's **last** field, after `date`, not slotted in among the
seven ahead of `rustc` (`version` and the six `*_ms` columns). *(Corrected 2026-11-30, from the 0.68 coverage triage: this said "the existing seven" without saying which.)* Historical rows are deliberately left short rather than
padded to match a new header (RFC-041 N-1), so inserting a new column
mid-row would split what a given field number *means* depending on the
row's age — pre-0.35.0 rows would have `rustc` at field 8, post-0.35.0
rows would have `design_overhead_ratio` there instead. That is exactly
the kind of measurement-integrity defect this file's own RFC lineage
(RFC-041, RFC-043, RFC-044, RFC-052) exists to prevent, and it would
have broken `release-process.md`'s positional `cut -d, -f9` check for
`runner_os` for every row from 0.35.0 onward. Appending keeps every
field number meaning one thing for every row in the file; the new
column is simply absent (a short row) on anything before 0.35.0. Apply
the same rule to any future column.

**The ratio is only comparable against rows from the same CI cold-build
path.** A ratio computed from a local run (warm dependency cache, no
per-measurement `cargo clean` reaching a truly cold iced rebuild) is a
smoke test of the *arithmetic*, not a data point for the series — do
not compare it against the CSV's CI-produced rows.

### The 0.60.0 move (+18.2%), investigated

`design_overhead_ratio` went from 0.047555 (0.59.0) to **0.056221 (0.60.0), +18.2%**, above
the ~10% threshold. No dependency changed. It was investigated in the 0.61 housekeeping, with
ten interleaved cold builds per tag, on one machine, compared tag with tag only:

- **Measured: about +85 ms (+3.9%) in the workbench step,** from `MenuKeys`' generic code (the
  menus' arrow keys, RFC-123). `snora::render` instantiates it for the application's `Message`,
  in the application's crate. With `MenuKeys` taken out of `render.rs`, 0.60.0 returned to
  0.59.0's number. Locally the ratio's median rose 9%, with the two tags' ranges overlapping.
- **Inferred, not reproduced: the rest is the runner.** In CI, `example_hello_ms`, the cold
  build of the whole graph, fell 20% with no dependency change. Locally it did not fall.
- **No action:** about 85 ms of an application's own compile is what the arrow keys cost
  (architect, 2026-11-12).

**The next row, 0.61.0: 0.04963, −11.7%,** close to 0.59.0's 0.047555. `example_hello_ms` rose
39% (90,465 → 125,427) and `example_workbench_ms` 22%. 0.61.0 changed no dependency, and has no
code that would make the workbench step cheaper. A fall of this size, with the cold build moving
most, fits the reading above: 0.60.0's rise was mostly the runner. This is still inferred.

**What this teaches about the signal:** the ratio divides out a run-wide speed change only when
both builds move together. Here the denominator, a cold whole-graph build, moved more than the
numerator, a single crate. A large move in the ratio with no code to explain it should be read
against both columns, not the ratio alone.

### The 0.63.0 move (+16.4%), not reproduced

`design_overhead_ratio` went from 0.047934 (0.62.0) to **0.055777 (0.63.0), +16.4%**, with the
same compiler (rustc 1.100.0) and no dependency change. It was investigated in the 0.64
housekeeping by the method above: `measure-compile-time.sh` on worktrees of both tags, five cold
builds each, interleaved, each in a fresh target directory.
- **Measured locally: +0.5% (median), +1.9% (mean), within the run-to-run spread.**
  `cargo build --timings` puts 0.63's own cost at **+24 ms** across the snora crates
  (`snora-style` +10, `snora-interaction` +6, `snora-widgets` +6, `snora` +2): its style and
  mirrored-row work.
- **On the runner,** both steps rose together, `example_hello_ms` +37% and `example_workbench_ms`
  +59%. Locally neither moved by more than 1.7%. The move is not reproduced; the runner is not
  claimed as the cause, only that a controlled build does not show it.
- **No action.**

**The next row, 0.64.0: 0.050729, −9.1%,** inside the threshold, with the same compiler. **0.65.0: 0.051448, +1.4%.** **0.66.0: 0.049272, −4.2%.** **0.67.0: 0.049422, +0.3%.** **0.68.0: 0.04917, −0.5%.** **0.69.0: 0.060444, +22.9%,** over the ~10% threshold: `example_workbench_ms` rose 18.4% (6,902 → 8,175) while `example_hello_ms` fell 3.6%, with the same compiler. **Reproduced locally and attributed** (below). **0.70.0: 0.057719, −4.5%.** **0.71.0: 0.058309, +1.0%.** **0.72.0: 0.057823, −0.8%.** **0.73.0: 0.055205, −4.5%.** **0.74.0: 0.060945, +10.4%,** just over the ~10% threshold, with the same compiler: `example_workbench_ms` rose 3.6% (8,065 → 8,358) while `example_hello_ms` fell 6.1%. Against 0.69.0's 0.060444 it is +0.8%. **Re-measured, and not reproduced** (below). **0.75.0: 0.060382, −0.9%.** **0.76.0: 0.059459, −1.5%.** **0.77.0: 0.060275, +1.4%,** with a new compiler (rustc 1.100.1 → 1.101.0). **0.78.0: 0.05711, −5.3%.**

### The 0.69.0 move (+22.9%), reproduced and attributed

`design_overhead_ratio` went from 0.04917 (0.68.0) to **0.060444 (0.69.0)**, with the same compiler (rustc 1.100.1)
and no dependency change: `example_workbench_ms` rose 18.4% on the runner while `example_hello_ms` fell 3.6%. It was
re-measured on 2026-12-07 by the method below: `measure-compile-time.sh` on worktrees of both tags, five cold builds each,
interleaved, each in a fresh target directory.
- **Reproduced:** the workbench step's median rose **+20.8%** (1,738 → 2,100 ms) and the ratio's median **+11.4%**
  (0.0974 → 0.1086). The cold hello build's median rose 7.6% locally, against the runner's −3.6%. The machine was not
  idle, and one 0.69.0 run is an outlier (ratio 0.083), so the medians are the reading.
- **Attributed with `cargo build --timings`** (the workbench step, three runs per tag, medians): `snora-design`
  **+40 ms** (40 → 80: the soft presets, `Appearance` and `Palette::check`, RFC-144 step 1), `snora-interaction`
  **+60 ms** (230 → 290: the marks font, RFC-145, and focus-into-view, RFC-147), and the workbench example itself
  **+130 ms** (1,260 → 1,390). The other snora crates moved by 10 ms or less.
- **No action.** The cost is what 0.69 added, about a quarter of a second on this machine, and nothing outside snora
  moved. The next rows are read against 0.060444.

### The 0.74.0 move (+10.4%), not reproduced

Re-measured on 2026-12-22 on worktrees of 0.73.0 and 0.74.0: five cold builds each, interleaved, each in a fresh target
directory, six jobs, no run paused. Only the hello and workbench steps of `measure-compile-time.sh` were run.
- **The ratio's median rose 2.8%** (0.0775 → 0.0797): the workbench step's rose 2.4% (2,555 → 2,616 ms), and the cold
  hello build's fell 0.2% (32,898 → 32,828 ms).
- **The rise is small, and probably real:** the five ratios of the two tags do not overlap (0.0773 to 0.0778, and 0.0780 to
  0.0807). It is about 60 ms, and well inside the threshold, so it is not attributed.
- **No action.** The rest of the runner's 10.4% is the runner's own variance.

### Watch points

**A crossing of the ~10% threshold is first re-measured, then attributed** (ruled 2026-11-17, at
the 0.64 housekeeping). The runner's last four rows span about ±8% of their mean, so noise alone
will sometimes cross it. Before reading a crossing as a regression:
- re-measure the two tags **locally, interleaved and cold**, as above (five runs each is enough to
  see a spread);
- only a move that survives that is attributed, with `cargo build --timings`.

The threshold stays at ~10%. Raising it after a reading that crossed it would move the goalposts,
and the re-measurement keeps a crossing cheap to settle.


No CI step fails on compile time.

**Trend — watch `design_overhead_ratio`, not the absolute columns.** It is far
steadier than they are, but not as steady as first measured: its spread on the
five RFC-050 rows was ~2.5%, zero-code moves since have reached 6.35%, and
consecutive moves have reached 22.9% (0.69.0). So read a single move against
the ~10% threshold above, and a trend over several releases. The absolute
columns cannot distinguish a real 50% regression from ordinary runner variance
(see the note above). Investigate
a step-change in the ratio without a corresponding, explicable change to
`example_workbench_ms`'s or `example_hello_ms`'s own dependency graph.

**No absolute ceiling on `build_widgets_ms`.** A 30 000 ms ceiling stood here,
mapped to indicator 1. A cold build exceeds it on 67 of the 68 measured rows (0.78.0), so it
warned on every release and told nobody anything, and RFC-062 had already
moved indicator 1 to its own measurement. It is retired here, and the warning
in `build-cost.yaml` goes with it in 0.67.

*(Corrected 2026-11-28, from the 0.67 audit: the cold clean covers six crates,
not four; the workbench maximum is 6,641; the 4.44% move was not zero-code; the
ratio's ~2.5% spread no longer describes it; and the ceiling fired on every
row.)*

### Running locally

```bash
scripts/measure-compile-time.sh 0.12.0
```

The script writes one CSV row to stdout. Redirect to append:

```bash
scripts/measure-compile-time.sh 0.12.0 >> \
  docs/src/reference/build-cost-budget/compile-time.csv
```

Do not hand-edit the CSV; let the script and the CI workflow manage it.

## Binary size budget

See [`binary-size-budget.md`](binary-size-budget.md) for the binary-size
tracking policy and the 150 KiB `diff_bytes` threshold.

## Related: render-cost budget

For runtime/layout-composition cost (build-time proxies for Snora's own
example compilation), see [performance-envelope.md](performance-envelope.md).
