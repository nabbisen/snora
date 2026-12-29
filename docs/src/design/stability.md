# Stability

If you are deciding whether to adopt `snora-design`'s token surface, this
page answers the question directly: **does it churn?**

**No.** The token surface is under an additive-only covenant: nothing in it is removed, renamed or retyped unless we reopen two
recorded gates in the same change and say so. That has happened twice, and is
listed [below](#when-the-gates-were-reopened).

## What is frozen

The covenant is recorded in
[API governance § Additive-only covenant](../contributing/api-governance.md#additive-only-covenant-design-surface),
freezes two surfaces:

- **The token surface** — **every public item of `snora-design`** (its rustdoc lists them, and a test pins them),
  among them `Tokens` and its eight constructors (`light`,
  `dark`, `light_aaa`, `dark_aaa`, `high_contrast_light`,
  `high_contrast_dark`, `soft_light` and `soft_dark`) and `presets()`, `Palette` and its 18 role fields
  and `text_contrast`, `TextContrast`, `Color`, `Spacing`,
  `Typography`/`TextRole`, `Radius`, `FocusTokens`, `TargetTokens`,
  `Tone`/`Density`, the `surfaces` module (`DIM_ALPHA`, `modal_dim`), and — named
  individually — the `contrast` module's `relative_luminance`,
  `contrast_ratio`, `composite_over`.
- **The style-bridge surface** — every public function of `snora_style`
  (the `color`, `button`, `chip`, `container`, `form`, `progress`, `tab`, `text`, and
  `theme` modules) — see [API governance § Additive-only
  covenant](../contributing/api-governance.md#additive-only-covenant-design-surface)
  for the function list.

Removing, renaming, or retyping any item of either surface, or changing the
signature of any style-bridge function, is **forbidden** without reopening
gates D-3 and D-4 (`api-freeze-review.md`) in the same change, stated
explicitly. New items — new token fields on the `#[non_exhaustive]` types (but a new
`Palette` color role reopens the gates), new presets, new style-bridge
functions — can be added freely; that is what "additive-only" permits.

One narrow exception exists for preset **values** specifically, and it is
the only one that does not require reopening a gate: a value **inside** a
preset (a specific `Color`, not a type or field) may change where a
contrast test proves the change fixes an accessibility defect, recorded as
**Fixed** in the CHANGELOG. This is not a loophole in the freeze — it is
the mechanism that lets a defect like the one in
[0.33→0.34](../guides/migration-0.33-to-0.34.md) get fixed without
reopening the gates. See the governance page linked above for the full
rule and its forbidden alternatives.

## You do not need to re-check our contrast

Every `Palette` role declares which surfaces it renders on and at what
threshold, and the contrast pairs are *derived* from that declaration rather
than maintained beside it. A role cannot be added without answering the
question — the compiler refuses (`E0027`). So the roles you consume are
asserted by snora's own test suite, on every CI run of snora (not when you
build your application). **It covers the declared pairs.** Text a widget
draws in a color of its own is measured separately, on the drawn pixels:
every word snora draws, in every preset.

If you keep your own pair list over snora's roles, you are duplicating that
work. Your list only needs to cover **your own** roles and **your own**
surfaces.

**You can copy the mechanism** onto your own palette type, in your own crate. You cannot apply it to *snora's*
`Palette` from outside: `#[non_exhaustive]` permits exhaustive destructuring
only inside the defining crate, so the compiler will require `..`
(`E0638`), and `..` silently defeats the enforcement. That is a language
boundary, not a mistake on your side.

## What is not frozen

The design **primitives** — the `button`, `card`, `notice`, `chip`,
`progress` prefab widget helpers in `snora-widgets` — are **deliberately
excluded** from this covenant and run on a different, more permissive
lifecycle (Recipe → Experimental helper → Stable primitive → Deprecated →
Removed). If your integration depends on a primitive's exact behaviour or
signature, that guarantee does not extend as far as the token surface's
does. [API governance](../contributing/api-governance.md) describes the
stages; it does not record which stage each primitive is at, so do not assume
one is Stable.

## What this does not mean

**This is not a claim that upgrading is mechanically painless.** snora is
pre-1.0, and `0.33` → `0.34` is an incompatible bump to Cargo regardless of
what changed — SemVer arithmetic does not know about this covenant and
this page does not override it. What the covenant answers is narrower and,
for most adopters, the more important question: whether the token
**surface** — the types and functions your code calls — will still be
there, with the same shape, after an upgrade. It is contractually forbidden
to remove or reshape it except by the reopening path above, or by the accessibility exception, which covers preset values. That
is not the same guarantee as "your code compiles unchanged against every
future minor" — always read the per-version
[migration guide](../guides/migrations.md) — but it does mean the surface
itself is not a moving target while you decide whether to depend on it.

## When the gates were reopened

| Release | What was removed | Gates |
|---|---|---|
| 0.45 | `Emphasis` and `Size`, two enums nothing read | earned again at 0.47 |
| 0.75 | `FocusTokens::ring_color` stopped being drawn (the ring is drawn in `palette.focus`), and was removed with `FocusTokens::new` in 0.78 | **open now;** earned again at 0.80 at the earliest |

**While the gates are open the covenant still holds** for everything else in the surface. What is open is our record that two
releases in a row have kept it. See the migration guides [0.44 → 0.45](../guides/migration-0.44-to-0.45.md) and
[0.77 → 0.78](../guides/migration-0.77-to-0.78.md), and [Public API freeze review](../contributing/api-freeze-review.md).
