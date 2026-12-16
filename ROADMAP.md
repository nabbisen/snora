# Roadmap

This document records the directions snora's maintainers expect to
take in upcoming releases, with rough priority and reasoning. It is
**not** a commitment — order and scope can change in response to
real-world usage and feedback. Items move from this document into
[CHANGELOG.md](CHANGELOG.md) when they ship.

For released history, see [CHANGELOG.md](CHANGELOG.md). For the
*why* behind closed design decisions, see
[`docs/src/contributing/design-decisions.md`](docs/src/contributing/design-decisions.md).

## Guiding principles (unchanging)

These constrain what *can* be on the roadmap:

- **Snora is a framework, not a UI components library.** New
  components only ship if they fit the skeleton + overlay model,
  serve typical desktop chrome (header / sidebar / body / footer
  / tabs / breadcrumbs / status), and do not pull snora toward
  being a generic widget library.
- **ABDD is non-negotiable.** Every layout-affecting addition must
  use logical edges (`Edge::Start` / `Edge::End`) and respect
  `LayoutDirection`. We do not accept widgets with hardcoded
  left/right.
- **`snora-core` stays iced-free.** Anything that needs iced goes
  into `snora` (engine) or `snora-widgets` (visuals).
- **Vocabulary over flags.** New configuration is expressed via a
  named enum, not a `bool` or magic constant.
- **No silent drops.** If an `AppLayout` field is populated, the
  engine renders it; a missing close sink only suppresses the
  click-outside backdrop, never the content.

## Post-0.17: toward 1.0

**Nine** of eleven 1.0 gates are satisfied; gates 1 and 3 are open. The register is
[`api-freeze-review.md`](docs/src/contributing/api-freeze-review.md), and all eleven are
summarised at the end of this page. *(Corrected 2026-11-11: this line said "eight of
ten" after gate 11 was added and met.)* The gates with a history:

1. One iced major upgrade completed. ⬜
3. At least one third-party or production-grade app. ⬜
7. Public API freeze review completed. ✅ v0.18
9. Binary-size and compile-time trends (≥2 data points). ✅ **v0.37.0** —
   split into 9a/9b at v0.29.0 and both now satisfied. 9a (binary size) on
   four post-fix rows. 9b (compile time) on four `design_overhead_ratio`
   rows, closed **with its sensitivity stated rather than ticked clean**:
   the ratio moved −4.44% across a release that changed no executable
   code, so it detects a regression above roughly 10% and cannot see a 5%
   one — a ~5× improvement on the absolute columns it replaced (23–30%
   spread over the same releases), and materially weaker than 9a, whose
   series moved −0.0008% on the same kind of control. Closed because no
   better number is available: RFC-050 examined and rejected
   repeat-runs/median-of-N, and nothing else is queued. This gate had been
   reopened or clock-reset four times since v0.25.3.

Work on these proceeds alongside any v0.18+ feature work. There is no
scheduled date for 1.0: **declaring it is the owner's explicit judgment** (2026-11-12), and
the gates are its evidence.

## Snora Design System (complete — RFC-020 … RFC-040)

The Snora Design System shipped across five minor releases:

- **v0.19** — Foundation groundwork (RFC-020–030): iced-free `snora-design`
  crate, token model, WCAG AA contrast tests, iced style bridge, pilot
  button/card helpers, CI quality gates, accessibility and governance docs.
  `snora-design` was `publish = false` in v0.19.
- **v0.20** — Activation (RFC-031): `snora-design` published; release gate
  satisfied; `design` confirmed opt-in.
- **v0.21** — Primitives (RFC-032): notice, chip, and progress.
- **v0.23** — Recipes and governance (RFC-033, RFC-034): four initial recipes,
  API governance process.
- **v0.24** — Architect-review cleanup: chip contrast fix, measurement
  methodology improvements, documentation corrections.

All RFC-020 through RFC-034 are in `rfcs/done/`.

**Appearance milestone (RFC-037 … RFC-040) — complete.** A second design
phase, opened after real-world use showed that an application built on
snora looked flat and unresponsive: snora's own chrome never participated
in the token system. v0.26.0 delivered the color half (an emitted
`iced::Theme` that chrome follows transitively); v0.27.0 the surfaces and
geometry (dialog card, derived modal dim, chrome spacing and radius).

**Elevation was never delivered and is not planned.** `Tokens` carries no
shadow or elevation scale, and adding one is a frozen-surface change under
RFC-036's covenant that no RFC in this milestone chose to pay for. Early
scoping listed it; that was an assumption about a vocabulary that does not
exist.

The `design` feature remains **opt-in** (`default = ["widgets"]`), and from
v0.27.0 the new surfaces are opt-in *per call site* on top of that — with
`design` inactive, rendering is unchanged. Making `design` default-on
requires an explicit size/build-cost review and a future RFC or release
decision — measurement alone does not automatically flip the default.

Future design work is governed by
[`api-governance.md`](docs/src/contributing/api-governance.md) and the
D-gates.

## Scheduled — the 2026-09-12 internal audit

A project-wide audit by the snora architect across requirements, security and
threat model, external design, documentation, codebase, tests, examples and
schedule. **Ten findings, every one verified against the tree** rather than taken
from memory; the full record with the commands run is in
`.git-exclude/reviewed/audit-2026-09-12/`.

**The shape of it:** snora gates compilation, clippy, rustdoc, feature
combinations, iced-freedom, workflow syntax, doc links, version snippets,
migration guides, docs-only claims, and whether upstream still compiles after a
fresh resolve. **Seven workflows, and not one of them is about security.** Four of
the ten findings are the same defect this project has spent RFC-090 to RFC-096
naming: a property that holds by habit rather than by mechanism.

### 0.47.0 — the mechanisms that are free

Every item here is small, and each replaces a habit with something that refuses.

| Finding | Work | Owner |
|---|---|---|
| Zero `unsafe` across 13,331 lines, enforced by nothing | `#![forbid(unsafe_code)]` in all five crates — the property is already true, so adopting it cannot regress and can never be lost | dev team |
| *"independent, iced-free leaves"* — iced-freedom gated twice, independence not at all | A `design-isolation` step asserting `snora-core` and `snora-design` do not depend on each other. Mirrors the two RFC-083 gates beside it | dev team |
| MSRV `1.88` published, verified only weekly against a graph we do not ship, plus a manual release step | An MSRV job against the **committed** lockfile. Conformance holds today (0 deps demand higher, checked); the gate is what is missing | dev team |
| WCAG floors in up to four copies, guarded by a comment that says *"check all three"* and has already failed once (`1.3` drifted from `3.0`, RFC-071) | A `scripts/check-*.sh` in the family that exists, asserting the copies agree | dev team |
| 1.0 status header precise for the 8-of-10 track, vague for the 1-of-8 track | State both fractions. RFC-062's own condemned shape, in the document that answers *"is snora ready for 1.0"* | architect |
| `Icon::Svg` parses a file at render time with no stated trust boundary | One paragraph in `guides/icons.md`. *"Your own assets"* is a heading, not a contract | architect |
| 21 example crates, 16 in the acceptance matrix, exclusion unstated | One sentence naming the size probes and book snippets as infrastructure | architect |

**0.47.0 is also the earliest D-3 and D-4 can be re-earned**, having been reset at
0.45.0 under RFC-036's reopening condition. That is coincidence, not design, but
it makes 0.47.0 the release where the design track stops shrinking.

### Shipped in 0.47.0, not 0.48.0 — the one that needed a design, not a fix

**Both halves landed early.** RFC-097 was scheduled for 0.48.0 and was written,
accepted, implemented and reviewed while 0.47.0's own work was still in review,
so both reached `main` before either was tagged. A release contains what is on
`main`; the schedule compressed, and this record says so rather than leaving a
0.48.0 heading that nothing will ever fill. The section below is kept as written
because it is the statement of the problem, and the problem is what the release
notes should be read against.

**snora has no threat model.** `SECURITY.md` covers reporting and nothing else —
and asks reporters for *"scripted server responses"*, boilerplate from a project
with a network surface, which snora does not have. The one piece of real
threat-model content in the repository is inside `migration-0.40-to-0.41.md`,
where RFC-084's containment fix is correctly framed as UI integrity — unfindable
by anyone not upgrading across that exact boundary.

**And nothing scans 310 dependency packages for known vulnerabilities.** No
`cargo-audit`, no `cargo-deny`, no advisory database, across five crates
published to crates.io.

These are one piece of work in the right order — **the model first, the mechanism
second** — because a gate adopted without a model saying what it defends is a
gate nobody can scope. The model also has to answer what snora explicitly does
*not* defend, which is the half that stops the scope growing forever.

### Not scheduled, and why

**The remaining 33 unswept rows of `api-freeze-review.md`.** RFC-094 swept the
seven test-backed rows and deliberately left the rest (Q-1). This audit found one
of them — *"Type-names audit: complete as of v0.17.0"* — is **29 minors stale**,
in the register that governs 1.0, across which the public type surface
demonstrably changed. That single row gets re-derived with the header fix above;
the other 32 become a deferral-register row with a condition rather than a
standing intention.

**Coverage tooling.** There is none, and it is deliberately not proposed. Checked
against the project's actual recent gaps: menu-plus-modal had every line covered
and coverage is blind to combinations; `--features design` alone was a
feature-matrix gap. Both would have been invisible to a coverage report. Recorded
so the reflex is not acted on later without this check being redone.

## Scheduled — the 2026-09-01 external audit

An external architect audited both the specification and the codebase.
Thirty-nine findings. **Eight were verified by the snora architect and all
eight held** — the two Criticals reproduced empirically (F-01 by a failing test,
F-13 by measurement), six more confirmed against source. **The remaining
thirty-one are taken on the audit's own evidence and are marked as such**;
each RFC requires its implementer to re-derive the figures it acts on rather
than inherit them.

One count was restated (F-29: 57 unrun tests by our measurement, not 68) and one
finding contradicted a standing ruling of ours and was right anyway (F-39 — see
RFC-087).

**Two are Critical and both are shipped today, in the default configuration.**

| Release | RFCs | Why this grouping |
|---|---|---|
| **0.40.2** | 087, 089 | **No crate code.** CI coverage, gate-5 correction, documentation sweep. Ships first because it costs nothing and removes noise from the two that matter |
| **0.41.0** | 084, **085** | **Both Criticals, together.** The plan split them so 085's new contrast suite would not delay 084's validated fix — **the suite was finished before the cut, so the condition ended and the split with it.** Holding 085 for a separate release would have cost a cycle for a reason that no longer applied (RFC-087's own finding, applied to ourselves) |
| **0.41.1** | 087, 089 | CI coverage and the documentation sweep. **Was 0.40.2 and did not ship** — 087 was scheduled *first* because it is what should have caught both Criticals, and it is now the oldest unstarted item from the audit |
| **0.42.0** | 086, 088, **090** | Toast contrast, the `iced` feature removal, and publishing moving into CI. **Shipped 2026-09-02 — the audit's last two items, plus the RFC the 0.41.1 cut produced** |

| **0.43.0** | 092, 093, plus gate 5's RTL containment test and a workflow linter | **No consumer-visible change at all** — tests, gates, and one documentation correction. Shipped 2026-09-02. The first release cut through `release.yaml` end to end with nothing at stake if it misbehaved |

| **0.44.0** | 094 | **No consumer-visible change.** Four claims in the 1.0 readiness register checked against the code for the first time; three were wrong. Shipped 2026-09-03 |

| **0.45.0** | 095 | **Breaking, narrowly.** `Emphasis` and `Size` removed after six teams confirmed neither is referenced. The first use of RFC-036's reopening condition: D-3 and D-4 reset in the same change. Shipped 2026-09-06 |

| **0.46.0** | 096 | **No behaviour change.** The eight overlay laws now carry their own evidence: six guarded, two stating deliberate absences, one gap found and closed. Also repoints four published doc links that pointed at a domain which does not resolve. Shipped 2026-09-06 |

**All six audit RFCs are shipped.** 084 and 085 (Criticals) in 0.41.0; 087 and
089 in 0.41.1, with 087 carrying a post-acceptance defect (D-1) found at the
0.41.1 cut and fixed the same day; 086 and 088 in 0.42.0.

**RFC-090 is not from the audit.** It came from the 0.41.1 cut, where three
written release rules were each broken by the person who wrote them — published
on a red `main`, from a laptop, under a tag first named `v0.41.1`. It moves
publishing into a tag-triggered workflow so those three stop being remembered
and start being refused. 0.42.0 is the first release cut through it.

**What 086 found that the audit did not.** The audit named two toast defects.
Measuring all five intents found a third: `Info` failed AA at 4.43:1 in both
stock themes, on the default path, because iced's own `primary` derivation had
never been under a contrast check.

**Why 084 and 085 ended up in the same release after all.** The split was
right when it was made: 085 needed a contrast suite built in `snora-widgets`,
which had never had one, and bundling would have held a validated Critical fix
behind weeks of new infrastructure. **The suite was finished before 0.41.0 was
cut.** The condition ended, so the split ended — keeping it would have delayed a
Critical for a reason that had stopped being true, which is precisely what
RFC-087 was opened about. A deferral that outlives its condition is the failure;
noticing costs nothing.

**What the audit found about us, not just about the code.** Our contrast
assertions guard the token layer thoroughly — RFC-058, 063, 065, 066, 071, 081
all tightened `snora-design` — and the widget layer, which actually paints text,
has no contrast assertion of any kind. Every containment test is positive, so a
dialog that dismissed itself passed all of them. **The suites' reach ends one
crate short of the pixels**, and that is RFC-085's real subject.

## After 0.68

**Ruled by the owner on 2026-11-27: selectable and customizable themes, for older and visually impaired people and for
everyone.** The shape:
- **Standard in snora, opt-in for each application, and outside the core components.** A user's appearance resolves to
  the `Tokens` (and the `iced::Theme` derived from them) before `view` runs, so no widget learns what an appearance
  is.
- **Inert until called.** Nothing changes for an application that does not call it, and no feature changes behaviour
  (RFC-139's principle).
- **Three layers:**
  - data and checks in `snora-design`: the color axes (light or dark, × low glare, standard, more or high contrast;
    eight palettes, six of which exist today), a text scale and a target size for any `Tokens`, and a report on a
    custom palette's failing pairs;
  - following the system's scheme, contrast and accent, as an opt-in subscription, measured on each OS first;
  - a settings screen as a book recipe and a section of the starter example, not API, until two adopters ask for a
    widget.

**The schedule:**
- **0.67 (done):** the themes RFC written and accepted as
  [RFC-144](rfcs/done/144-selectable-and-customizable-appearance.md) (owner, 2026-11-28).
- **0.68 (done, 2026-12-03):** the coverage release (see Recently shipped). No themes code.
- **0.69 (done, 2026-12-07), step 1, color:** the check report, the two low-glare palettes, the color axes and the
  recipe. With it, [RFC-145](rfcs/done/145-snoras-own-marks-depend-on-the-machines-fonts.md) (snora's own tick,
  chevron and × from a font of its own) and [RFC-147](rfcs/done/147-tab-can-focus-a-control-scrolled-out-of-view.md)
  (focus that moves without the pointer is scrolled into view). See Recently shipped.
  **Coverage tranche 3** (right-to-left and layout direction) is reviewed in full: 18 rows. Its last commit, G, lands
  after 0.70.0.

**Scoped by the owner on 2026-12-07** (`.git-exclude/tasks/architect/scope-0-70.md`, each question checked against the
owner's philosophy): **0.70 ships the two built pieces alone, as soon as they land,** so the published book (deployed from
`main`) and crates.io agree within days. The size step keeps its date and takes the next number.
- **0.70 (done, 2026-12-08), toasts and ids:** [RFC-148](rfcs/done/148-a-toast-holds-only-if-the-application-remembers-to-wire-it.md),
  the toast stack keeps each countdown itself and the attention relay is deprecated (owner, 2026-12-04); then
  [RFC-149](rfcs/done/149-rows-that-arrive-leave-focus-on-another-control.md) part 1, focus stays on a control whose
  id stays the same, with a debug warning where snora cannot tell (owner, 2026-12-05). **Breaks compiling:**
  `design::button` and the chips return builders, so code that needs an `Element` adds `.into()`. See Recently shipped.
- **0.71 (done, 2026-12-12), step 2, size:** a text scale and large targets on the design path, sheets that grow and
  scroll, and tab bars that wrap. With it, [RFC-146](rfcs/done/146-a-radio-group-option-cannot-be-disabled-on-its-own.md),
  one `radio_group` option unavailable, and a disabled radio group drawn legibly (the owner's ruling on amendment A,
  2026-12-11). See Recently shipped. **Measuring a sheet's content is not cached** (up to 3.2 ms a rebuild for 200
  wrapping rows); the trigger for caching is the bounded-work CI step failing, or an adopter reporting a slow sheet.
- **0.72 (done, 2026-12-14), step 3, following the system:** the opt-in `system-appearance` feature, and the book
  recommending it from the getting-started pages. With it, [RFC-149](rfcs/done/149-rows-that-arrive-leave-focus-on-another-control.md)
  part 2, `snora::list`, whose rows keep their own state. `snora_interaction::Keyed` removed. See Recently shipped.
  **A list costs about 7 % more per frame at 10,000 controls** (0.14 ms); the trigger to revisit is an adopter
  reporting frame cost with a list, or the bounded-work step failing.
**Scoped by the owner on 2026-12-15** (`.git-exclude/tasks/architect/scope-0-73.md`, each ruling verified against the
owner's philosophy; Q-2 amended and Q-4 narrowed by that verification, and accepted again):
- **0.73 (done, 2026-12-16), legible disabled controls and the relay removed:**
  - checkbox, toggle, radio group, select and slider are drawn legibly with a slash instead of an alpha, by
    [RFC-150](rfcs/done/150-a-disabled-control-cannot-be-read.md) (landed `a5295cf`);
  - RFC-148's deprecated relay is removed, by the versioning policy
    ([handoff](rfcs/handoffs/148-a-toast-holds-only-if-the-application-remembers-to-wire-it/removal-handoff.md)).
    **Breaks compiling** for an application that still calls it; most calls are deleted.
  - Cut as soon as the removal landed. See Recently shipped.
- **0.74, a control's state can be read:** [RFC-151](rfcs/accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md) (accepted 2026-12-15; after Unit 0, the route ruled 2026-12-15 and the look 2026-12-16; one question left, where a text input keeps the slash's room), for buttons and chips (disabled, and pressed:
  on `light_aaa` and `dark_aaa` a press now looks like a hover), and for text inputs (empty, typed, disabled).
  - **The hint in an empty `text_input` reads 1.00 to 1.10:1 on every preset** (measured 2026-12-15; the book states
    it).
  - **Text inputs come through snora's own text input** (owner, 2026-12-15, after Unit 0). It carries the edge, the
    hint and the disabled value. Changing the colors snora's theme hands iced was measured, and it breaks other widgets
    and cannot meet the rules, so iced's own inputs stay iced's, named in the book.
  - **The disabled part and snora's text input are built in 0.74,** as the book and the CHANGELOG print. The pressed
    part ships in the first cut after it is ready, and never holds 0.74.
  - With it, `Control::on_key` is removed (the versioning policy).
  - **Scoped by the owner on 2026-12-16** (`.git-exclude/tasks/architect/scope-0-74.md`, verified against the owner's
    philosophy, amendments A-1 to A-5 accepted):
    - **Unit 1a, buttons and chips** (L-1, L-2, L-5), starts at once; **Unit 1b, snora's text input**, when the text
      input's room (Round 4) is ruled. 1b moves the examples and book snippets that use iced's `text_input` to snora's,
      and the book recommends snora's alone (A-1). 1a's book lines say "from 0.74"; **0.74 waits for 1b**, as printed
      (A-2).
    - **`Control::on_key` removed by the architect first** (A-3).
    - **Cut when Unit 1 lands.** The press (L-3) runs alongside and never holds it.
- **First, the book audited as a whole:** [RFC-152](rfcs/proposed/152-the-book-is-not-checked-as-a-whole-for-what-is-current.md)
  (proposed 2026-12-16; the plan authorized by the owner the same day, H-2). Unit 0, an inventory of every page, runs
  beside Unit 1a. **Its corrections land before the 0.74 cut**; a reorganization follows the owner's ruling on the
  inventory. The ROADMAP itself is restructured by the architect before the cut (H-1).
- **Then four RFCs written during 0.74, in this order; none gates 0.74; built from 0.75:**
  1. **The token groups** (scheduled for 0.73, not written then; carried): `Palette::check` measures `palette.focus`,
     but the ring is drawn from `focus.ring_color`, so a focus color an application sets is approved and not drawn. No
     preset is affected (measured). The `new(x)` constructors of three `#[non_exhaustive]` groups are in the same RFC;
     their trigger stays recorded (the first field added to one of them).
  2. **iced's `tokio` feature:** snora chooses every application's executor (iced's own default is `thread-pool`) and
     has used it for nothing since 0.73. Unit 0 measures what dropping it breaks and what keeping it costs. If it is
     ruled before the 0.74 cut, 0.74 announces the removal for 0.77, the third minor after the notice; if not, 0.74
     gives only the advice true either way (A-5).
  3. **What the release relies on is tested:** coverage tranche 5 (188 rows, carried from 0.73) with the workbench's 18
     checklist items. Unit 0 maps each to a test that would fail; the builds close the gaps, including **a headless
     end-to-end flow of the workbench** that runs on every commit, which replaces the release checklist's hand check
     (A-4; the owner, 2026-12-16: nobody does a hand pass). The rows in RFC-151's and the token RFC's areas stay held
     until those are built.
  4. **The first frame following the system** (stikk's letter, owner D-2): our runs show macOS answering 0.5 to 0.8 s
     after every start, so a reader who chose dark may see a light default. It must need no extra call, and never make
     an application slow to start where the system has no answer.
- **Gating no release:**
  - Coverage tranche 4 (the public API's shape, 161 rows, with the 0.69 rustdoc audit's accepted tests) is complete,
    and landed before 0.72.
  - Coverage tranche 5 is RFC 3 above.
  - "Alongside" means running during, not finished by.
- **Deprecated items are removed in the third minor after their deprecation** (the versioning policy):
  `snora_interaction::Keyed` in 0.72 (done), RFC-148's relay in 0.73 (done), `Control::on_key` in 0.74 (done), and `snora-interaction`'s `ToastReport`,
  `ToastStack::report` and `Control::on_focus_change` (deprecated in 0.73, only the relay used them) in 0.76.
- **Letters to every team at 0.69 and at 0.72 only** (both written; from here, only by the correspondence bar).
- **Deferred, with a trigger:** a target floor on the engine path above `max(24, 1.5 × text)`. The design path's
  `targets.min` already raises every floor (to AAA's 44, say), and the accessibility guide says the engine path has no such
  setting. Revisit when a second adopter asks, or when iced gains a way to carry a page-wide value to a widget's layout.
  *Re-examined at step 2's Unit 0 (2026-12-08): iced 0.14 still passes `layout` no theme and no page-wide value, and
  200 % host text already gives 48 px targets (51.6 measured). Only large targets at standard text need the value.
  Kept deferred. The engine path's runtime text scale has the same cause and the same trigger.*

## Future wanted

- A caption role (about 12 px) and a monospace role in the typography tokens (apimokka, 2026-12-15, the first to raise
  it; not asked for). Proposed when a second team needs them.
- Type-ahead in menus, and arrow keys in the tab bar (RFC-116 L-10, L-11). Built when an
  adopter asks.
- A public way for an application to declare its structure to the focus rule: a
  container that stays when emptied, and controls that go together (RFC-120; owner,
  2026-11-08). Built when an adopter asks.
- A name shown when the keyboard reaches an icon-only (`Tooltip`) rail item (RFC-116
  L-5; owner, 2026-11-08). Not scheduled.
- F6 returning to the control last focused in a zone, rather than its first (RFC-126 Q-2).
  Built when an adopter asks.
- An id on snora's prefab controls (tabs, sidebar items, the header's trigger, breadcrumb crumbs, a
  notice's buttons, menu items) (RFC-127 Q-3). The `design::button` variants and the chips have one since
  0.70 (RFC-149 round 2: snora's own warning named the fix), and a toast's close mark has one made from the
  toast's id (round 3). The rest are followed by name where they keep their place, and never warned about. Built when
  an adopter asks.
- An id per notice, so a notice's buttons follow their notice (RFC-149 round 3). Built when a report shows rows
  arriving above a focused notice.

## Recently shipped

- **0.73.0** — disabled form controls that can be read, and the toast relay removed.
  - **A disabled checkbox, toggle, radio group, select or slider can be read** (RFC-150): no fade; a label of at least
    4.5:1, marks of at least 3:1, and a slash that says "unavailable" by shape. The pointer over one is `NotAllowed`.
    Screenshots of disabled controls change.
  - **The toast relay, tick and `Holds`, deprecated in 0.70, are removed** (RFC-148). Breaks compiling only for code
    that still names them; most calls are deleted.
  - **A build that draws in software only** (no `wgpu`) is supported, and CI checks that it resolves and links.

- **0.72.0** — following the system, and rows that keep their own state. No code change for an application.
  - **`snora::list`** (RFC-149 part 2): each row is paired with a key the application gives, so focus, a caret, a
    scroll offset and an open row stay with their row through every insert, removal, move and swap, in every kind of
    control, with no id. Measured: 309 of 324 cells right, 15 lost, none wrong.
  - **Following the system** (RFC-144 step 3, the last step): the opt-in `system-appearance` feature reports the
    person's color scheme and "more contrast" on Linux, macOS and Windows, and `SystemAppearance::resolve` turns it into
    an `Appearance`.
  - **A bad number no longer panics** snora's own controls. `snora_interaction::Keyed` removed, as announced.
  - The book, RFCs and comments now say **color**, the owner's spelling.

- **0.71.0** — size, and a choice that says what cannot be chosen. No code change for an application.
  - **Larger text and larger targets, on the design path** (RFC-144 step 2): five steps to 200 %, 44 px targets by one
    token, and the starter's Settings tab as the recipe. A sheet grows with the text and scrolls what does not fit; a
    tab bar wraps.
  - **A radio option that cannot be chosen yet** (RFC-146, from orbok): shown with a slash, readable, skipped by the
    arrows. A disabled group is the same state, and no longer dimmed. The other four disabled controls follow in 0.73.
  - **A focused slider or radio group keeps its keys** where they have nothing to do, and a Ctrl chord types nothing.
  - **The public rustdoc audit's corrections:** 49 false sentences, one of which (`header_menu`) could cover the page.

- **0.70.0** — toasts and ids. **One compile change:** `design::button`'s variants and two chips return a type that
  takes an `.id(..)`; add `.into()` where an `Element` was expected.
  - **The toast stack keeps each toast's time itself** (RFC-148) and sends `on_dismiss` when it runs out. Nothing
    needs wiring, and a toast waiting for room no longer expires unseen. The relay is deprecated (removed in 0.73);
    `Holds::sweep` and `Holds::attend` do nothing.
  - **Focus stays on a control whose id stays the same when rows arrive** (RFC-149 part 1). A debug build names a
    control snora cannot follow, once, and the fix is always an id the application can give.
  - Scoped by the owner on 2026-12-07 to ship these two alone, so the published book and crates.io agree.

- **0.69.0** — step 1 of selectable appearance, and focus kept in view. Nothing breaks at compile time.
  - **Focus that moves without the pointer is scrolled into view** (RFC-147, from aaai): Tab, a removal, a closing
    dialog or the application's own `focus(id)`. A pointer press never scrolls.
  - **Two soft presets and a way to choose** (RFC-144 step 1): `soft_light` and `soft_dark` hold body text between
    4.5:1 and 13:1; `Appearance { scheme, contrast }` resolves a reader's choice to a preset, and the starter's
    Settings tab is the recipe. `Palette::check()` reports a custom palette's failing pairs. The high-contrast presets
    draw no shadow, and the breadcrumb separator holds 3:1 everywhere.
  - **snora's tick, chevron and × come from a font of its own** (RFC-145, from logolig), so a machine with no font for
    them still shows them.
  - A tab or side bar item keeps focus after it switches the view. A toast stack taller than the window shows the
    newest toasts that fit whole.
  - **Every action in the examples can be taken from the keyboard,** and the examples hold their toasts. The
    migration guide says what to add to an application copied from one.
  - RFC-148 (the stack keeps each toast's countdown) and RFC-149 part 1 (focus follows an id that stays) are built
    and land for 0.70.

- **0.68.0** — the coverage release. Nothing breaks at compile time.
  - **Every keyboard, focus and overlay claim in the book now has a test** (the triage of about 956 audit rows, and
    tranches 1 and 2: floors and contrast, then keyboard, focus and the overlay laws). Each test was shown able to fail.
    Tranches 3 to 5 ride alongside 0.69 to 0.71.
  - **Six defects the tests and the letters found, fixed:**
    - every control's focus ring sits 2 px off it, so a filled control's ring can be seen;
    - the side bar's active item shows its ring (arama);
    - a dropdown with no room below opens above;
    - a select's chevron and a removable chip's × keep their width (aaai);
    - a labelled side bar's name keeps an inset from its highlight (arama);
    - every `radio_group` option (orbok) and the icon-only rail reach the minimum target size, and a saturated page's
      control border clears 1.5:1.
  - **The tests corrected more than twenty sentences of the book.** The migration guide lists what to re-check.
  - **CI's fonts in the local gates (step 46),** and the runner pinned to `ubuntu-26.04`. Four red `main` runs came
    from tests that passed on the developer's fonts only.
  - `cargo-semver-checks` runs at the cut. RFC-145, RFC-146 and RFC-147 are proposed, for 0.69 and 0.70.

- **0.67.0** — the third audit and what it found. One compile-time break.
  - **The audit** read 37 pages an adopter relies on (950 claims) and corrected 125. **Nine new guards** keep the
    book's lists, numbers, links and register true, and keep every public type nameable and every crate free of
    `unsafe`.
  - **A mark by shape on every toast and status notice** (RFC-143, WCAG 1.4.1), on by default, reversing RFC-093.
  - **`chip::tag`**, a read-only tag (RFC-141), because the recipe's was a disabled chip at under 2:1.
  - **`Icon` is `#[non_exhaustive]`** (RFC-142): a feature turned on by another crate had added a variant to it.
  - **The release path's own supply chain** (RFC-140): every GitHub Action pinned by commit, Rust installed by
    `rustup`, the tag's signature verified before publishing, and Dependabot's grouped monthly update reviewed and
    merged by the architect.
  - A form control's label breaks inside a word instead of being cut. `ShortcutRoute`, `TargetRole` and
    `TextContrast` are nameable through `snora`.
  - **RFC-144** (selectable and customizable appearance) is accepted, to build from 0.69.

- **0.66.0** — nothing breaks at compile time.
  - **`keeps_focus(id)`** (RFC-137): a control that shows or hides others after it (a disclosure, a tree node) keeps
    focus after Enter. Found by logolig on 0.65.0. The same work stopped RFC-120's removal path from handing focus
    to a control nobody pressed.
  - **A radio group in a row** (`.horizontal(true)`, RFC-138), from logolig's letter: it wraps, mirrors line by line,
    and keeps the column's keys.
  - **`lucide-icons` changes nothing snora draws itself** (RFC-139), found by the 0.67 audit: with the feature on and
    the font not loaded, the toast's × was a box, and a checked checkbox showed a "1". The principle it set: a Cargo
    feature may only make an API available.
  - The toast close target asserted exactly (housekeeping H-1).

- **Book and CI, 2026-11-18** (scoped as 0.66; no crate changed, so no release).
  - **The book's code compiles, or says why not** (RFC-136). 87 snippets are compiled from
    `examples/book_snippets`, and 10 are marked with their reason. A CI check fails on an unmarked
    one. Four stale snippets were fixed, one contradictory one is now run as tests, and 17 that were
    not valid Rust as a block were made valid.
  - **The drawn sweeps run their presets on parallel threads,** with every cell identical. The sweeps
    take 90 s instead of 346 s on four cores. CI's longest job is the wgpu tests (12 min 58 s).

- **0.65.0** — additions only. **A checkbox, a toggle, a radio group, a select and a slider the
  keyboard can reach** (RFC-134), on both paths, with iced's shapes and `direction` last. iced 0.14's
  own form controls cannot be reached by the keyboard. CI runs each renderer and feature set once,
  with the drawn sweeps in jobs of their own.

- **0.64.0** — a breaking release, so adopters migrate once.
  - **The F6 types deprecated in 0.61 are removed** (`next_zone`, `FocusZone`, `ZonePresence`).
  - **Every snora widget with a reading order takes the direction** (RFC-133): the removable chip, the
    notice, the progress bar, the footer and menus mirror under RTL, and snora's own text aligns to the
    start edge. Every LTR frame is unchanged.
  - **CI runs each renderer and feature set once:** 26 min 19 s to 14 min 39 s of wall clock.

- **0.63.0** — an audit of every visual guarantee in the book: contrast, surfaces, typography,
  direction and stability.
  - **Right-to-left is mirrored for real** (RFC-132): the header is a mirror image, the breadcrumb, toasts
    and icon rows mirror, Tab and `Ctrl+Tab` follow reading order, and a direction change keeps focus.
    `row_dir` returns a `LogicalRow`.
  - **Every word snora draws holds its palette's level, and every non-text element 3:1, on the drawn
    pixels** (RFC-131, RFC-135). The fixes: an inactive tab on `light_aaa`, a progress track invisible on
    the high-contrast presets, a `Debug` toast, a long menu's scrollbar, a raised card's border.
  - The book's false sentences are corrected, and every number it prints is asserted. It now says that
    iced's form controls cannot be reached by the keyboard (RFC-134 plans snora's own).

- **0.62.0** — an audit of every keyboard and overlay claim in the book (508 claims, 15 false).
  - **A sheet on the right has the width you asked for.** Since 0.4 it had the width of the space
    beside it: `OneThird` drew two thirds.
  - **F6 after a click counts from the zone clicked in,** as Tab does.
  - **Every text snora draws holds its preset's level, hovered and pressed included** (RFC-128,
    RFC-129). A notice's action is a ghost in the accent; 17 state colors moved. Each palette
    declares its level as `Palette::text_contrast`.
  - **`Ctrl+Enter` is the application's while a snora control has focus** (RFC-130).
  - Every normative keyboard, overlay and control claim has a test shown able to fail. The book's
    false sentences are corrected, and the guide says what to re-check.

- **0.61.0** — the keyboard between zones, and where focus starts.
  - **F6 moves focus between the frame's zones** (RFC-126), counted from where focus is,
    skipping zones with nothing to focus, and never under a cover. Before 0.61 the documented
    pattern moved no focus at all. `next_zone`, `FocusZone` and `ZonePresence` are deprecated,
    and removed in 0.64.0.
  - **A snora control takes `.id()`** (RFC-127), so iced's `focus(id)` can choose where focus
    starts, for example on a dialog's "Cancel".
  - CI installs the rendered jobs' Mesa from pinned, verified packages, so a mirror outage no
    longer blocks a release, and runs clippy with default features too. 0.60's build-cost move
    was investigated: mostly the runner.

- **0.60.0** — the keyboard inside a menu, and one meaning of "covered".
  - **↓ ↑ Home and End inside snora's menus** (RFC-123), wrapping. They are answered only
    while focus is on the menu or nowhere, so a text field keeps its arrows. Nothing to wire.
  - **A covered layer gets no pointer** (RFC-125): no hover, pointer shape or tooltip under a
    dialog, a sheet, or a menu with its backdrop. **A wheel over a dialog's dim no longer
    closes it,** which it did once per wheel event since 0.41.
  - `dismiss_on_escape` was removed. No deprecated item remains.
  - 0.59's binary-size jump was attributed: the dropdown's scrollable, kept.

- **0.59.0** — `app_header`'s dropdown, fixed (RFC-124). With the documented wiring its
  items could not be pressed (at least since 0.54), the keyboard could not reach them (from
  0.55), and opening a menu pushed the page down. It now floats over the page, anchored to
  its trigger, and the empty `Space` idiom is gone. The 0.56 toast-hover items were removed.

- **0.58.0** — your own content as a keyboard-reachable control: `snora::control` and
  `snora::design::control`, with iced `button`'s builder (RFC-122, asked for by aaai).
  This closes the last open item of RFC-116's keyboard plan that had an adopter waiting.
  The `snora-control` notice crate left the workspace.

- **0.57.0** — keyboard shortcuts, and a clearer name.
  - **Opt-in shortcuts** for tabs, sidebar items and the breadcrumb parent (RFC-116
    R-2). Each does exactly what a click does, is silent under overlays, and defers to a
    focused control that uses the key. The digits use the physical number row.
  - **An Escape message per overlay** (`AppLayout::escape`), superseding
    `dismiss_on_escape`.
  - **`snora-control` became `snora-interaction`.**
  - **The 0.54 deprecations were removed,** under the new rule: removed in the third
    minor after deprecation.
  - Workflow lint survives a download outage, verifying the cached actionlint every run.

- **0.56.0** — the keyboard, made predictable.
  - **A click presses a control and does not focus it** (RFC-121), as in 0.54. 0.55.0
    drew a ring after every click, and let Space or Enter press the clicked control
    again; its notes said it did not. A held key presses once, and Tab carries on
    from a clicked control.
  - **Focus after the focused control goes away** (RFC-120): to its nearest
    neighbour in the same group, else nothing. 0.55.0 left it to tree positions,
    and half the time one more Enter pressed a control nobody chose.
  - **A toast waits while the keyboard is on its ×** (`on_toast_attention`, superseding
    `on_toast_hover`).
  - The starter and workbench examples route Tab, and the real-window Tab check
    passed under native Wayland.

- **0.55.0** — keyboard access, Theme E's sizes, and the link.
  - **Every control snora draws is reachable and pressable from the keyboard**
    (RFC-116 R-1), on a focusable `control` in a new `snora-control` crate, with a
    focus ring snora draws. 1.0 gate 11 is met.
  - **Overlays: the keyboard does what the pointer can** (RFC-119): it reaches only
    what the pointer can press, Escape closes an overlay that closes on a click
    outside, focus returns to the opener, and the page is never reset. Found while
    writing the book for R-1, and fixed before either shipped.
  - **Sizes follow the reader** (RFC-115): targets ≥ max(24 px, 1.5 × text,
    `Tokens::targets.min`); icons at 1 em.
  - **`design::button::link`** (RFC-117, asked for by orbok), underlined under
    every line.
  - `release.yaml` skips crates already on crates.io (RFC-116 Unit 2b), which let
    `snora-control` be published first from the owner's machine.

- **0.54.0** — Theme E, older users, and an adopter's opt-out.
  - **Toasts last as long as their text takes to read**, errors stay until
    dismissed, and a toast under the pointer waits (RFC-113).
  - **The sidebar names its items on the rail** (RFC-114).
  - **Applications choose iced's features** through `iced-default` (RFC-112,
    reported by aaai).
  - **Two AAA presets** and `Tokens::presets()` (RFC-118, asked for by orbok).
  - **The book's keyboard claims are withdrawn:** iced 0.14's buttons take no
    keyboard input, which RFC-116 found, and which made keyboard access 1.0 gate 11.
  - **The supply-chain job, red for three weeks unnoticed, is green** through
    lockfile updates.

- **0.41.0** — **Both Criticals from the external audit.** A click on a dialog's
  own text dismissed it: `render_dialog` wrapped content in `center()` with no
  `opaque`, while `sheet.rs` did it correctly three files away. Four surfaces
  had the same omission — the dialog, the no-sink dim, scroll, and the toast
  stack. **Every render-semantics test before this was positive-only**, which is
  why a dialog that dismissed itself passed all of them; six negative
  assertions, derived from Law 8's own table, now exist and **gate 5 is
  reopened** (eight of ten → seven). Separately, the widget layer paired colors
  across token families — menu text at **1.89:1**, a sidebar icon at **1.51:1
  under `high_contrast_dark`**, the preset that exists for low-vision users, now
  9.96 and the best of the four. **The contrast suite that found them is the
  first this project has had in `snora-widgets`**, and it states plainly what
  its own derivation cannot reach.


- **Gate 9 split (recorded v0.29.0).** Binary-size trend monitoring is
  **satisfied** — four rows on one runner and methodology, and the series
  tracks real change. Compile-time monitoring stays **open**: the same four
  rows spread 21–27%, and the documentation-only 0.28.1 moved them 8–11%
  with zero code changed, so the variance exceeds any per-release signal.
  Recorded as 9a/9b rather than ticked whole — RFC-041 exists because a gate
  was once declared satisfied on data that did not support it.
- **0.40.0** — One workspace line did three kinds of damage, found from a **live
  docs.rs build failure** on the published `snora-core` (RFC-083). The workspace
  declared `lucide-icons` with its `iced` feature, every member inherited it, and
  lucide's own manifest turns that feature into **iced with `advanced`** — so the
  dependency-free vocabulary crate pulled the whole GUI stack, its docs.rs page
  would not build, and **`iced/advanced` was silently enabled for every consumer
  using `lucide-icons`** while our governance page said it was *"not
  stable-by-default"*. Nothing in snora used the feature: `snora-widgets`'
  own comment tells us not to call the method it exists to provide. One line
  removed it; a CI gate now holds `snora-core` iced-free under every feature
  combination, matching the gate `snora-design` has always had.
- **0.39.3** — A zero-code release, cut deliberately. Its only change is
  test-side: the 12px text-size and 24px pointer-target floors each iterated a
  hand-written list of six `Typography` roles, so a seventh would have escaped
  both silently; both now destructure exhaustively and a new role is a compile
  error. **The release exists as much for its measurement row** — 0.39.2 crossed
  a `rustc 1.97.1 → 1.98.0` boundary, and a second same-compiler row is what
  makes the next real release readable against anything.
- **0.39.2** — Four findings from **tekstide**, who declined adoption and closed
  their channel, then sent the most precise report of the cycle. The **12-pixel
  text floor** — stated in two guides as *"the floor is 12 logical pixels,
  nothing else"* — was asserted by nothing, while both its neighbouring
  mandatory floors are enforced (24px pointer targets per role and padding step;
  contrast thresholds as a compile error). It is asserted now for all four
  presets, and the docs say what the assertion **cannot** cover: a consumer's
  own `Tokens`, whose fields are public and covenant-frozen. Separately, the
  decision register listed tekstide as a live concrete-app trigger for focus
  trapping **after they withdrew**, a high-contrast checklist bullet was
  mandatory and unsatisfiable in the same breath, and `menus.md` said nothing
  about in-menu keyboard traversal either way. Every register row now carries
  the date its evidence was last confirmed.
- **0.39.1** — `migrations.md` promised *"each minor release ships a focused
  migration guide"* and **six minors had none** — two of them from this month,
  written off by applying a different document's rule without checking what the
  index said. Three documents carried three rules, and a fourth statement turned
  up in the same file as the first. They now say one thing, unconditionally:
  **every minor ships a guide**, and one for a minor that broke nothing says so
  in a sentence. A derived check found **18** gaps where a hand audit found six.
  Separately, a release was being written up four times, and the letters and the
  guide were answering the same question for the same audience (RFC-080). The
  guide is now canonical and a letter carries only what is specific to a team —
  **because RFC-067's re-check reaches a future adopter through the guide and
  never through a letter they were not sent.**
- **0.39.0** — `snora::keyboard::cycle_zones` returned a type the facade did not
  export (RFC-076). A consumer depending only on `snora` could call it and match
  `Some(_)` but could not name `Cycle` — and our own doc comments told them to
  reach into `snora_core` instead, which is how the gap survived a release.
  `pub use snora_core::focus;` closes it; a sweep of all **25** `snora-core`
  public types confirms no other instance. Separately, **arama measured the
  dialog card over photographic content and found the border invisible against
  the dim** — 1.02:1 — with the dim-to-fill step carrying the separation
  (RFC-077). Swept over the full content range, `border ǀ dim` reaches **1.00:1
  in every preset**; `dim ǀ fill` never drops below 3.16. So RFC-058's repair is
  real but works at the card's *inner* edge, not the outline, and RFC-066's
  `max(…)` assertion is load-bearing on one branch. **No palette value, no
  `DIM_ALPHA`, no assertion changed.** Both found by **arama**.
- **0.38.3** — The release checklist named two files by hand, so every version
  snippet outside them had drifted (RFC-074) — `crates/snora/src/lib.rs` told
  **docs.rs readers of 0.38.2 to depend on 0.25**, and `reference/widgets.md`
  showed `0.6`, thirty-two minors stale. The checklist line now invokes a check
  that derives the expected minor from `Cargo.toml` and scans crate doc comments
  as well as the book. Separately, the **1.0 gate register disagreed with itself
  about gate 9b** in three live statements while its own table said closed
  (RFC-075) — the register other pages are told to defer to — and
  `api-governance.md`'s frozen style-bridge enumeration named **15 of 22**
  public functions, missing the six line-height helpers and `theme()`. The
  enumeration is deleted rather than extended: the covenant's own sentence
  already defines the surface completely. Sixteen findings from a commissioned
  audit; **no crate code changed**, doc comments only.
- **0.38.2** — Three pages that outlived the facts they stated, found in a
  pre-cut audit rather than by any test (RFC-073). `migrations.md` linked three
  pre-0.7 guides that were absent from `SUMMARY.md`, so mdBook never built them
  and every reader clicking got a **404 on the published site** — invisible to
  source-level link checking, since all three files exist on disk.
  `build-cost-budget.md` said **gate 9b was open** in three places; it closed at
  v0.37.0. And the accessibility checklist still called the `*_line_height()`
  helpers "deferred, not blocked" a release after they shipped. A fourth,
  unrelated instance of the same shape surfaced during the work and was fixed
  alongside. **No crate code changed at all.** `scripts/check-built-links.py`
  now exists as a manual tool — deliberately not a CI gate.
- **0.38.1** — Three assertions and pages that had drifted from the code they
  describe. `engine-surfaces.md` had published the **pre-repair** border figures
  since 0.34.0 and the **pre-RFC-065** dim figures since 0.37.0, and the
  `VISIBILITY_FLOOR` those numbers justified was so slack that `light`'s border
  could have regressed from 3.38:1 to 1.31:1 and still passed — the 0.34.0
  accessibility repair was unprotected by the very test that measured it. The
  floor is now `NON_TEXT_MIN` (3.0), unsplit, with both worst cases and the
  release each was measured at recorded beside it (RFC-071). Separately, the
  typography scale had never been stated against **iced's own default
  line-height, `Relative(1.3)`** — so `title` matches it exactly and three roles
  are deliberately tighter, while our readability guidance implied applying any
  role was uniformly an improvement (RFC-070, found by **orbok**). And contrast
  thresholds are now documented as **floors, never ceilings**, after a consumer
  asserted the opposite (RFC-072, from **knotra**). No palette value changed, no
  public API changed, nothing rendered differently.
- **0.38.0** — The typography scale stopped being half-tooled (RFC-068), and
  the book stopped claiming verification it did not have (RFC-069). `TextRole`
  carries `size` and `line_height`; `snora-style::text` had six helpers for the
  first and none for the second, so applying line-height meant reaching through
  two struct fields and hand-building `LineHeight::Relative` — in snora's own
  published examples. Six `<role>_line_height` helpers now sit beside their size
  counterparts, guarded by a test exhaustive on **two** axes: a new `Typography`
  role and a new `TextRole` field are each a compile error until tooled.
  Separately, all **111** Rust fences in `docs/src` were `rust,ignore`, and the
  policy blamed snippet shape — the real cause is that the book has no library
  path, so nothing importing `snora` can compile at any size. Twelve fences on
  the frozen covenant surface are now `{{#include}}`d from a compiled
  `publish = false` member; three that showed a *type's shape* rather than usage
  were deliberately left as prose. **No rendered output changed.** Found by
  auditing after **knotra** measured no line-height applied anywhere across
  three crates.
- **0.37.2** — Release notes now name the **re-check**, not only the correction,
  when a claim is withdrawn (RFC-067). Two consumer-facing claims were withdrawn
  in 0.34.0 — an invented `text_muted` contrast exemption, and an over-scoped
  "a focus ring cannot be rendered on iced 0.14" — both explained thoroughly,
  and neither saying what a consumer who had *already acted on them* should do.
  **Five propagations across four consumers followed, every one found by the
  consumer**: two accessibility suites narrowed on our authority (one across 28
  call sites of user-facing text), and two downstream accessibility contracts
  citing a limitation that was not one. The documentation-scope rule gains a
  fourth case and the release checklist the question that fires it; this release
  carries the retroactive re-check for both. Reported by **knotra** while
  planning a migration, corroborated by **aaai**, **orbok** and **apimokka**.
- **0.37.1** — The dim assertion became a sweep (RFC-066). RFC-065 checked the
  dialog card against the dim over three *discrete* surfaces; the dim is painted
  over whatever the application rendered, a *continuum*, and for two presets the
  true worst case is an **interior** minimum where the card's border and fill
  contrast cross — invisible to a three-point check. Nothing failed, but two
  published figures were overstated: `high_contrast_light` 7.37 → **4.58**,
  `high_contrast_dark` 5.25 → **4.45**. Demonstrated rather than argued: a
  perturbation where all three named surfaces pass at 3.16–3.21 while the swept
  minimum is **2.98** — a boundary the old check would have shipped. Reported by
  **tekstide** as a question about our method, from a team that had already
  closed its correspondence thread.
- **0.37.0** — The modal dim became a measurable surface (RFC-065). RFC-063
  closed the *role* axis — no `Palette` role can be added without declaring
  where it renders — but not the *surface* axis: the dim is derived at render
  time and was invisible to a contrast suite that can only name `Palette`
  surfaces. Measured, `light`'s dialog card was distinguishable from its own
  dimmed backdrop at **2.85:1**, below SC 1.4.11's 3:1, by either available
  signal. The derivation moved into `snora-design` as a pure function so one
  definition serves both the engine and the suite, and `DIM_ALPHA` went 0.40 →
  0.44 — an appearance change: every modal on the `design` path dims slightly
  harder. Found by transposing a defect **tekstide** reported in their *own*
  codebase, where it passed; here it failed.
- **0.36.1** — Every `ignore`-fenced doctest audited (RFC-064). `ignore` was
  the fence anyone reached for and nothing asked why: of 19, 16 were promoted
  to their strongest reachable rung — one to a full run, having carried an
  `assert_eq!` that had never executed, and 15 to `no_run`, which compiles and
  catches API drift at no runtime cost. The audit found **three documented
  examples that did not compile at all**, invisible because nothing compiled
  them. The three that remain ignored now each carry a stated reason. The
  policy's claim that doctest counts were "tracked in the release checklist"
  was false in both halves — the count was stale and the checklist line did not
  exist; both are fixed, and the policy now covers all five crates rather than
  the two it was written for. Also recorded: gate **9b**'s literal closure
  condition is met, and the gate is deliberately held to 9a's four-row
  precedent rather than closed at its own weakest reading.
- **0.36.0** — Three accessibility gates that existed only as prose now have
  mechanisms behind them. The 24×24 pointer-target rule gains a height-axis
  assertion (RFC-061) — the width axis is marked review-only, because content
  advance is not token-derivable and claiming otherwise would promise a
  guarantee we cannot measure; `chip`'s dismiss control was measured against
  iced's real fallback font at 15.0px and given a token-derived square target.
  The contrast pair list is no longer hand-maintained (RFC-063): every
  `Palette` role now declares where it renders and at what threshold, enforced
  by exhaustive destructuring, so a nineteenth role cannot be added without
  answering the question nobody asked about `text_muted` for its entire life —
  35 pairs, 140 assertions, up from 19/76. And the feature-gating status table
  no longer contradicts its own threshold (RFC-062): it had recorded "within
  budget" beside a figure 3.2× over for ten minors. Every indicator now carries
  a measured value; the crate-split trigger is verified **not** fired. RFC-061
  and RFC-063 both originate with tekstide.
- **0.35.0** — Frame-level keyboard navigation (RFC-060) and a compile-time
  trend signal that is actually a signal (RFC-050). `snora-core::focus` adds
  pure, iced-free zone vocabulary — `FocusZone`, `Cycle`, `ZonePresence`,
  `next_zone` — cycling the four skeleton slots in logical order, suspended
  while a modal is open. Snora deliberately **does not take Tab**: it supplies
  the decision and recommends F6/Shift+F6, leaving Tab meaning "next control".
  This closes a deferral that had sat at "out of v0.20 scope" for fourteen
  minors; modal focus *trapping* remains staged, now behind one measured
  question rather than "unproven". Alongside it, RFC-050 replaced the
  compile-time trend watch points with `design_overhead_ratio`, after five
  post-fix releases showed the absolute columns swinging 36–60% — including a
  documentation-only release that moved every one of them +36% to +55%.
- **0.34.0** — Border and muted-text contrast repaired (RFC-058), and two
  answers moved to where consumers read them (RFC-059). Both came from
  **tekstide**, a prospective adopter who evaluated snora end to end, declined,
  and sent their findings anyway. `border` was asserted in **none** of the
  twelve mandatory contrast pairs and shipped at 1.19–1.43:1 against WCAG 2.1
  SC 1.4.11's 3:1; asserting it surfaced a second untested role, `text_muted`,
  failing AA at 4.46:1 on one pair. First exercise of RFC-036's accessibility
  carve-out — assertion first, failure captured, then the value repaired. The
  `light`/`dark` border change is **visible**, and stated as such. Alongside it:
  a consumer-facing `design/stability.md`, because the token-surface guarantee
  they said would *"change our calculus more than any feature"* already existed
  — filed where only contributors read it.
- **0.33.1** — Typography made discoverable (RFC-057). A six-role text scale
  with size *and* line-height has existed since v0.20, tested and demonstrated
  in the workbench, and nothing told a developer it was there. Two new pages,
  plus removal of a **contributor checklist item asserting line-height was
  unusable in iced 0.14** — false, and a review gate rather than a stale
  comment, which is why it survived several design releases. Documentation
  only; nothing about rendering changed.
- **0.33.0** — `snora_widgets::design::{style, theme}` removed (RFC-056). The
  compatibility re-exports RFC-055 left behind while relocating the style layer
  are gone one release later, rather than deprecated: `#[deprecated]` on a
  `pub use` emits no warning at all, and the audience for one was hypothetical
  — nothing documents `snora-widgets` as a direct dependency. A compile error
  with a named replacement serves that reader better than a warning they may
  never see. **`snora::design::*` consumers are unaffected**; a migration guide
  covers the direct-import case. `snora-widgets` now exposes no style surface
  at all, which makes `architecture.md`'s description of it — optional prefab
  widgets, consumed through `snora` — true without qualification for the first
  time since the design system landed.
- **0.32.0** — `snora-style`, a fifth crate (RFC-055). The token→iced style
  bridge — `card_raised`, `to_iced_color`, the theme emitter — lived inside
  `snora-widgets` while having **three** consumers: the prefab widgets, the
  engine chrome's dialog card, and applications calling
  `snora::design::style::*` on their own iced widgets. One vocabulary,
  physically inside one of its three users, so the engine reached sideways and
  `design` could not be enabled without `widgets`.
  **`design` and `widgets` are now independent** — four expressible
  configurations where three existed, the new one being design without widgets.
  No public path changed and nothing is deprecated; the `snora-widgets`
  re-exports remain as compatibility shims. The default configuration is
  **byte-for-byte unchanged**, which is what proves the new crate is a genuinely
  conditional dependency.
- **0.31.0** — `snora::design::responsive_render` (RFC-053). Width exposure
  shipped in 0.28.0 rendered through the engine path unconditionally, so a
  `design`-path application adopting it silently lost the styled dialog card
  and the token-derived modal dim — responsive layout and design chrome were
  mutually exclusive. Reported by apimokka, for whom that dim *is* the
  accessibility fix their adoption existed to deliver, and who therefore could
  not adopt width exposure at all. **It also self-blocked**: RFC-046 deferred
  breakpoint behaviour pending real consumer thresholds, and the consumer who
  would supply them was blocked by this.
  **Also fixes** the compile-time measurement clean, which never reached the
  `release` profiles it was meant to invalidate (RFC-052). Gate 9b's clock
  **resets** — third methodology discontinuity; the gate moved further from
  closure, not nearer.
- **0.30.0** — `examples/responsive_body`: an engine-only responsive example
  composed the way snora's known consumers actually build (RFC-051).
  `responsive_render` shipped in 0.28.0 because a downstream team asked for
  it, yet every demonstration of it taught `AppLayout::side_bar` built from
  prefab widgets — which that team uses none of. The new example varies
  `body`'s own composition instead, with engine-only enforced by the compiler
  rather than by discipline. Additive; nothing else changed.
  **Also fixes** version snippets in the icons guide, stale since 0.28.0
  because the 0.29.0 release missed a checklist item that names that file.
- **0.29.0** — `snora-dialog-card` now names the card. Since 0.27.0 it was
  attached to the dialog's full-window centring container, so resolving it
  returned window-sized bounds and the actual card carried no identifier at
  all — a stable identifier that was present on every render and pointed at
  the wrong element. The centring container is now `snora-dialog`; the card
  keeps the `snora-dialog-card` name, re-pointed (RFC-049). **First rename
  exercised under the identifier compatibility policy** shipped in 0.28.0:
  it is a minor bump, announced in the CHANGELOG and migration guide rather
  than avoided. No deprecation bridge is possible for string identifiers, so
  a test asserting the old referent changes meaning silently — accepted only
  because no consumer had adopted 0.28.0 identifiers yet.
- **0.28.1** — From a second downstream field report (**arama**). snora's
  documentation contradicted itself about the dialog card: `overlays.md`
  promised "a centered modal card" and denied any card chrome eleven lines
  later, in the same file, since at least v0.25.0. The behaviour was correct
  and the card had shipped in 0.27.0 — the docs were what was wrong. Seven
  claim sites and four z-stack tables now distinguish what `snora::render`
  draws from what `snora::design::render` draws, and the dialogs guide
  surfaces the card instead of implying it will never exist (RFC-048). The
  rule whose absence caused this — **when a `design`-gated capability lands,
  every default-path page that denies it is in scope** — is now written down.
  Documentation only; no code changed.
- **0.28.0** — From the first substantive downstream field report.
  `snora::responsive_render` exposes the layout's available width — snora
  observed window size nowhere before, so every consumer wanting
  breakpoints wrote that plumbing themselves (RFC-046). Stable identifiers
  on every surface snora renders itself — the modal dim, backdrops, dialog
  card, sheet panel, toasts, skeleton regions — which are exactly the
  surfaces an application cannot label, because it never sees them
  (RFC-047). Identifier names are now a compatibility surface.
  **snora deliberately prescribes no breakpoint thresholds**; that is
  deferred until there is evidence about what real applications converge
  on, which this release makes gatherable.
- **0.27.1** — snora's assistive-technology position stated: it will
  integrate an accessibility tree when iced exposes one, and will not build
  a parallel abstraction meanwhile. The ABDD claim is bounded where it
  overclaimed — "accessibility correct from day one" now reads
  "layout-direction and visual accessibility … not assistive-technology
  support" (RFC-045). Documentation only.

- **0.27.0** — Appearance milestone complete. `snora::design::render`
  gives the dialog a real card and derives the modal dim from tokens —
  fixing a latent defect where the hardcoded 40% black scrim was
  *completely invisible* over `high_contrast_dark`'s pure-black background
  (RFC-039). `snora::design::widget::*` derives chrome spacing and radius
  from the token scales, replacing seven unrelated padding shapes and
  square corners (RFC-040). Both are opt-in **per call site**, not per
  feature flag: existing call sites keep their exact appearance.
  Measurement `runner_os` fixed — GitHub reserves `RUNNER_*`, so v0.26's
  override was silently ignored (RFC-044).

- **0.26.0** — Appearance milestone, first half. `snora::design::theme`
  emits an `iced::Theme` from Snora Design tokens, so stock iced widgets
  and the window background follow the same palette as snora's design
  primitives (RFC-038); DEC-02 amended to split theme-*producing*
  (permitted under `design`) from theme-*owning* (still declined), and
  RFC-020's long-unsatisfied "boundary statement in docs" criterion
  discharged (RFC-037); budget measurement methodology corrected — the
  size probes never called the features they measured, so
  `widgets_diff_bytes` had been reporting 0 (RFC-043).

- **0.25.3** — Documentation accuracy, measurement integrity, build
  reproducibility. Corrected in-tree docs that still described a
  three-crate workspace five releases after `snora-design` shipped
  (RFC-035); design-surface freeze review closing D-3/D-4 with an
  additive-only covenant (RFC-036); fixed measurement workflows that had
  **never** run on a release tag and reopened gate 9 (RFC-041); declared
  `rust-version = "1.88"` — the documented 1.85 was false; committed
  `Cargo.lock` with a weekly unpinned-build job (RFC-042). No public API,
  feature-flag, or runtime behavior change.
- **0.25.2** — Workspace resolver `"2"` → `"3"`; member globbing; version
  snippets. No source change.
- **0.25.1** — `snora::design::contrast` facade re-export.
- **0.25.0** — Measurement methodology fix (size-probe crates replacing hello/workbench diff); build-cost cold-clean fix; RFC-031 index fix; docs corrections.
- **0.24.0** — Architect-review cleanup: M-4 chip contrast fix, M-1/M-2/M-3/M-5/M-6/M-7 must-fixes, S-series should-fixes, all from v0.23 review.
- **0.23.0** — Recipes and dogfood process (RFC-033): four initial recipes (empty-state, background-task, error-recovery, result-card); RFC-034 governance formally closed. All 15 design-track RFCs complete.
- **0.22.0** — Code quality and doc audit: chip dedup, new tests (chip/notice/progress), three new design doc pages (notices/chips/progress), stale version refs cleaned.
- **0.21.0** — Notice, chip, and progress primitives (RFC-032); design workbench updated.
- **0.20.0** — Snora Design activation: `snora-design` published; RFC-031 release gate satisfied; `design` opt-in confirmed; migration guide 0.19→0.20.
- **0.19.1** — CI fixes: `measure-compile-time.sh` missing-space bug fixed;
  `binary-size.csv` schema corrected (7-field rows); Gate 9 ✅ (binary-size
  and build-cost both have ≥2 real CI data points). Remaining 1.0 blockers:
  gate 1 (iced upgrade) and gate 3 (third-party app).
  **This gate-9 claim was false and was retracted in 0.25.3 (RFC-041):**
  the workflows had never run on a release tag, and every row was `N/A`.
  Left here as written rather than edited, per the append-only record
  policy — see 0.25.3 above and 0.29.0 for where the gate actually stands.
- **0.19.0** — Snora Design System foundation (RFC-020–030, opt-in `design`
  feature): `snora-design` crate, style bridge, pilot button/card helpers,
  CI quality gates, accessibility docs, API governance, design workbench.
  `publish = false` until v0.20 activation. Docs gate fixed (book.toml,
  fence-tag policy). Migration guide: 0.18 → 0.19.
- **0.18** — Documentation maturity: contributing index; version snippets updated to 0.17; Gate 7 ✅ (API freeze review complete, 7/10 gates satisfied).
- **0.17** — 1.0 gate advancement: `Icon` gains `PartialEq`; two RTL
  render-semantics integration tests (10 total); keyboard.rs doc fence fix;
  first build-cost data points in all three CSVs; api-freeze-review.md
  fully updated (6/10 gates satisfied); Gate 2 ✅ (vocabulary stable
  v0.13–v0.16).
- **0.16** — Strategic evidence: alternate engine boundary doc; performance
  envelope + render-cost script; downstream feedback and feature-request
  issue templates; feedback-and-scope guide; README contribution section.
- **0.15** — Public surface and adoption maturity: docs.rs metadata;
  install.md version fix; versioning policy + migration template; decision
  index; starter application example.
- **0.14** — Interaction and boundary clarity: `dismiss_on_escape` helper;
  warning color const; overlay accessibility boundary; icons feature-gating
  policy; examples acceptance matrix.
- **0.13** — Design expansion: anchored popover study; API freeze review
  tracker; tooltip/persistent-toast evidence check.
- **0.12** — Semantic testing and ABDD maturity: RFC-011-D full acceptance;
  ABDD checklist; workbench example; compile-time tracking; doc test policy.
- **0.11** — Foundation hardening: main Rust CI; toast ordering bugfix;
  `AppLayout` `#[non_exhaustive]`; overlay semantics; render-semantics
  test harness; RFC directory.

## Longer-term: 1.0

> **The critical path to 1.0 is mostly not ours.** Of the open gates,
> **core gate 1** (an iced major upgrade) waits on upstream, **core gate 3**
> and **D-5** wait on an adopter reaching production, **D-1/D-2** are coupled
> to gate 1, and **D-6** needs recipe-usage evidence no consumer has yet
> produced. That is five of six open gates resting on two external events.
>
> **The controllable part is finished.** The 2026-09-12 register sweep
> re-earned D-3 and D-4 and closed D-7, taking the design track to four of
> eight; the core track has stood at eight of ten since v0.37.0. There is no
> queue of snora-side work standing between here and 1.0 — which is why this
> section says so at the top. Read as a work queue, the list below invites
> the wrong question ("when will you finish?"); the honest one is "what has
> to happen elsewhere?"

Snora hits 1.0 when the API surface has been stable across a few
releases and we are confident it will not need a wholesale redesign.

The full readiness checklist is in
[`docs/src/contributing/api-freeze-review.md`](docs/src/contributing/api-freeze-review.md).

**Summary of 1.0 gates** (✅ = satisfied):

1. One iced major upgrade completed and lived on ≥1 minor. ⬜
2. Two consecutive minors without vocabulary churn. ✅ v0.13–v0.16
   (core vocabulary; the design surface has its own D-3/D-4 — scope
   written down 2026-09-12, having been undefined until then)
3. At least one third-party or production-grade app. ⬜
4. AppLayout construction policy decided. ✅ v0.11
5. Render-semantics tests cover z-stack, dismissal, toast, RTL. ✅ v0.43.0
   (ticked at v0.17 before any test asserted blocking; re-ticked on evidence, RFC-084)
6. Feature-matrix CI stable. ✅ v0.11
7. Public API freeze review completed. ✅ v0.18
8. Showcase/workbench example exercises all major surfaces. ✅ v0.12
9. Binary-size and compile-time trends monitored (≥2 data points). ✅
   v0.37.0 — 9a v0.29.0, 9b on four ratio rows, the latter closed with
   its measured sensitivity stated (see `api-freeze-review.md`).
   (reopened v0.25.3 — see above and RFC-041 / RFC-043)
10. No hidden feature-combination failures. ✅ (CI gate)
11. Every snora control is reachable, operable and visibly focused from the
    keyboard. ✅ v0.55.0 (RFC-116; added 2026-11-04 by the owner's ruling)

We are explicitly **not** rushing to 1.0. Pre-1.0 SemVer is serving
snora well; minor versions can carry small breaking changes when
justified. A deprecated item is removed in the third minor after the one that
deprecated it, and its note names that version (0.57).

## Off the roadmap (deliberately not pursued)

These come up in discussion and are repeatedly declined. Listed
here so the answer is visible.

- **Form widgets** (`text_input` wrappers, validation primitives,
  `field` / `section`). iced's primitives do this; snora wrapping
  them adds layers without value. Form-heavy apps stay viable on
  snora — the AppLayout slots accept any iced element — but snora
  does not provide form shortcuts. (The five form controls the keyboard
  can reach are the exception, shipped in 0.65, because iced 0.14's cannot be.)
- **Data display widgets** (`data_table`, `chart`, `card_grid`).
  Out of snora's "framework" scope — these are UI library territory.
  Use iced canvas or a dedicated data-viz crate.
- **Decorative widgets** (`avatar`, `badge`). Trivial enough
  to write in a few lines; absorbing them into snora would expand
  the surface without commensurate value. (Chips are not on this list: they ship on the
  design path, `snora::design::chip`. *Corrected 2026-11-28, from the 0.67 audit.*)
- **A `snora-test` crate.** The
  [testing guide](docs/src/guides/testing.md) covers what `pub` fields
  on the vocabulary types already enable. A dedicated test-helper
  crate would freeze internal shapes into the public API.
- **Game-loop or real-time rendering support.** snora is
  retained-mode / event-driven. Real-time rendering belongs to iced
  canvas or a different framework.

If you have a use case that lands in one of the categories above
but you think snora *should* support it, open an issue with a
concrete scenario — these decisions are not absolute, just strongly
held defaults.

## How to influence this roadmap

- **Open an issue** describing your use case. Concrete app stories
  carry far more weight than abstract requests.
- **Send a PR** that demonstrates the design. Code is the most
  legible argument.
- **Reach out to the maintainer** at the email address in the
  workspace `Cargo.toml`.

The roadmap is updated alongside each release, typically in the
same PR that bumps the workspace version. Stale items are not a
sign of abandonment; they are a sign that something more pressing
arrived.
