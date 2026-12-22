# Performance envelope

Snora makes algorithmic performance commitments, not FPS or latency targets.
It does not benchmark iced itself. The measurements here track Snora's own
contribution to build and runtime cost.

## Algorithmic commitments

| Area | Expected property |
|---|---|
| `render(AppLayout)` | Linear in number of populated surfaces and toasts |
| Toast rendering | Linear in toast count |
| Direction helpers (`row_dir`, `horizontal_align`) | Constant or linear in child count |
| Prefab widgets | No hidden background work; pure view functions |
| A toast's countdown (each update) | Linear in toast count |

None of these should ever grow superlinearly. If a regression appears
(e.g. a toast loop that clones the queue O(n) times per render), it is a
bug, not a trade-off.

**One was open, and is fixed from 0.75 (found 2026-12-19, RFC-155; RFC-157):** from 0.69 to 0.74, the side bar, the
tab bar and the header's menu titles took time that grew with the square
of their item count: about 10 ms to build 1,000 items, and 0.55 to 0.75 s
for 10,000 (10 times the items took 68 to 76 times as long). Each item took note of every other item's name, which keeps
focus on an item that its own press renamed. By the rule above it was a
bug. **From 0.75 a bar names its items once:** 10 times the items takes about 10 times as long, and the three bars are held by
`bounded_work.rs` with the rest. *(Corrected 2026-12-22: the header was not named here; it had
not been timed.)*

## Measured at scale, and asserted (RFC-105)

The commitments above are asserted, not only stated. `crates/snora/tests/bounded_work.rs`
lays out **N = 1,000** and **10 × N** toasts and asserts that the larger run
costs **under 20×** the smaller: linear is about 10×, `n^1.3` is 20×, and quadratic
about 100×. A list's diff, a `LogicalRow`, a layout with every surface populated, an
open menu, and (from 0.75) the side bar, the tab bar and the header's menu titles are held to the same 20×. The timing tests are `#[ignore]`d and run in release as their own CI step. A ratio,
rather than a time limit, keeps them independent of the machine.

Recorded measurement, not a threshold (release build, tiny-skia, Ryzen 9 9950X,
2026-09-26):

| Toasts | 100 | 1,000 | 10,000 | 100,000 |
|---|---|---|---|---|
| layout | 0.6 ms | 5.9 ms | 62.9 ms | 656 ms |

The ratio assertion measured 11.63–11.96 on that machine, and **92.18 against a
deliberate quadratic edit**, which is what the test exists to catch. snora caps
nothing: the list prefabs (tab bar, breadcrumb, side bar, menu, select, radio
group) render every item the caller passes, so capping a list is the
application's job. **The toast stack is the one exception:** it draws the newest
toasts that fit whole, and the others wait, drawn again as shown ones are
dismissed ([Toasts](../getting-started/04-toasts.md)). Nothing is dropped from
the application's queue.

## Build-time proxies

`scripts/measure-render-cost.sh` measures the release-baseline build time
of two examples as a proxy for layout-composition compilation cost:

| Metric | What it measures |
|---|---|
| `hello_ms` | Minimal skeleton: smallest Snora app |
| `workbench_ms` | All surfaces: header, sidebar, menus, dialog, sheet, toasts, tabs, breadcrumb |

**There is one measurement, from 0.17.0**
([`performance-envelope/render-cost.csv`](performance-envelope/render-cost.csv)),
taken by hand. No workflow runs the script, so nothing appends a row per
release, and it is not a trend. Its `workbench_ms` (15,128) is below its
`hello_ms` (182,000), which the measurement does not explain, so read it as
a record, not a cost. What *is* checked on every push is that the toast layer's
layout grows no faster than allowed: `bounded_work.rs`'s
`laying_out_toasts_is_not_quadratic` (release, tiny-skia).

*(Corrected 2026-11-28, from the 0.67 audit: this said the values were
appended on tags, and that the workbench delta reflects the full surface's
cost.)*

For binary size and compile time of the framework crates themselves, see
[build cost budget](build-cost-budget.md).

## Reference scenarios

These six scenarios are worth checking by hand when a change touches them. None is a release step: a release is held by tests (the owner, 2026-12-16):

1. Base skeleton (header + body + footer, no overlays).
2. Skeleton + menu backdrop.
3. Skeleton + dialog + sheet coexisting.
4. 1 toast, 10 toasts, 100 toasts (toast render is linear — 100 is a
   stress test, not a realistic limit).
5. LTR and RTL variants of the full workbench layout.
6. Workbench-like layout (all surfaces populated simultaneously).

None of these should cause noticeable latency. If they do, open an issue.

## Running locally

```bash
scripts/measure-render-cost.sh 0.16.0
```

The script emits one CSV row to stdout. To append:

```bash
scripts/measure-render-cost.sh 0.16.0 >> \
  docs/src/reference/performance-envelope/render-cost.csv
```

Do not hand-edit the CSV.

## Watch points

No CI gate exists for the build-time proxies. Investigate if:

- `workbench_ms` exceeds 3× `hello_ms` unexpectedly.
- Either number grows step-change between releases without a corresponding
  dependency addition.
- Any surface addition causes a measurable non-linear increase in a
  release-baseline build.
