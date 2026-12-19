# Roadmap

What snora's maintainers are building now, what is scheduled next, what is wanted but not scheduled, and how snora got
here. It is a plan, not a promise: order and scope can change with real use and feedback.

- **What shipped, in detail:** [CHANGELOG.md](CHANGELOG.md), and `changelog/` for earlier series.
- **Why a design is the way it is:** the RFCs in [`rfcs/`](rfcs/README.md), and
  [`design-decisions.md`](docs/src/contributing/design-decisions.md).
- **This page is restated at every release cut:** the release just cut leaves "Now" for one line in "History", and
  "Now" and "Next" are written again ([release process](docs/src/contributing/release-process.md)).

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

## Now: 0.74, a control's state can be read

Scoped by the owner on 2026-12-16, each part verified against the owner's philosophy.

**[RFC-151](rfcs/accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md)** (accepted 2026-12-15; the
route ruled 2026-12-15 and the look 2026-12-16): a button, chip or text input shows its state.
- **Unit 1a, buttons and chips** (the look's L-1, L-2 and L-5): **landed 2026-12-17.** A disabled button or chip is drawn
  by one rule: no fill, a muted label, and the slash beside its words. It keeps the boundary it had (a ghost has
  none), and a selected chip keeps a muted fill.
- **Unit 1b, snora's own text input:** it carries a 3:1 edge, an italic hint and a legible disabled value.
  - **Landed 2026-12-17.** It keeps the slash's room at its start, beside the words, as a button does (ruled 2026-12-16).
  - It moves the examples and book snippets that use iced's `text_input` to snora's, and the book recommends snora's
    alone. iced's own inputs stay iced's, named in the book.
  - Measured: the hint in an empty iced `text_input` reads 1.00 to 1.10:1 on every preset.
- **The press** (an inner ring, L-3) ships at the first cut after it is ready, and never holds 0.74.
- `Control::on_key` is removed, as announced (done).

**[RFC-152](rfcs/accepted/152-the-book-is-not-checked-as-a-whole-for-what-is-current.md)** (accepted 2026-12-16): the
whole book audited for what is current.
- Unit 0, an inventory of every page, read front to back: **done.** Its corrections and the structure the owner ruled on
  2026-12-16 (B-1 to B-8, R-1 to R-6) **landed 2026-12-16 and 2026-12-17.** What is left is at the cut: the sentences
  that become false then, and D-7's scope review.

**Four RFCs written during 0.74, in this order; none gates 0.74; built from 0.75:**
1. **The token groups** (carried from 0.73): **[RFC-153](rfcs/accepted/153-the-focus-color-is-checked-in-one-field-and-drawn-from-another.md),
   accepted 2026-12-18.** One field (`palette.focus`) and one floor (4.5:1); `ring_color` and `FocusTokens::new`
   deprecated in 0.75 and removed in 0.78; D-3 and D-4 reopen at 0.75 (re-earned at 0.80 at the earliest). Its unit
   can be built now and lands after the 0.74 tag.
   `Palette::check` measures `palette.focus`, but the ring is drawn from `focus.ring_color`, and kept only at 4.5:1, so
   a focus color an application sets can be approved and not drawn. No preset is affected (measured). `FocusTokens::new`
   goes with `ring_color`; `TargetTokens::new` and `Elevation::new` (the two `#[non_exhaustive]` groups) keep their
   recorded trigger, the first field added to either.
2. **iced's `tokio` feature: decided ([RFC-154](rfcs/accepted/154-snora-chooses-every-applications-executor.md),
   owner, 2026-12-19).** snora keeps `tokio` on purpose, and the install page and `Cargo.toml` say why. On iced's
   `thread-pool`, each panicking task kills a worker for good (measured in Unit 0), and `tokio` costs one crate and
   1.7 %. The quick start no longer names it. Choosing another executor is deferred, below. Nothing is announced.
3. **What the release relies on is tested** ([RFC-155](rfcs/accepted/155-what-a-release-relies-on-is-not-all-held-by-a-test.md),
   accepted 2026-12-19): coverage tranche 5 (188 rows, carried from 0.73) with the workbench's 18
   checklist items. Unit 0 maps each to a test that would fail. The builds close the gaps, including **a headless
   end-to-end flow of the workbench** that runs on every commit, which replaces the release checklist's hand check
   (the owner, 2026-12-16: nobody does a hand pass). The rows in RFC-151's and RFC-153's areas stay held until
   those are built.
4. **The first frame following the system** ([RFC-156](rfcs/proposed/156-an-applications-first-frame-may-not-follow-the-system.md),
   proposed 2026-12-19; stikk's letter, owner D-2). Our runs showed macOS answering 0.5 to 0.8 s after every start, but
   in a program that reads the system alone and starts AppKit itself. What an application's first frame shows on macOS
   and Windows is not measured, so Unit 0 measures it before any shape is chosen. It must need no extra call, and never
   make an application slow to start where the system has no answer.

**The cut waits for:** Unit 1a, Unit 1b, and RFC-152's corrections. The book and the CHANGELOG print that disabled
buttons, chips and text inputs change in 0.74, so 0.74 is not cut without them, and no partial cut is made without
the owner's word.

**The 0.74 letter** tells every team about snora's text input (ruled 2026-12-15), and about `tokio` if it is ruled by
the cut. Otherwise, letters go out only by the correspondence bar (the last to every team were at 0.69 and 0.72).

## Next

- **0.75:** the builds of the four RFCs above, as each is accepted, and the press if it missed 0.74.
- **0.76:** `snora-interaction`'s `ToastReport`, `ToastStack::report` and `Control::on_focus_change` are removed
  (deprecated in 0.73; only the relay used them).
- **0.77:** iced's `tokio` feature is removed, if 0.74 announces it.
- **A deprecated item is removed in the third minor after the one that deprecated it,** and its note names that
  version ([versioning policy](docs/src/contributing/versioning-policy.md)).

## Wanted, not scheduled

Each is built when its trigger happens, not before. **A deferral is recorded here when it is made,** with the trigger
that ends it; the release checklist reads this table at every cut. The list is public so that a trigger such as "an
adopter asks" can be reached: an adopter who cannot see what is wanted cannot ask for it.

| Wanted | Trigger |
|---|---|
| A caption role (about 12 px) and a monospace role in the typography tokens (apimokka, 2026-12-15, the first to raise it; not asked for) | a second team needs them |
| Type-ahead in menus, and arrow keys in the tab bar (RFC-116 L-10, L-11) | an adopter asks |
| A public way for an application to declare its structure to the focus rule: a container that stays when emptied, and controls that go together (RFC-120; owner, 2026-11-08) | an adopter asks |
| A name shown when the keyboard reaches an icon-only (`Tooltip`) rail item (RFC-116 L-5; owner, 2026-11-08) | not scheduled |
| F6 returning to the control last focused in a zone, rather than its first (RFC-126 Q-2) | an adopter asks |
| An id on snora's other prefab controls: tabs, sidebar items, the header's trigger, breadcrumb crumbs, a notice's buttons, menu items (RFC-127 Q-3). The `design::button` variants and the chips have one since 0.70, and a toast's close mark has one made from the toast's id. The rest are followed by name where they keep their place, and never warned about | an adopter asks |
| An id per notice, so a notice's buttons follow their notice (RFC-149 round 3) | a report shows rows arriving above a focused notice |
| A target floor on the engine path above `max(24, 1.5 × text)`, and a runtime text scale on the engine path. The design path's `targets.min` already raises every floor, and 200 % host text already gives 48 px targets (51.6 measured). iced 0.14 passes `layout` no theme and no page-wide value (re-examined 2026-12-08) | a second adopter asks, or iced gains a way to carry a page-wide value to a widget's layout |
| Caching a sheet's measured content (up to 3.2 ms a rebuild for 200 wrapping rows, measured in 0.71) | the bounded-work CI step fails, or an adopter reports a slow sheet |
| A cheaper `snora::list` (about 7 % more per frame at 10,000 controls, 0.14 ms, measured in 0.72) | an adopter reports frame cost with a list, or the bounded-work step fails |
| A CI check that fails when a removed name is used as live API in a current page of the book (RFC-152 B-8; its first pass found none: the 53 lines that name removed items all tell history) | the first time a removed name is found used as live API in a current page, by a release's doc check, an audit or a reader |
| Choosing an executor other than iced's `tokio`, such as `smol`: snora enables `tokio` on purpose, and so overrides another (RFC-154). The form is then a default-on feature an application can turn off, as `iced-default` is (RFC-112) | an application needs another executor |
| Mirroring a vertical scrollbar under right to left (a sheet's, a menu's, a select's list): iced 0.14 draws it on the right in either direction and offers no setting to move it ([Direction](docs/src/guides/direction.md)) | iced offers a way to place it |
| Drawing a focus task of an application's own that completes later, with no message in front of it: iced 0.14 asks for no redraw after an operation ([Keyboard](docs/src/guides/keyboard.md)) | iced asks for a redraw after an operation, or offers a way to |
| GitHub's "require SHA pinning" for Actions and "Immutable releases" on this repository (owner, 2026-11-28): each is one switch in the repository's settings, the owner's. Not needed now: one account has write access, CI's `check-action-pins.sh` refuses an unpinned action on every push (RFC-140), and crates.io keeps every published version | any one of: a second account gets write access; a release tag is moved or deleted, by anyone; a release starts attaching files to its GitHub release |
| Making the `design` feature default-on | an explicit size and build-cost review, then an RFC or a release decision: measurement alone does not flip a default |

## Toward 1.0

**Declaring 1.0 is the owner's judgment** (2026-11-12). The gates are its evidence, kept in the register,
[`api-freeze-review.md`](docs/src/contributing/api-freeze-review.md).

**Which gates are met, and which are open, is stated in the register only** (owner, 2026-12-16, RFC-152 B-7), so the
two never disagree.

**No open gate waits on a queue of snora-side work.** Each waits on something outside this project (an iced major
upgrade, an adopter reaching production, or a recipe's use by a consumer), or, where a change of snora's own reopened
it, on time: it is re-earned two minors after the last change, as the additive-only covenant says. So the honest
question is "what has to happen elsewhere, and when?", not "when will you finish?".

We are not rushing to 1.0. Pre-1.0 SemVer serves snora well: a minor version can carry a small breaking change when it
is justified, and the migration guide says what to do.

## Off the roadmap (deliberately not pursued)

These come up and are declined. Listed so that the answer is visible.

- **Form helpers in general:** validation primitives, `field` and `section` wrappers. iced's primitives do this, and
  snora wrapping them adds layers without value. The `AppLayout` slots accept any iced element.
  - **The exception, by one rule:** snora draws its own form control only where iced 0.14's cannot meet snora's
    rules. That is the five the keyboard can reach (0.65: checkbox, toggle, radio group, select, slider), and the
    text input in 0.74, whose edge, hint and disabled value iced's cannot draw legibly.
- **Data display widgets** (`data_table`, `chart`, `card_grid`): UI-library territory. Use iced's canvas or a
  dedicated data-viz crate.
- **Decorative widgets** (`avatar`, `badge`): a few lines to write, and absorbing them would grow the surface without
  value. Chips are not on this list: they ship on the design path, `snora::design::chip`.
- **A `snora-test` crate.** The [testing guide](docs/src/guides/testing.md) covers what the vocabulary types' `pub`
  fields already enable. A test-helper crate would freeze internal shapes into the public API.
- **Game-loop or real-time rendering.** snora is retained-mode and event-driven. Real-time rendering belongs to iced's
  canvas or another framework.
- **Elevation.** `Tokens` carries no shadow or elevation scale, and adding one is a frozen-surface change under
  RFC-036's covenant. Early scoping listed it, as an assumption about a vocabulary that does not exist.
- **Coverage tooling.** Checked against the project's real gaps: menu-plus-modal had every line covered, and
  coverage is blind to combinations; `--features design` alone was a feature-matrix gap. A coverage report would have
  shown neither. Recorded so that the reflex is not acted on without redoing this check.

If you have a use case in one of these categories and think snora *should* support it, open an issue with a concrete
scenario. These are strongly held defaults, not absolutes.

## History

One line per minor release, newest first, with its patch releases on the same line; a patch's date is given where it
differs from its minor's. The details are in the CHANGELOG of each series.

**What this page said at each release, up to 0.73.0,** is kept as written, with measurements and audit findings the
CHANGELOG does not repeat:
[ROADMAP.md at `11ad8ee`](https://github.com/nabbisen/snora/blob/11ad8eee00c09076468a4a7bced23edbba6df9c2/ROADMAP.md).
Where it and the CHANGELOG differ, the CHANGELOG holds.

**0.7x** ([CHANGELOG.md](CHANGELOG.md))
- **0.73** (2026-12-16) — a disabled checkbox, toggle, radio group, select or slider can be read, with a slash instead
  of a fade (RFC-150); the toast relay removed (RFC-148); a software-only build supported.
- **0.72** (2026-12-14) — following the system's color scheme and contrast, opt-in (RFC-144 step 3); `snora::list`,
  rows that keep their own state (RFC-149 part 2); `snora_interaction::Keyed` removed.
- **0.71** (2026-12-12) — larger text and larger targets on the design path (RFC-144 step 2); one radio option
  unavailable on its own (RFC-146); the public rustdoc audit's 49 corrections.
- **0.70** (2026-12-08) — the toast stack keeps each toast's time itself (RFC-148); focus follows a control whose id
  stays (RFC-149 part 1). One compile change: `.into()` after a design button or chip.

**0.6x** ([changelog/0.6x.md](changelog/0.6x.md))
- **0.69** (2026-12-07) — two soft presets and a way to choose (RFC-144 step 1); focus that moves without the pointer
  is scrolled into view (RFC-147); snora's marks from a font of its own (RFC-145).
- **0.68** (2026-12-03) — the coverage release: every keyboard, focus and overlay claim in the book has a test; six
  defects fixed; CI's fonts in the local gates.
- **0.67** (2026-11-30) — the third audit, of the pages an adopter relies on (950 claims, 125 corrected); a mark by
  shape on every toast and status notice (RFC-143); the release path's own supply chain (RFC-140); RFC-144 accepted.
- **0.66** (2026-11-27) — `keeps_focus(id)` (RFC-137); a radio group in a row (RFC-138); `lucide-icons` changes
  nothing snora draws itself (RFC-139). *Before it, on 2026-11-18, the book's code was made to compile or say why
  not (RFC-136), with no release.*
- **0.65** (2026-11-18) — a checkbox, toggle, radio group, select and slider the keyboard can reach (RFC-134).
- **0.64** (2026-11-17) — a breaking release so adopters migrate once: the F6 types removed; every widget with a
  reading order takes the direction (RFC-133).
- **0.63** (2026-11-16) — an audit of every visual guarantee in the book: contrast, surfaces, typography, direction
  and stability.
- **0.62** (2026-11-14) — an audit of every keyboard and overlay claim in the book (508 claims, 15 false).
- **0.61** (2026-11-12) — F6 moves focus between the frame's zones, and where focus starts.
- **0.60** (2026-11-11) — the keyboard inside a menu, and one meaning of "covered".

**0.5x** ([changelog/0.5x.md](changelog/0.5x.md))
- **0.59** (2026-11-10) — `app_header`'s dropdown fixed: it floats over the page, and the keyboard reaches its items
  (RFC-124).
- **0.58** (2026-11-09) — your own content as a keyboard-reachable control: `snora::control` (RFC-122).
- **0.57** (2026-11-08) — opt-in keyboard shortcuts for tabs, sidebar and breadcrumbs.
- **0.56** (2026-11-08) — the keyboard made predictable: a click presses and does not focus.
- **0.55** (2026-11-07) — every control snora draws reachable and pressable from the keyboard (RFC-116); 1.0 gate 11
  met.
- **0.54** (2026-11-07) — a toast stays as long as its text takes to read (RFC-113); Theme E, for older users.
- **0.53** (2026-10-20) — contrast read from the pixels each renderer drew (RFC-108); release history filed by series
  (RFC-107); a GitHub Release for each version.
- **0.52** (2026-09-29) — verbatim and bounded-work assertions (RFC-105); an open menu's dropdown asserted (RFC-103).
- **0.51** (2026-09-26) — tooltips on a notice's dismiss and a removable chip (RFC-100).
- **0.50** (2026-09-17) — the sidebar rail as wide as its buttons, with the icon centered.

**0.4x** ([changelog/0.4x.md](changelog/0.4x.md))
- **0.49** (2026-09-12) — the advisory gate made to see a whole class of advisories it had missed.
- **0.48** (2026-09-12) — the 1.0 register swept, and four gates moved.
- **0.47** (2026-09-12) — from the internal audit: `#![forbid(unsafe_code)]` in every crate, a threat model and an
  advisory gate (RFC-097).
- **0.46** (2026-09-06) — the eight overlay laws carry their own evidence (RFC-096).
- **0.45** (2026-09-06) — `Emphasis` and `Size` removed (RFC-095); D-3 and D-4 reset.
- **0.44** (2026-09-03) — four claims in the 1.0 register checked against the code; three were wrong (RFC-094).
- **0.43** (2026-09-02) — "no behaviour change" made a checked claim (RFC-092, RFC-093).
- **0.42** (2026-09-02) — toast contrast (RFC-086), the `iced` feature removed (RFC-088), and publishing moved into CI
  (RFC-090): the first release through `release.yaml`.
- **0.41** (2026-09-01) — both Criticals from the external audit: overlays contain pointer events (RFC-084), and the
  widget layer gains a contrast suite (RFC-085). **.1** (2026-09-02): CI coverage and a documentation sweep (RFC-087,
  RFC-089).
- **0.40** (2026-08-21) — one workspace line broke `snora-core`'s published docs and pulled in iced's `advanced`
  (RFC-083).

**0.3x** ([changelog/0.3x.md](changelog/0.3x.md))
- **0.39** (2026-08-20) — `cycle_zones`'s type nameable through the facade (RFC-076). **.1:** one rule for migration
  guides (RFC-079). **.2:** the 12 px text floor asserted (RFC-081), from tekstide. **.3** (2026-08-21): the floors
  cover every text role.
- **0.38** (2026-08-19) — line-height helpers (RFC-068), and the book stops claiming checks it did not have (RFC-069).
  **.1 to .3** (2026-08-20): pages, assertions and version snippets that had drifted (RFC-070 to RFC-074).
- **0.37** (2026-08-18) — the modal dim made a measured surface (RFC-065). **.1:** swept (RFC-066). **.2**
  (2026-08-19): release notes name the re-check when a claim is withdrawn (RFC-067).
- **0.36** (2026-08-18) — three accessibility gates given mechanisms (RFC-061). **.1:** every `ignore`-fenced doctest
  audited (RFC-064).
- **0.35** (2026-08-18) — frame-level keyboard navigation (RFC-060); a compile-time signal that is a signal (RFC-050).
- **0.34** (2026-08-18) — border and muted-text contrast repaired (RFC-058), from tekstide.
- **0.33** (2026-08-15) — `snora_widgets::design::{style, theme}` removed (RFC-056). **.1:** typography made
  discoverable (RFC-057).
- **0.32** (2026-08-15) — `snora-style`, a fifth crate (RFC-055).
- **0.31** (2026-08-15) — `snora::design::responsive_render` (RFC-053).
- **0.30** (2026-08-15) — `examples/responsive_body` (RFC-051).

**0.2x** ([changelog/0.2x.md](changelog/0.2x.md))
- **0.29** (2026-08-15) — `snora-dialog-card` names the card (RFC-049); 1.0 gate 9 split, and binary size met.
- **0.28** (2026-08-04) — `snora::responsive_render` (RFC-046), from the first downstream field report. **.1:** the
  dialog card's documentation corrected (RFC-048), from arama (2026-08-15).
- **0.27** (2026-08-04) — the appearance milestone complete: the dialog card and a modal dim from tokens (RFC-039).
  **.1:** snora's assistive-technology position stated (RFC-045).
- **0.26** (2026-08-03) — `snora::design::theme`: stock iced widgets follow snora's tokens (RFC-038).
- **0.25** (2026-06-20) — measurement fixed with size-probe crates. **.1:** `snora::design::contrast` re-exported.
  **.2** (2026-06-21): resolver 3. **.3** (2026-08-03): documentation accuracy (RFC-035), and gate 9 reopened: its
  rows had never been measured on a release tag (RFC-041).
- **0.24** (2026-06-20) — the architect review's cleanup, including the chip contrast fix.
- **0.23** (2026-06-20) — four recipes (RFC-033); governance closed (RFC-034).
- **0.22** (2026-06-20) — code quality and a documentation audit.
- **0.21** (2026-06-20) — notice, chip and progress (RFC-032).
- **0.20** (2026-06-20) — `snora-design` published (RFC-031).

**0.1x** ([changelog/0.1x.md](changelog/0.1x.md))
- **0.19** (2026-06-20) — the Snora Design System's foundation, opt-in (RFC-020 to RFC-030). **.1:** CI fixes.
- **0.18** (2026-06-10) — the contributing index; 1.0 gate 7 met. **.1 to .3** (to 2026-06-17): fixes to
  `Icon::Lucide`, a doc example, and a font re-export.
- **0.17** (2026-06-10) — `Icon: PartialEq`, RTL render-semantics tests; gate 2 met.
- **0.16** (2026-06-10) — the alternate engine boundary, the performance envelope, feedback templates.
- **0.15** (2026-06-10) — docs.rs metadata, the versioning policy, the starter example.
- **0.14** (2026-06-10) — `dismiss_on_escape`, the overlay accessibility boundary, the examples' acceptance matrix.
- **0.13** (2026-06-10) — the anchored popover study, the API freeze review tracker.
- **0.12** (2026-06-10) — render-semantics tests (RFC-011-D), the ABDD checklist, the workbench.
- **0.11** (2026-06-10) — the main CI, `AppLayout` `#[non_exhaustive]`, overlay semantics, the RFC directory.
- **0.10** (2026-06-10) — the binary-size budget.

**0.0x** ([changelog/0.0x.md](changelog/0.0x.md))
- **0.9** (2026-04-29) — doctests for `snora-core`'s vocabulary; the migration index.
- **0.8** (2026-04-29) — the documentation becomes an mdBook.
- **0.7** (2026-04-29) — the tab bar and the breadcrumb; the 0.6 sheet aliases removed.
- **0.1 to 0.6** (2026-04-11 to 2026-04-29) — the first releases, before the CHANGELOG began.

## How to influence this roadmap

- **Open an issue** describing your use case. Concrete app stories
  carry far more weight than abstract requests.
- **Send a PR** that demonstrates the design. Code is the most
  legible argument.
- **Reach out to the maintainer** at the email address in the
  workspace `Cargo.toml`.
