# Public API freeze review

The register of evidence for declaring snora 1.0. Update it in the change that moves a row.

> **Declaring 1.0 is the owner's explicit judgment.** The gates below are evidence for that judgment, not a procedure that
> decides it. Their definitions, including gate 3's "third-party" and "production-grade", are not open questions for the
> architect.

**Core gates: eight of eleven met.** Open: gate 1 (an iced major upgrade), gate 2 (the core vocabulary unchanged for two minors) and gate 3 (a
confirmed third-party production app).
**Design gates: two of eight met** (D-7 and D-8). Open: D-1 to D-6. **This is the only place the counts are stated.**

**Every open gate but three waits on something outside this project:** D-1, D-2 and gate 1 on an upstream iced major; D-5, D-6 and
gate 3 on adopters. The other three were reopened by snora's own changes, and are earned by waiting: D-3 and D-4 at 0.75, so 0.80 at the earliest,
and gate 2 at 0.79, so 0.81 at the earliest.

A date on a row is when its evidence was last re-derived. **A row with no date rests on a judgment** that no command settles. The
long form of each row, with how it came to be, is [this page as of 0.78.0](https://github.com/nabbisen/snora/blob/0.78.0/docs/src/contributing/api-freeze-review.md).

## 1.0 gates

| Gate | Status |
|---|---|
| 1. One iced major upgrade completed, and lived on for a minor or more | ⬜ Waits on iced. [What to re-check when it comes](#when-iced-moves-to-a-new-major) |
| 2. Two consecutive minors without vocabulary churn | ⬜ **Reopened at 0.79 (RFC-166):** the type `Escape` is removed, the first `snora-core` type to go since the gate was met at v0.16. **0.81 at the earliest.** It covers `snora-core`'s vocabulary: a type renamed or removed. An addition (`Closes` in 0.79, a variant of `MenuAction` in 0.78) is not churn by this gate's count. The design vocabulary has D-3 and D-4 |
| 3. At least one third-party or production-grade app | ⬜ Seven teams have corresponded, and six adopted: **apimokka**, **arama**, **orbok**, **knotra** (published on crates.io), **aaai** and **logolig**. tekstide evaluated snora and declined. All are adjacent to snora's owner, and none has told us of users outside its own. Whether that meets the two words is the owner's judgment |
| 4. `AppLayout` construction policy decided | ✅ v0.11 |
| 5. Render-semantics tests cover z-stack, dismissal, toast and RTL | ✅ v0.43.0. Each of the four asserts that something is **blocked**, not only that something is reachable, and each test was seen to fail with its mechanism removed (`render_semantics.rs`). [What it does not establish](#what-gate-5-does-not-establish) |
| 6. Feature-matrix CI stable | ✅ v0.11 |
| 7. Public API freeze review completed | ✅ v0.18 |
| 8. An example exercises every major surface | ✅ v0.12 (the workbench) |
| 9a. Binary-size trend monitored | ✅ v0.29.0. The signal dominates the noise: a documentation-only release moved it by 0.0008 % |
| 9b. Compile-time trend monitored | ✅ v0.37.0, **for `design_overhead_ratio` only, and with its sensitivity stated:** it shows a regression above about 10 % and not one of 5 % |
| 10. No hidden feature-combination failures | ✅ Held by CI's feature matrix |
| 11. Every snora control is reachable, operable and visibly focused from the keyboard (WCAG 2.1.1, 2.4.7) | ✅ v0.55.0. Held by `every_control.rs`, which takes every new control as a subject, and by `text_input.rs` and `text_input_legible.rs` for the one control that is not built on `control`. An application's own iced `button` is not a snora control *(2026-12-17)* |

### When iced moves to a new major

**Also re-run the keyboard checks that rest on iced internals:** the move that answers Tab and the router's text-field rule depend on iced reporting a `text_input` just before its `focusable` (RFC-116 R-2; guarded by `a_focused_text_field_takes_every_arrow_key`), the digit routes on `KeyPressed`'s `physical_key`, and `Inert`, `Keyed`, the starting point and `Control`'s drawn status on `RedrawRequested` preceding every draw (RFC-119, RFC-120, RFC-121; the status's `Disabled` fallback is unreachable while that order holds, 0.62 audit). A failing guard means the rule silently stopped holding. And RFC-116 R-3: if iced's own button has become focusable, compare it with `control`. **Then re-check the test harness before trusting a green suite:** `.cargo/config.toml` sets `ICED_TEST_BACKEND = "tiny-skia"` (RFC-099 R-1), which relies on `iced_test` 0.14 reading that variable and on wgpu's headless constructor returning before it constructs its `Instance` when the hint is not `"wgpu"`. If either changes, the line stops working **without an error** and parallel simulator tests can crash with SIGSEGV in the Vulkan loader again. **To re-check, use a probe that cannot pass by accident:** run a simulator test with `ICED_TEST_BACKEND=no-such-backend` exported — it **must panic** with *"Create new headless renderer"*, because no renderer accepts that hint. If it passes instead, the variable is no longer being read and the protection is gone. (Do not use `ICED_TEST_BACKEND=wgpu` as the probe: an `iced_test` that ignored the variable would also default to wgpu and crash, so a crash there proves nothing.) Recorded here because a gate row is what an iced upgrade will actually read. **Also re-run the keyboard probe (RFC-116):** in `iced_test`, check whether Tab reaches an iced `button` and whether Enter and Space press it. If iced's own button has become focusable and operable, compare it with snora's `control`. If upstream is equivalent, `control` is superseded: deprecate it and adopt upstream.

### What gate 5 does not establish

`render_semantics.rs` asserts **composition**: layer order, which surfaces are drawn, which are dismissible, and how direction
mirrors them. It must pass **unmodified** across every release; a change that has to edit it has changed composition. It compares no
pixels. The rendered sweeps do that, in CI. RTL has three tests against about fifteen LTR scenarios: coverage, not parity.

With the `design` feature inactive, rendered output is meant to be unchanged from release to release. One application has confirmed
it at pixel level: arama's screenshots of one dialog at 0.25.0 and 0.29.0 were byte-identical.

## Snora Design gates

These are apart from the core gates and do not block snora's 1.0. The process behind them is [API governance](api-governance.md).

| Gate | Status |
|---|---|
| D-1. One iced major upgrade survived with the design feature enabled | ⬜ Comes with gate 1 |
| D-2. The minimal path is clean after the iced upgrade | ⬜ Comes with gate 1 |
| D-3. Token model stable for two consecutive minors | ⬜ **Reopened at 0.75 (RFC-153)** by three changes the covenant forbids: the ring is drawn from `palette.focus` and not from `FocusTokens::ring_color`; the focus floor of `Palette::check` is 4.5:1, not 3:1; and `ring_color` and `FocusTokens::new` were removed at 0.78. **0.80 at the earliest** |
| D-4. Style bridge stable for two consecutive minors | ⬜ Reopened with D-3: the covenant resets both together. The bridge itself did not change |
| D-5. A real app in serious production use of the design tokens | ⬜ Comes with gate 3 |
| D-6. The promotion process used at least once, with evidence | ⬜ Waits on adopters: a promotion needs a recipe in use in two applications, or one and an outside request, and none has been reported. Promoting one to close the gate would prove the opposite of what it tests *(2026-09-12)* |
| D-7. No component-catalog creep | ✅ Reviewed at every minor's cut against the [scope boundary](api-governance.md#scope-boundary). Clean at 0.79 *(2027-01-01)*. Next at 0.80 |
| D-8. `snora-design` published | ✅ v0.20.0 |

## The surface under review

| Item | Status |
|---|---|
| `snora-core` and `snora-design` depend on no iced crate and not on each other | ✅ Held by CI: `check-iced-free-leaves.sh`, `check-dependency-edges.sh` |
| `snora-widgets` depends on core and iced, not on `snora` | ✅ Held by CI for the default features; with `--all-features`, checked by hand *(2026-09-12)* |
| `snora` re-exports the whole intended vocabulary | ✅ Every public `snora-core` type is reachable from `snora` *(2026-09-12)* |
| Feature flags documented and tested | ✅ Held by CI's feature matrix; the [gating criteria](feature-gating-criteria.md) say what it covers |
| Per-widget feature gates are not justified | ✅ No indicator is met *(2026-12-29)* |
| Names are clear and free of an LTR assumption; defaults suit both directions; no variant is app-specific | ✅ |
| `Debug` and `Clone` on public types; `PartialEq` on value types | ✅ `SheetSize` has no `Eq`, because it holds an `f32` |
| Every builder is `#[must_use]`, and names are consistent | ✅ Every one in `snora-core` *(2026-12-29)* |
| Z-stack order documented and tested | ✅ The boundaries between neighbors are asserted, dialog and sheet directly. **Not asserted:** the full order as one sequence *(2026-09-03)* |
| Overlay semantics, toast order | ✅ [The eight laws](../reference/overlay-interaction-semantics.md) name their tests |
| The vocabulary page matches the source | ✅ Held by `vocabulary_guard.rs` |
| A migration guide for every minor | ✅ Held by `check-migration-guides.sh` |
| The docs say what ABDD does not cover | ✅ |
| docs.rs renders every feature's items | ✅ *(2026-09-12)* |
| Binary size and compile time are recorded for every release | ✅ Held by `check-budget-rows.sh` at the cut |

### For the 1.0 review: which enums are exhaustive

**A new variant on an exhaustive enum is a breaking change** (a downstream exhaustive `match` stops compiling), so
whether each public enum stays exhaustive is part of what 1.0 freezes. `snora-core`'s public enums are:

| Exhaustive (12) | `#[non_exhaustive]` (5) |
|---|---|
| `BreadcrumbAction`, `Closes`, `Cycle`, `Edge`, `LayoutDirection`, `MenuAction`, `SheetEdge`, `SheetSize`, `TabAction`, `ToastIntent`, `ToastLifetime`, `ToastPosition` | `Digits`, `Icon`, `Platform`, `ShortcutAction`, `TargetRole` |

- **`Icon` became `#[non_exhaustive]` in 0.67** (RFC-142). Two of its variants exist only
  under a feature, so a feature turned on by another crate breaks an exhaustive match on it.
- `snora-design`'s `Tone`, `Density`, `TextContrast`, `Scheme` and `TextScale` are exhaustive; its `ContrastLevel`,
  `ThresholdClass` and `PaletteProblem` are `#[non_exhaustive]`.
- **Whether the others stay exhaustive is the owner's 1.0 judgment.** Recorded here as evidence, not decided. Some
  are closed by nature (`LayoutDirection`, `Edge`, `SheetEdge`, `Cycle`), where exhaustiveness serves the matcher;
  others are open-ended (`ToastIntent`, `ToastPosition`, `MenuAction` and the like).

## Record

What happened, kept as it was written. Where it speaks of a row, it is the row as it was then.

### Gate 5 was ticked for 24 minors when it should not have been

It was ✅ from v0.17 on tests that were all positive: a button inside an overlay is reachable, a corner click dismisses. None asked
whether input that should be blocked is blocked, and it was not, in four places at once (RFC-084, fixed in 0.41.0). The gate was
re-ticked at v0.43.0, once each dimension had a negative assertion. **A tick that is right by luck cannot be told from one that is
right by evidence, until someone looks.** That is why rows carry the date of their evidence (RFC-094).

### Type names: re-derivation, 2026-09-12 — the audit held, and was three types short

This row was the first of the two stale instances that fired the unswept-rows
deferral. It read *"complete as of v0.17.0"* for twenty-nine minors. Re-derived
now by enumerating the public surface rather than re-reading the old list.

**All 22 originally audited types are still present under their audited names.**
No renames, no removals from `snora-core`.

**Three public types in `snora-core` were never covered by the audit**, all
from RFC-060's zone navigation (0.39.0): `FocusZone`, `Cycle`, and
`ZonePresence`. *(`FocusZone` and `ZonePresence`, with `next_zone`, were deprecated in 0.61.0
and removed in 0.64.0, RFC-126. The rows below are the review of their time; `Cycle` stays.)*
Put through the same seven questions:

| Question | `FocusZone` / `Cycle` / `ZonePresence` |
|---|---|
| Names clear, stable, LTR-assumption-free | ✅ `FocusZone` names slots (`Header`, `SideBar`, `Body`, `Footer`), never physical sides |
| Variants use logical concepts | ✅ `Cycle::{Forward, Backward}` — **not** `Left`/`Right`, which is the trap this question exists to catch |
| Defaults sensible under LTR and RTL | ✅ `ZonePresence::default()` is all-optional-slots-absent, the body-only case, and is direction-free. `FocusZone`/`Cycle` have no `Default`, correctly — neither has a defensible one |
| No variant too app-specific | ✅ all four zones are `AppLayout` slots; `Tab` and `Crumb` are deliberately *not* zones |
| `Debug`, `Clone` present | ✅ all three also derive `Copy`, `PartialEq`, `Eq`, `Hash` |
| `PartialEq` on value types | ✅ all three |
| Cycle order needs no RTL mirroring | ✅ the order is logical (`Header → SideBar → Body → Footer`); under RTL the sidebar moves physically but remains the start-edge rail after the header — stated in the type's own rustdoc as a deliberate ABDD decision |

**They pass.** The audit's criteria were sound enough that types added
twenty-two minors later satisfy them without amendment — which is the useful
finding, more than the tick.

**One real gap fell out of the re-derivation, and is fixed in the same change.**
`reference/vocabulary.md` opens *"Every public enum in snora-core"* and did not
list `FocusZone` or `Cycle`; the page carried a completeness claim about itself
that was false since 0.39.0. A **Zone navigation** section now covers all three
types. The Documentation-review row below is re-derived accordingly.

**Design-track vocabulary is governed separately** (D-3/D-4, the additive-only
covenant) and is not audited here. For the record at 0.47.0 it is ten types —
`Color`, `Density`, `FocusTokens`, `Palette`, `Radius`, `Spacing`, `TextRole`,
`Tokens`, `Tone`, `Typography` — with `Emphasis` and `Size` confirmed gone from
every crate (0.45.0, RFC-095). `snora-style` exposes no public struct or enum.

### Sweep record — 2026-09-12

RFC-094 swept the seven test-backed rows (its Q-1) and left the rest listed but
unswept, with a deferral whose condition was **a second row found stale by other
work**. That condition fired: the 2026-09-12 audit found the type-names row 29
minors stale, and re-deriving D-7 found its stated per-minor scope review had
not run since v0.24 — 23 minors during which `snora-widgets/src` moved
+1,897/−788 across 28 files. Two instances is the pattern the deferral was
waiting for, so this is that sweep.

**What it changed.** Nineteen rows now carry a re-derivation date. Four gates
moved: **D-3** and **D-4** re-earned, **D-7** closed on a review actually
performed, and the crate-level feature-flag row re-ticked because the
`design-only` matrix entry RFC-094 demanded now exists. Two release-hygiene
rows closed on evidence that accumulated after they were opened — 36 and 38
rows of real CI measurements where RFC-041's bug had left `N/A`.

**What it found.** The type-names audit **held** — types added twenty-two
minors after it was written satisfy its criteria without amendment — but it was
**three types short**, and chasing that turned up a real defect:
`reference/vocabulary.md` claimed to list *"every public enum in snora-core"*
and had omitted `FocusZone` and `Cycle` since 0.39.0. Fixed in the same change.
Gate 2's tick turned out not to be wrong but **unfalsifiable**, because nobody
had recorded which vocabulary it governed; its scope is now written down.

**What it deliberately did not do.** Rows resting on judgement rather than on a
command — *"README one-liner is accurate"*, *"Docs distinguish ABDD from full
i18n/accessibility"*, *"ABDD checklist adopted"*, *"CHANGELOG is complete"*,
*"Builder names are consistent"* and the like — **were left undated on purpose.**
Dating them would assert a re-derivation that did not happen, and under RFC-094's
Q-2 convention an undated row already says the true thing: nobody has re-derived
it. A sweep that dated every row to look complete would destroy the one signal
this register has.

**The mechanism worth noting.** Several rows did not need re-deriving so much as
**reclassifying**: `snora-core` has no iced dependency, the engine-only build, the
feature matrix, the getting-started path and the migration guides are now all
enforced by CI gates that did not exist when their rows were written. Those rows
moved from *verified once* to *cannot silently become false* — which is the
distinction this project has spent RFC-090 to RFC-097 building, arriving in its
own 1.0 register.

### D-3 and D-4 as they held at 0.73.0, before the 0.75.0 reopening

**Reopened at 0.75 (RFC-153)** by three forbidden changes (D-3's row names them): the focus ring is drawn from `palette.focus` and
no longer from `FocusTokens::ring_color`, the focus floor of `Palette::check` is 4.5:1, and `ring_color` and `FocusTokens::new` are
deprecated at 0.75 and removed at 0.78. **The rows below are the two as they stood at 0.73.0, kept as they were written.**

D-3. Token model stable for ≥2 consecutive minors: ✅ **Holds at 0.73.0 (re-derived 2026-12-16):** since the 0.47.0 tag, `snora-design` and `snora-style` changed by addition only. No public item was removed and no public signature changed (the removed `pub` lines of `git diff 0.47.0 -- crates/snora-design/src crates/snora-style/src`: one, `pub use palette::Palette`, now in a grouped `pub use`); the new fields are on `#[non_exhaustive]` types; `Palette` still has 18 color roles. **Guarded since 0.71:** `snora-design`'s `book_figures.rs` (P11) pins the token surface and `snora`'s `frozen_surface.rs` the style bridge; each fails on a removed, renamed or retyped frozen item. Neither sees a change of meaning under the same name and type. **Re-earned 0.47.0**, having been reset 2026-09-06 (RFC-095) when `Emphasis` and `Size` were removed under RFC-036's reopening condition. Two consecutive stable minors, **verified mechanically rather than asserted**: `crates/snora-design/src/variants.rs` and `tokens.rs` are byte-unchanged since the 0.45.0 tag, and the only diff to `snora-design` across 0.46.0 → 0.47.0 is `#![forbid(unsafe_code)]` plus doc comments in a `#[cfg(test)]` module — neither a surface change. *(re-derived 2026-09-12)*

D-4. Style bridge stable for ≥2 consecutive minors: ✅ **Holds at 0.73.0** (re-derived 2026-12-16, as D-3). **Re-earned 0.47.0**, same two minors as D-3. The bridge never moved even at the reset — the covenant resets both gates together regardless of which frozen item changed — and `crates/snora-style/src` carries the same single `#![forbid(unsafe_code)]` line as its only diff across 0.46.0 → 0.47.0. `snora-style` exposes no public struct or enum at all, which is why its surface is stable by construction rather than by discipline. *(re-derived 2026-09-12)* **0.54.0 (RFC-112 Q-2):** `snora-style` gained a default-on Cargo feature, `iced-default`. The covenant's forbidden list covers items, signatures, `Palette` roles and token meanings, and a feature touches none of them; a default build is identical. **Not a forbidden change; D-3 and D-4 stay closed.** The one narrow case: `default-features = false` on `snora-style` now also drops iced's defaults. *(2026-11-07)*

### Why D-3 and D-4 were reopened at 0.45.0

**D-3 and D-4 are reopened as of 0.45.0 (RFC-095) — the first time either has
been.** From v0.20.0 through v0.44.0 the closure held, and was itself
**qualified**, not an unbroken surface: across v0.20.0 → v0.25.2,
`crates/snora-design/src/palette.rs` narrowed `Palette::roles()` from `pub`
to `#[cfg(test)] pub(crate)` (DEC-12 — a removal from the public API,
deliberate SemVer hardening against a future breaking change on role
addition to `#[non_exhaustive] Palette`), and
`crates/snora-design/src/contrast.rs`'s `composite_over` gained a
debug-only precondition (`debug_assert!(bg.is_opaque())`) with no signature
change. Both were deliberate hardening, and neither altered the token
*model* (all 18 `Palette` role fields, `Tokens`, and every preset were
byte-for-byte unchanged) or the style bridge (which changed by addition
only — `style::progress::toned`, v0.21). See RFC-036 §Evidence for the
full `git diff` record from that period.

**What actually reopened it:** `Emphasis` and `Size`, two of the four
enums in `variants.rs`, were read by nothing for 24 minors — confirmed by
all six adopting teams, not inferred from their silence — and `Size`
additionally shadowed `iced::Size` with no compiler error to warn a
consumer. Removing either is a forbidden change under the additive-only
covenant (`api-governance.md`); RFC-095 paid that price explicitly rather
than treating "nothing reads them" as license to remove them quietly. The
covenant's own condition is that a forbidden change **must** reset D-3 and
D-4 in the same change, regardless of which frozen item moved or whether
the style bridge itself was touched — the gate's value is in being
expensive to reverse, not in precisely scoping the blast radius. `Tone`
and `Density` are unaffected; the token model is otherwise unchanged.

D-3 and D-4 are re-earned the same way they were the first time: by
holding stable across two consecutive minors, no sooner than **0.47.0**.
