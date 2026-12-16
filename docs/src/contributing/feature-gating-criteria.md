## Supported feature combinations (CI matrix)

**The supported combinations are the rows of `ci.yaml`'s `feature-matrix` job.** It runs `cargo check` on each (with `-D warnings`), on
every push to `main` and every pull request, and on the engine-only, design-only and icons-without-widgets rows also the
tests and doc-tests that show what the combination does not have. This page does not copy the list, because a copy has drifted twice.
What the rows cover, in summary:

- `snora` by default, with `--all-features`, and engine-only (`--no-default-features --features iced-default`);
- `widgets` alone, and with each icon feature;
- `design` alone, with `widgets`, and with `widgets` and each icon feature;
- `system-appearance` alone, and with `widgets`;
- `snora-interaction` with and without its default features.

**Every `--no-default-features` row also turns on `iced-default`** (RFC-112). Without it the build has no renderer
and no windowing, and winit refuses to compile; an application's own `iced` line normally supplies them.

**`lucide-icons` and `svg-icons` are mostly about `widgets`, not only about it.** Without `widgets` they still add
the `Icon::Lucide` and `Icon::Svg` variants to `snora-core` (reachable as `snora::Icon`), and `svg-icons` still turns
on iced's `svg`. Drawing those variants is `snora-widgets`' job, so the matrix tests each icon feature with
`widgets`, not alone (see RFC-014-D for the v2 icon-gating policy).

*(Corrected 2026-11-28, from the 0.67 audit: this table listed six of CI's twelve rows, gave the engine-only commands
without `iced-default`, left out `design`, and said the icon features have no effect without `widgets`.)*

## When to introduce per-widget feature gates

Snora's current widget feature gating is **coarse**: a single
`widgets` feature on the `snora` crate switches the entire
`snora-widgets` set on or off. There is no `widget-tab-bar` /
`widget-breadcrumb` / `widget-header` distinction.

This page records the criteria that would justify revisiting that
decision and introducing per-widget feature gates. **Do not split
the `widgets` feature into multiple features unless two or more of the
indicators below apply, or indicator 3 alone does** (the rule the status table below uses). *(Corrected
2026-11-28, from the 0.67 audit: this said "at least one", against the next section's "two or more".)*

## Background

The wider the feature matrix, the more combinations have to compile,
test, and stay coherent in documentation. Five widgets with five
toggleable features yields 32 combinations; ten widgets, 1024. Each
combination is a potential bug surface (one widget references
another's helper, breaks when the helper is gated out) and a piece
of documentation surface (which combinations are supported, which
are not).

We accepted the cost of *one* on/off (`widgets`) because engine-only
builds are a real, named use case. We deferred everything finer.

## Indicators that justify revisiting

If two or more of these become true, open a discussion to introduce
per-widget feature gates.

### 1. Compile time grows past acceptable

**Threshold:** `cargo build -p snora-widgets` from cold cache
exceeds **30 seconds on a developer's machine of average specs**
(8-core laptop, SSD, 16 GB RAM, no other heavy work). **Unchanged by
RFC-062** — the number is not wrong, only what has been read as
measuring it was.

**`build_widgets_ms` (`reference/build-cost-budget/compile-time.csv`) is
not indicator 1's proxy, and RFC-062 retires the claim that it was.**
The threshold is written against *a developer's machine*;
`build_widgets_ms` measures GitHub CI, which since RFC-043 rebuilds
iced's entire transitive closure from scratch on a shared runner. Those
are different quantities — CI cold-build time under contended shared
hardware is not developer-machine build time — and RFC-050 additionally
showed the CI column carries 36–60% spread between identical-runner
releases, so even restated in CI's own terms no single reading would be
trustworthy. **The proxy was always measuring something else; RFC-043
only made the mismatch visible** by removing the warm-cache artifact
that had coincidentally kept early readings looking plausible.

**How indicator 1 is assessed — corrected 2026-09-12, because the
procedure printed here measured nothing.** It used to read: *run `cargo
build -p snora-widgets --release` from a `cargo clean -p snora-widgets`
state.* **`cargo clean -p <pkg>` only reaches the dev profile** — the
release artifacts survive it, so the timed release build finds its own
output already there and returns immediately. Run as written, it reports
**393 ms**, and anyone following it would have recorded that against a
30 000 ms threshold and concluded "comfortably not met" from a number
that measured a no-op.

This is RFC-052's defect exactly, in the procedure for assessing an
indicator, six minors after RFC-052 fixed the same mistake in
`measure-compile-time.sh` — which is why that script cleans all three
profiles unconditionally. The corrected command adds the profile:

```bash
cargo clean -p snora-widgets --release
cargo build -p snora-widgets --release   # timed
```

**Confirmed the correction actually measures something** rather than
trusting the flag: the `.rlib` disappears on the clean and is rebuilt at
158,610 B, so a rebuild genuinely happens.

### The measurement, and why it does not settle the indicator

Taken 2026-09-12 on a **16-core / 32-thread desktop, 60 GB RAM, NVMe** —
which is *not* this threshold's reference machine (an 8-core laptop with
16 GB), and that matters below.

| What was measured | Value | Against the 30 000 ms threshold |
|---|---|---|
| The procedure as previously written | 393 ms | Meaningless — a no-op |
| **Marginal**: `snora-widgets` alone, dependency closure warm | **~0.2 s** (181–222 ms over four runs) | ~150× under |
| **Cold closure**: release profile fully cleaned first | **29 523 ms** | Essentially *at* it, on a machine far faster than the reference one |

**How much the machine matters, quantified rather than asserted:** the
`build-cost` workflow measured the same cold-closure quantity for 0.47.0
on CI's 2-core shared runner at **93 214 ms**, the same week, against
29 523 ms here — a **3.2× spread between two machines running identical
code**. That is the whole reason this threshold names a reference
machine, and the reason a cold-closure reading taken anywhere else
cannot be compared to it directly.

**The two readings disagree about whether the indicator fires, and the
threshold does not say which one it means.** Its magnitude (30 000 ms)
only makes sense against the cold-closure quantity — the marginal one is
150× smaller, and nobody writes a 30-second bar for a 0.2-second
operation. But the assessment command is package-scoped, which is the
marginal quantity. The threshold and its own procedure describe
different things.

**On the merits, the marginal reading is the one this indicator needs,
and it is decisively not met.** The indicator exists to decide whether
the coarse `widgets` feature should be split per widget. Per-widget
gating can only reduce what compiling `snora-widgets` itself costs —
that is the ~0.2 s. It cannot touch the closure, because `snora` depends
on `iced` whether or not any widget is enabled; the 29.5 s is paid by
every snora consumer alike and no amount of gating removes it. **Sizing
a gating trigger against a cost that gating cannot reduce is the same
category error RFC-062 corrected**, where CI time stood in for developer
time.

So: **not met**, by roughly 150×, and robustly — the machine mismatch
that would matter for a borderline number is irrelevant at that margin.

**What is left for the owner, and deliberately not decided here:**
the 30 000 ms threshold should be restated against the quantity the
command measures, or the command changed to match the threshold.
Rewriting a threshold is a design decision, not a measurement, so this
page records both numbers and the argument rather than quietly picking
one.

`build_widgets_ms` stays tracked in
[`reference/build-cost-budget/compile-time.csv`](../reference/build-cost-budget/compile-time.csv)
(appended on every release tag by the `build-cost` GitHub Actions
workflow) for context and as RFC-050's own trend material via
`design_overhead_ratio` — but it is **not** indicator 1's assessment,
and a reader should not treat a CSV row as one.

### 2. Binary size measurably increases for engine-only consumers

**Threshold:** `widgets_diff_bytes` exceeds **150 KiB (153,600 B) stripped** on
Linux x86_64, the figure `binary-size.yaml` warns at. Unchanged by RFC-062 — only the method description below was
stale.

Reasoning: at a small absolute size the noise from iced itself
swamps any saving. The threshold reflects "noticeable in a
discriminating distribution" rather than "the largest possible
absolute saving".

**How to measure — corrected (RFC-062): this is not a diff of two
`snora-example-hello` builds.** That description predates RFC-041/043;
since RFC-041 the actual method is three probe crates
(`size_probe_engine`, `size_probe_widgets`, `size_probe_design`) sharing
a common baseline application, each adding a small fixed set of
representative calls to the feature it measures (the engine probe none; the widgets and design probes two each) — see
[`binary-size-budget.md`](../reference/binary-size-budget.md) for why a
naive feature-on/feature-off diff undercounts (RFC-041 found the
original two-binary approach measured **0** bytes, because the
`widgets`-enabled binary never *called* a widget, so the linker stripped
the whole unused feature). `widgets_diff_bytes` is recorded per release
in
[`reference/binary-size-budget/binary-size.csv`](../reference/binary-size-budget/binary-size.csv),
appended by the `binary-size` GitHub Actions workflow. **The measured
value lives in [the status table](#current-status)
at the end of this page and is not repeated here** — it was repeated
here once, and the copy went five minors stale (`49,280 B ... as of
0.41.0`) while the table said `50,944 B` as of 0.46.0. One document
stating one number two ways is the hand-maintained-duplicate shape this
project keeps replacing with a single source.

### 3. A widget gains a heavy optional dependency

**Threshold:** any single widget pulls in a crate larger than
**500 KB compiled** that is not already required by the rest of
`snora-widgets`.

Examples that would qualify (none have shipped):

- A `markdown_view` widget pulling in a markdown parser.
- A `data_table` widget pulling in a sortable-table or virtualized-list crate.
- A `chart` widget pulling in `plotters`.

When this happens, the widget should ship behind its own feature
flag *immediately* — that is the only way users who do not need
it can avoid paying for it. Do not wait for two indicators.

This is the only indicator that, taken alone, justifies a new
feature gate. The others require corroboration.

### 4. A widget needs a new platform-specific dependency

**Threshold:** any single widget links a system library that the
rest of snora does not (e.g. `libnotify` for desktop notification
fallback, a system clipboard binding beyond what iced provides).

Reasoning: optional system bindings are exactly what feature flags
are for. Engine-only builds and CI cross-compile builds need to
opt out cleanly.

### 5. A widget category is requested for distinct opt-in

**Threshold:** at least **three independent applications** in the
field tell us they want a specific subset of widgets without the
rest. "I only use the chrome widgets, not navigation" or "I only
want icons and menus, no tab bar".

Reasoning: this is the user-experience signal that the coarse gate
no longer matches actual usage patterns. It is a soft indicator —
two reports could be a coincidence; three suggests a structural
mismatch.

## What "revisiting" looks like

If the criteria justify per-widget gates, the work is:

1. Add features named after their widget (`widget-header`,
   `widget-sidebar`, `widget-tab-bar`, …) to `snora-widgets/Cargo.toml`.
2. Gate each module declaration in `snora-widgets/src/lib.rs` with
   `#[cfg(feature = "widget-X")]`.
3. Make the existing `widgets` feature on `snora` enable all of
   them, so the *default* user experience is unchanged.
4. Document the new features in `docs/src/getting-started/01-install.md`'s feature table
   and `docs/src/reference/feature-flags.md`. *(Corrected 2026-11-28, from the 0.67 audit: the second page was named
   `docs/guides/feature-gating.md`, which does not exist.)*
5. Bump the minor version (these are additive features).

The `widgets` umbrella feature should remain. We never want users
who do not care about the partition to face a long feature list.

## What this document is not

This is not a checklist that *forces* a split when an indicator is
met. It is a list of inputs to a judgment call. If compile time
grows but the cause is a transitive iced bump that affects all
crates equally, splitting widget features will not help; the right
fix is elsewhere. Indicators trigger a discussion, not a refactor.

## Documentation scope when a capability arrives, leaves, a standing answer is invisible, or a claim is withdrawn

**When a capability lands, every default-path page that states it is
absent is part of the change scope. When a capability — or a path to
one — is removed, every page that states it still resolves is part of
the change scope, symmetrically. When a governance decision or policy
answers a question a consumer would ask — a stability guarantee, the
true scope of a constraint — recording it only in a contributor
document is the same defect as either of the above. And when a release
withdraws or narrows a claim consumers may have relied on, correcting
it in our own docs is *again* the same defect, in a fourth shape:**
the answer (or the correction) exists, and the consumer who needs it
cannot reach it, or reaches it without knowing what to do about it.
Documenting the change (or the standing answer) in `docs/src/design/`
or a migration guide is necessary and not sufficient: a consumer who
never reads that page, or never reads `contributing/`, is left without
the answer, or worse, with a stale one.

**The fourth case has a distinction the other three do not need:
announcing a correction is not the same as prompting the action a
consumer who relied on the withdrawn claim needs to take (RFC-067).**
snora's 0.34.0 release withdrew two consumer-facing claims and
explained each withdrawal thoroughly — the `text_muted` entry runs to a
paragraph including "That invented exemption is why the role went untested, and it is
withdrawn" (`changelog/0.3x.md`; quoted wrongly here until 2026-11-28). Neither explanation named what a consumer who had **already
acted on the claim** should now do. The same release proves we already
know the difference: its *rendered* change (a border-color repair)
carries "re-check any screenshot tests or visual regression baselines
that include card or dialog borders…"; its *documentary* withdrawal
carries nothing. A withdrawal note must do what the rendered-change
note already does: name the re-check, not only the correction. A page
that states "X is withdrawn" without stating "if you relied on X,
re-check Y" has announced a correction, not retracted the claim from
where it landed. **The re-check statement lands in the migration guide
(RFC-080), not in correspondence.** A letter to a team with a known
stake in the withdrawal may point at the guide in one line, but the
guide is the canonical statement — it is what reaches a team we never
wrote to, and a future adopter jumping through that version who was
never in a position to be written to at all.

This is not hypothetical. Eleven downstream/review reports, across all
four cases, were the same omission:

| Report | Change | Page or record that still carried the old claim |
|---|---|---|
| apimokka (2026-08-04) | focus/AT limitation documented under `contributing/` | consumer-facing docs had no route to it |
| arama (2026-08-15) | dialog card, RFC-039, v0.27.0 (**arrival**) | `guides/overlays.md` still said "positioner, not a styler" with no scope |
| RFC-056 review (2026-08-15) | `snora_widgets::design::{style, theme}` removed (**removal**) | `design/feature-flags.md`, `contributing/api-governance.md`, `contributing/semantic-accessibility.md` still named the removed path — one of them asserting it "keeps resolving" |
| tekstide, RFC-059 (1) (2026-08-17) | the `BLOCKED` focus-ring label over-scoped a constraint (**standing answer, mis-scoped**) | `design/iced-style-bridge.md` — consumer-facing — repeated the same over-scoped claim the contributor copy was fixed for |
| tekstide, RFC-059 (2) (2026-08-17) | the token-surface stability covenant answers "does it churn?" (**standing answer, undiscoverable**) | no consumer-facing page stated it; only `contributing/api-governance.md` and two passing mentions existed |
| orbok (2026-08-19) | `text_muted` "exempt from mandatory contrast" invented and withdrawn, 0.34.0 (**claim withdrawn**) | orbok's WCAG conformance record cited the exemption as justification |
| knotra (2026-08-19) | same withdrawal (**claim withdrawn**) | excluded the role from their WCAG AA suite, naming our doc comment as the authority; renders it as select-widget placeholder text |
| aaai (2026-08-19) | same withdrawal (**claim withdrawn**) | excluded it from their contrast test across **28 call sites** — diff line numbers, a "Not selected" status, onboarding steps |
| apimokka (2026-08-19) | focus ring "cannot be rendered" on iced 0.14, over-scoped, withdrawn, 0.34.0 (**claim withdrawn**) | written into **RFC MK-023**, their accessibility contract, as a reason full Tab traversal might be unachievable |
| orbok (2026-08-19) | same withdrawal (**claim withdrawn**) | carried the same statement "almost verbatim" |
| knotra, RFC-072 (2026-08-19) | contrast thresholds are floors, never ceilings — never stated to consumers (**standing answer, undiscoverable**) | knotra asserted `border` against `surface` *stays below* AA (4.5) to justify excluding a notice tone — a bound snora has never held and does not guarantee; no consumer-facing page said thresholds are one-directional until this RFC |

Eleven downstream/review reports, across all four cases, and every one of
the five withdrawal-propagation instances found by the consumer — two
of them only while reading a
seven-release migration bundle. Naming five instances is not a claim
that the propagation list is complete: four consumers told us; the
others were not asked.

RFC-039 correctly documented the dialog card in `docs/src/design/`. What
neither that RFC nor its review caught was that
`docs/src/guides/overlays.md` — the page a consumer actually reads about
dialogs — still stated the opposite. Adding the new page was not the
whole job; retracting the old denial was the missed half.

RFC-056 was the mirror-image miss: the implementation grepped `crates/`
for stale references to the removed shim and fixed what it found there,
but the rule as originally written only named capabilities *landing*,
so the equivalent sweep of `docs/src/` for the capability *leaving*
wasn't in scope until review caught it.

RFC-059's two instances are neither arrival nor removal — nothing about
snora changed. A review control (`BLOCKED`) closed a question with an
over-scoped claim, and a governance covenant answered a question that was
never asked outside `contributing/`. Both are **standing answers**: true
facts about snora that already existed, reachable only from the half of
the book a consumer does not read. tekstide declined to adopt snora
partly for want of the second one — the cost of this omission is not
hypothetical either.

When gating, ungating, or removing a capability (or a specific path to
one) behind `design` (or any feature) — or when recording a governance
decision that answers a question a consumer would ask — grep the
default-path docs for the specific claim the change contradicts, or add
a consumer-facing page/line stating the answer, before considering the
documentation done. Arrival claims ("X is not available") when adding,
resolution claims ("X resolves at this path") when removing, and a
reachable statement of the answer when it is a standing one. An empty
grep is not the acceptance signal by itself — read each surviving hit
and confirm it is still true for the path it describes; a claim can
also hide across a line wrap that a naive single-line grep pattern
misses.

**And when a release withdraws or narrows a claim consumers may have
relied on**, the release note names what to re-check, not only what
changed — in the same voice and the same place as the re-check line an
appearance change already carries (see, e.g., the modal-dim migration
guides' "re-check any screenshot tests…" convention). There is no grep
for "we stopped asserting something" — this is not a check to
mechanise, it is a question the release-note author answers, because
they are the person who knows: *did this release withdraw, narrow, or
correct anything we previously told consumers? If so, does the note say
what a consumer who acted on it should now do?*

## Current status

*Snora 0.73.0, re-derived 2026-12-16 (RFC-062); indicator 2 is read after the tag.* *(The heading no longer carries the version, so links to it do not
break at each release; corrected 2026-11-28, from the 0.67 audit, which found the link dead.)*

**Every row states a measured value against its threshold and whether
the threshold is met — a prose verdict alone is what let "Within
budget" sit beside a 3.2×-over-threshold figure for ten minors
(RFC-062).**

| Indicator | Threshold | Current | Met? |
|---|---|---|---|
| 1. Compile time | 30 000 ms, developer machine, cold | **Measured 2026-09-12, no longer unassessed.** **~0.2 s marginal** (`snora-widgets` alone, closure warm; 181–222 ms over four runs on a 16-core desktop) — **~150× under**. The cold-closure reading is 29 523 ms on the same machine, but that cost is `iced`'s and is paid by every snora consumer whether or not a widget is enabled, so per-widget gating cannot reduce it; the marginal number is the one this indicator's own purpose needs. **The procedure printed here until today measured a no-op** (393 ms — `cargo clean -p <pkg>` does not reach the release profile); corrected above. The threshold's magnitude fits the cold-closure quantity rather than the marginal one — flagged for the owner, not silently rewritten | **No** |
| 2. Binary size | 150 KiB (153,600 B) stripped (`widgets_diff_bytes`) | **94,976 B (~93 KiB)**, from `binary-size.csv`'s 0.73.0 row, read back after the tag. **61.8% of the 153,600 B bar**. It moved **−256 B** from 0.72.0's 95,232, a clean comparison (rustc 1.100.1, `ubuntu-latest` in both rows): `engine_bytes` fell 3,712 and `widgets_bytes` 3,968. Not attributed; 0.73 removed the toast relay and changed the disabled form controls' drawing (not measured). (`design_bytes` fell 6,016, and `design_diff_bytes` is 10,368, from 12,416: noted, not an indicator.) *0.72.0: 95,232 B, +512 B, a clean comparison.* *0.71.0: 94,720 B, −33,664 B, a clean comparison; not a saving: a build with widgets was 20,608 B larger, most likely because a sheet scrolls from 0.71.0, so the engine holds the first `scrollable` (not measured).* *0.70.0: 128,384 B, +8,448 B, a clean comparison.* *0.69.0: 119,936 B, −1,536 B, a clean comparison.* *0.68.0: 121,472 B, +9,216 B, a clean comparison.* *0.67.0: 112,256 B, +4,864 B, not a clean comparison (rustc 1.100.0 → 1.100.1).* *0.66.0: 107,392 B, +1,280 B, a clean comparison.* *0.65.0: 106,112 B, −1,792 B, a clean comparison.* *0.64.0: 107,904 B, +512 B, a clean comparison.* *0.63.0: 107,392 B, +5,632 B, a clean comparison.* *0.62.0: 101,760 B, −3,072 B, not a clean comparison (rustc 1.99.1 → 1.100.0).* *0.61.0: 104,832 B, −2,304 B, a clean comparison, from `focus_zone` and `Control::id`.* *0.60.0: 107,136 B, +5,632 B, from RFC-123's arrow keys and RFC-125's covered-layer rule (expected, not measured). 0.59.0: 101,504 B, +46,208 B, attributed on 2026-11-11 with `cargo bloat`: about 70% of the `.text` growth is the first `scrollable` the probe instantiates, which the dropdown has been since a tall menu must scroll (RFC-124, ruling 4), and `MenuAnchor` and the cover are 13%. The probe shows the largest case, since it had no `scrollable` of its own. No change: the scroller is there so no item is out of reach.* *(Corrected 2026-11-12: at the 0.60.0 cut the architect wrote that row's figures into the verdict column, so this cell kept 0.59.0's figures and the verdict was lost.)* | **No** |
| 3. Heavy optional dep | >500 KB compiled crate, not already shared | None — re-checked for 0.73.0 against the manifests: no new dependency since 0.72.0; the disabled look (RFC-150) is snora's own code. 0.72's opt-in `system-appearance` brings, on Linux, the D-Bus crates iced's own theme detection already uses (`zbus` through `mundy` under `iced_winit`): in the default build nothing new is compiled for it, and an application that turned iced's theme detection off compiles them for this feature alone. *(The 0.72.0 cut did not re-derive this row or the next; corrected at 0.73.0.)* | **No** |
| 4. Platform-specific dep | Any system library not already required | None — re-checked for 0.73.0: `Cargo.lock` changed since 0.72.0 in snora's own versions and one unpublished example (`gpu_free_probe`), with no third-party crate. `system-appearance` links no system library: `cargo tree -p snora -e normal` lists the same four `-sys` crates with and without it | **No** |
| 5. Field requests | Three independent applications | None received | **No** |

**No indicator is met, and that is now measured rather than open.**
Indicator 1 was the one that could still have gone either way; it was
measured on 2026-09-12 and came back ~150× under on the quantity gating
could actually change. The trigger needs two or more; it has none. See
[design decisions § coarse `widgets` feature gate](design-decisions.md#why-widget-feature-gating-is-coarse-not-per-widget)
for the full not-fired statement.

Re-evaluate at each release — `release-process.md`'s checklist now
points here (RFC-062; previously nothing did, which is how this table
went ten minors without an update).

## Icon and asset feature policy

The icon feature policy is intentionally separate from the widget-splitting
criteria above. It is documented in `docs/src/guides/icons.md` (the
"Why icons are feature-gated" section). Key rules:

- `Icon::Text` is always available (no feature flag).
- `lucide-icons` and `svg-icons` are optional. Without `widgets` they add only the `Icon` variants (and, for
  `svg-icons`, iced's `svg`); drawing them is `snora-widgets`' job.
- Adding a new icon ecosystem (a third icon pack) requires an RFC and
  evidence of repeated demand.
- Raster asset helpers are application responsibility.
