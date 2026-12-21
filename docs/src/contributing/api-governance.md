# API governance — Snora Design

This page defines how Snora Design APIs move between states — from recipe to
stable primitive to deprecated to removed — and the governance process that
keeps the design system from becoming a broad component catalog.

---

## API states

Every Snora Design API is in one of these states. **Nothing in the code records which:** no public item is marked
experimental today (no `#[doc(alias = "experimental")]`, and no doc comment calling it experimental), so every public
design item is a stable primitive, a deprecated one, or gone. The state is this page's classification, not a marker a tool can read.

| State | Meaning |
|---|---|
| **Recipe** | A copy-paste doc pattern in `docs/src/design/recipes/`. Not a public API; no stability guarantee. |
| **Experimental helper** | A public function in `snora::design::*` marked `#[doc(alias = "experimental")]` or noted as experimental in its doc comment. Breaking changes allowed with a migration note. |
| **Stable primitive** | A public function in `snora::design::*` covered by snora's versioning policy (no breaking change without a minor bump + migration guide). |
| **Deprecated** | Marked `#[deprecated]` with a migration note that names the release removing it. Removed in the **third** minor after the one that deprecated it ([versioning policy](versioning-policy.md)). |
| **Removed** | Gone. The removal is in the CHANGELOG and any migration guide for the corresponding minor release. |

---

## Promotion criteria

A recipe or experimental helper may become a **stable primitive** only when
all of the following are true:

1. **Evidence of use.** Used in at least two real applications *or* one strong
   dogfood app plus one documented external request.
2. **App-agnostic boundary.** The behavior the helper encodes belongs in the
   framework, not in the calling application. Domain-specific behavior stays
   as a recipe.
3. **Accessibility review complete.** The five RFC-027 primitive questions are
   answered in the promotion PR:
   - What native iced primitive is used?
   - Is it keyboard reachable?
   - How is focus visible?
   - What semantic limitation remains?
   - What example demonstrates usage?
4. **High-contrast behavior documented.** The primitive's visual-fit checklist
   is complete for every built-in token preset (`Tokens::presets()`).
5. **API is small enough to maintain.** If adding the primitive requires more
   than ~100 lines of non-test, non-doc code, revisit the scope boundary.
6. **Reason a recipe cannot serve the need.** If a recipe with the nine-section
   format covers the use case adequately, prefer the recipe.

---

## Stable API review checklist

Complete this checklist in the PR that promotes an API to stable:

```text
[ ] Is the function/type name final and unambiguous?
[ ] Does the data model avoid encoding app-specific state?
[ ] Does `snora --no-default-features --features iced-default` still compile? (minimal path)
[ ] Does `snora --no-default-features --features widgets,iced-default` still compile?
    # `iced-default` (RFC-112): without it the build has no renderer
    # and no windowing, and winit refuses to compile on Linux.
[ ] Does adding this API require any new external dependencies?
[ ] Does the public API expose iced-specific types unnecessarily?
[ ] Are accessibility scope and limitations documented in the API docs?
[ ] Is there a migration note if this replaces a recipe or changes an
    experimental API?
[ ] Is there a reason this cannot remain a recipe or experimental helper?
[ ] Have the five RFC-027 primitive questions been answered?
[ ] Has the high-contrast visual-fit been verified in the workbench?
[ ] Is this covered by a test (contrast, compile-time, or render-semantics)?
```

---

## Deprecation policy

Snora is pre-1.0 on the design track: breaking changes may occur in minor
releases, but must be intentional, announced, and bridged where practical.

Recommended deprecation process:

1. Add `#[deprecated(since = "0.X.0", note = "Use Y instead. Removed in 0.(X+3).0.")]`.
2. Add a migration note in `CHANGELOG.md` (under *Deprecated*, with the removal release) and the relevant guide page.
3. Keep the deprecated item until the **third** minor after the one that deprecated it, as the
   [versioning policy](versioning-policy.md) rules (owner, 2026-11-08). Remove earlier only if the item is harmful
   to keep (e.g. incorrect accessibility behavior).
4. Remove it in that minor; record it in the release's CHANGELOG under *Removed*.

*(Corrected 2026-11-28, from the 0.67 audit: this said "one or two minor releases" and a "Removed APIs" section,
which contradicted the versioning policy. The four removals since the rule (0.57, 0.59, 0.60, 0.64) each came
exactly three minors after their deprecation.)* Since then, each also three minors on:
`snora_interaction::Keyed` (0.72), the toast relay (0.73) and `snora_interaction::Control::on_key` (0.74).

Do not deprecate an API that has no stable replacement yet. Mark it
experimental instead and keep it until the replacement is ready.

---

## Release review section

A design API change is recorded under the CHANGELOG's own headings: *Added* (a new primitive, helper or style-bridge
function), *Changed*, *Deprecated* (with the release that removes it) and *Removed* (with the release that
deprecated it). `scripts/check-changelog.sh` allows those four, *Fixed* and *Security*, from 0.53.0 (RFC-107).

*(Corrected 2026-11-28, from the 0.67 audit: this required a `### Design API changes` block in every design-track
minor. It was written once, in 0.23.0, and the changelog check has refused any other heading since 0.53.0.)*

---

## Future 1.0 design-system gates

The design-system track has its own 1.0 gates, separate from snora core's
eleven 1.0 gates (`api-freeze-review.md`; gate 11, the keyboard, was added on 2026-11-04). Before declaring Snora Design APIs stable at a 1.0 level:

| Gate | Condition |
|---|---|
| D-1 | One iced major upgrade survived with the design feature enabled |
| D-2 | Minimal path clean (`--no-default-features`) after iced upgrade |
| D-3 | Token model stable for two consecutive minor releases without vocabulary churn |
| D-4 | Style bridge stable for two consecutive minor releases |
| D-5 | At least one real application in serious production use of the design tokens |
| D-6 | Promotion process used at least once (recipe → primitive) with evidence |
| D-7 | No broad component catalog creep (scope review complete) |
| D-8 | `snora-design` published (`publish = false` flipped; binary-size/build-cost measured) |

Gates D-1 and D-2 are coupled to snora core's Gate 1 (iced major upgrade).
Gates D-3 and D-4 can only be satisfied after the v0.20 release and at least
two subsequent minors. Gate D-5 couples to snora core's Gate 3.

These gates are tracked separately from `api-freeze-review.md`, which
covers the core snora 1.0 gates.

---

## Additive-only covenant (design surface)

D-3 and D-4 closed at v0.25 on a freeze review spanning six consecutive
minors (v0.20 → v0.25; see RFC-036). Closing a stability gate immediately
before a milestone that extends the surface it covers would hollow the gate
out, so this covenant binds what may be done to the frozen surface *next*.
It does not freeze the surface against all future change — it defines
which changes remain permitted without reopening the gate.

### The frozen surface

Anything not covered below is outside the covenant and not constrained by
it.

**Token surface** — **all public items of `snora-design`**, as its rustdoc lists them and a test pins them
(`crates/snora-design/src/tests/book_figures.rs`, P11: removing, renaming or retyping one fails CI). That sentence
defines the surface completely, as the style bridge's sentence below does. *(Changed 2026-12-19, by the owner's ruling
S-24: this section kept a hand-written list, which went stale three times, at the 0.63 and 0.67 audits and at RFC-152's
(it named nothing made public since 0.69). The list is gone, and the three rules it carried stay:)*

- **A new `Palette` color role reopens D-3 and D-4**, though `Palette` is `#[non_exhaustive]` (the rule below).
- **`Emphasis` and `Size` were part of this surface and were removed at 0.45.0** (RFC-095): read by nothing for 24
  minors, confirmed by all six adopting teams. Removal is itself the forbidden change the reopening obligation below
  exists for; see `api-freeze-review.md`'s D-3/D-4 rows for the reset this triggered.
- **The `surfaces` module** (`DIM_ALPHA`, `modal_dim`, RFC-065) is the home of every composited surface (below).

**Style-bridge surface** — all public functions of `snora_style`
(RFC-055; formerly `snora_widgets::design::style`, removed in RFC-056):
the `color`, `button`, `chip` (0.62), `container`, `form` (0.65), `progress`, `tab` (0.63), `text`, and
`theme` modules, nine in all. *(Corrected 2026-11-28, from the 0.67 audit: `form` was missing.)* See the crate's own rustdoc for the current function list —
that sentence defines the surface completely; a hand-listed
enumeration adds no governance and can only go stale, which it has
twice (RFC-075: missing the `text::*_line_height` helpers shipped in
RFC-068, and `theme::theme`, missing since RFC-055).

**Not frozen.** The design **primitives** — the `button`, `card`, `notice`,
`chip`, `progress` and `form` helper modules and the `widget` module of `snora-widgets`' design layer — are
deliberately excluded from the
frozen surface. They remain governed by the promotion lifecycle above
(Recipe → Experimental helper → Stable primitive → Deprecated → Removed),
which is a different and more permissive regime than this covenant.

### Permitted without reopening the gate

- Adding new items to `snora-design` (new token types, new fields on
  `#[non_exhaustive]` types **other than a `Palette` color role**, new presets, new contrast helpers).
- Adding new functions to the style bridge.
- Adding new modules, entry points, and primitives elsewhere in the design
  layer.
- Changing values *inside* a preset **only** where a contrast test proves
  the change fixes an accessibility defect, recorded as **Fixed** in the
  CHANGELOG.

**Contrast thresholds are floors, and that is a commitment, not
currently-true trivia (RFC-072).** Every contrast assertion snora ships
is `>=` — a role's ratio against its declared surfaces is guaranteed to
be *at least* its threshold. **No maximum is guaranteed, now or
later.** The bullet above is the reason: the only preset value change
this covenant permits is one a contrast test proves fixes a defect —
raising a ratio that was failing — so the only direction a value can
move under this covenant is up. **We will not commit to keeping any
snora color insufficiently contrasty**, because a design system that
promises accessibility repairs cannot also promise a ceiling those
repairs might cross.

**The practical consequence: do not assert that a snora color stays
below a threshold.** A repair can raise a ratio you were relying on
staying low, at any time. What it carries when it does: **at minimum, a
CHANGELOG entry under Fixed** — every permitted preset-value change
requires one, per the bullet above — **and where the change is
visible, an explicit appearance-change statement and a migration
guide**, as 0.34.0's `border` repair carried — its CHANGELOG entry
states plainly *"**This is an appearance change**, not a silent fix"*
(`changelog/0.3x.md`), and [the paired migration
guide](../guides/migration-0.33-to-0.34.md) names the affected
rendering regions and tells readers what to re-check. 0.62.0's repair of 17 hovered and pressed colors is the
second precedent (its lead says "Appearance: changed", and the 0.61 → 0.62 guide says what to re-check). That is
the bar future repairs are held to, not a best-effort courtesy. *(Corrected 2026-11-28, from the 0.67 audit: this
cited `CHANGELOG.md` and called 0.34.0 the only precedent.)* None of that makes it
a breaking change by this covenant's own definition, because nothing
frozen changed shape or meaning — but it is not a silent one either. If
a decision in your own application depends on a color being illegible
against something, assert that against **your own** color, which you
control, not against ours.

**And the limit of this guarantee, stated as plainly as the guarantee
itself: a repair is judged only on the pair that was failing, and
preserves nothing else.** Changing `border`, for instance, moves its
contrast against `background`, `surface`, and `surface_raised`
simultaneously — the repair is correct if the failing pair now clears
its floor; nothing about the covenant commits to any other pair's
ratio staying where it was, moving by a bounded amount, or moving in a
particular direction. The floor is the promise. No other ratio is.

**Adding a `Palette` role requires declaring where it renders, and the
compiler enforces it (RFC-063).** `Palette::usages`
(`crates/snora-design/src/palette.rs`) destructures `Palette`
exhaustively and declares each role's intended surfaces and threshold
class; `mandatory_pairs` in `tests.rs` is derived from that declaration,
not maintained as a separate list. A role added to `Palette` without a
matching entry in `usages` fails to compile (`E0027: pattern does not
mention field ...`) — this is what closed the class of defect RFC-058
found twice (`border`, `text_muted`: values existed, contrast was never
asserted, because nothing forced anyone to add them to the old
hand-written pair list). The declaration is public
(`Palette::usages` returns each role's `RoleUsage`), but the compiler enforcement is inside `snora-design`: it is
about *measuring* a new role, not about permission to add one. **Permission is
the rule below: a new color role is not a breaking change (`Palette` is `#[non_exhaustive]`), but it reopens D-3
and D-4.** *(Corrected 2026-11-28, from the 0.67 audit: the page said a new field on a `#[non_exhaustive]` type was
permitted, that role additions were "otherwise unconstrained", and that adding a role was forbidden without
reopening. The record kept the last: the role count has been 18 since 0.25.)*

**The enforcement is crate-local by construction, and consumers do not need it.** `#[non_exhaustive]` permits exhaustive destructuring only *inside* the crate that defines the type. From a consuming crate the compiler requires `..` in the pattern (`E0638: `..` required with struct marked as non-exhaustive`) — and `..` is exactly what defeats the mechanism. A downstream team hit this trying to copy the pattern onto snora's `Palette` and reported that `E0638` alone reads like a mistake rather than a boundary (orbok, 2026-08-18).

This is not a gap to close. A consumer maintaining a pair list over **snora's** roles is duplicating a check snora already runs, and [`design/stability.md`](../design/stability.md) states the token surface is contractually frozen. The mechanism *is* portable — to a consumer's **own** palette type, in their own crate, where the same `E0027` enforcement applies.

**Adding a composited or derived surface carries the same obligation,
beside the role rule above (RFC-065).** `Palette::usages` can only
declare where a *role* renders; it has no way to express a surface that
is not a `Palette` field at all — the modal dim, composited at render
time from `background`'s own darkness and an alpha constant, is such a
surface, and RFC-063's mechanism could not see it. RFC-065 measured it
at 2.85:1 in `light` against SC 1.4.11's 3:1, unmeasured for as long as
the surface existed. The rule this establishes: a new composited or
derived surface must be expressed as a pure function over `Tokens` in
`snora-design` — not reimplemented at the render site that consumes it
— and asserted in `snora-design`'s own test suite
(`crates/snora-design/src/surfaces.rs`, `crates/snora-design/src/tests.rs`),
the same one contrast suite the role rule keeps single. The role axis
and the surface axis are declared independently; a primitive can
violate either one without violating the other, so neither compiler
enforcement nor a written rule for one substitutes for the other.

### Forbidden without reopening the gate

- Removing, renaming, or retyping any item in the frozen surface.
- Changing the signature of any frozen style-bridge function.
- Adding, removing, renaming, or retyping a `Palette` role.
- Changing the *meaning* of an existing token (e.g. redefining what
  `Spacing::md` denotes) even where the type itself is untouched.

### Reopening obligation

If work requires a forbidden change, the implementing RFC must say so
explicitly and **reset D-3 and D-4 to open (⬜) in `api-freeze-review.md`
in the same change**. It must not proceed and rationalise afterward. The
gate's value is entirely in its being expensive to reverse — quietly
absorbing a forbidden change without reopening the gate defeats the point
of having recorded the freeze review at all.

---

## Scope boundary

Snora Design is **not** a generic UI component library. The scope boundary
from RFC-020 is permanent:

- Helpers ship only if they are **layout-direction-aware** and
  **semantics-light** (they do not encode app logic).
- Form validation and form layout, data grids, charts, routing, workflow engines, and
  domain-specific cards are outside scope. **The five form controls the keyboard can reach** (checkbox, toggle,
  radio group, select, slider) **are in scope and shipped in 0.65** (RFC-134), because iced 0.14's cannot be
  reached by the keyboard. **The text input** is in scope from 0.74 (RFC-151), because iced's cannot draw a legible
  edge, hint and disabled value. The rule for any other: snora draws its own only where iced's cannot meet snora's
  rules. *(Corrected 2026-11-28, from the 0.67 audit: this said forms were outside scope
  forever.)*
- When in doubt, write a recipe first.

See [Feedback and scope](feedback-and-scope.md) for the full reasoning.

## Record

What happened, kept as it was written. The rules above are the current ones.

### What the covenant has actually delivered (knotra, 0.25 → 0.38)

### What the covenant has actually delivered (knotra, 0.25 → 0.38)

**One consumer has now crossed thirteen minors with no source change required by
the upgrade itself** — from 0.25 to 0.38, features unchanged, clean build on the
first attempt (knotra, reported 2026-08-21). *(Versions written as bare numbers
here on purpose: a `snora = "…"` form in prose reads as a live dependency
snippet to `scripts/check-version-snippets.sh`, and a check that cries wolf on
narrative text is a check people stop running.)*

Five claims we made to them ahead of the bump were each verified on arrival and
**all five held**: nothing removed or renamed across 0.25→0.32 or 0.30→0.33; the
0.28→0.29 `snora-dialog-card` rename not reaching them; `snora-widgets`' sixteen
removed items not reaching them; MSRV 1.88.

The source edits their upgrade did carry were **the two they went in for** — the
border figures 0.34.0's repair moved, and adding `text_muted` to their AA suite
after we withdrew its invented exemption. Both are accessibility repairs the
covenant explicitly permits and requires be recorded as **Fixed**, not surface
changes.

**Worth stating because the covenant's cost is visible and its benefit is not.**
Every gate it holds shut, every enumeration it forbids, every "reopen D-3/D-4"
it demands, is paid in the moment. This is the first end-to-end evidence of what
was bought: a thirteen-minor jump that cost its consumer nothing structural.
