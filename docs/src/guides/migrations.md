# Migrating between versions

Snora is in pre-1.0 SemVer: minor version bumps may carry small
breaking changes when justified. A deprecated item is removed in the
third minor after the one that deprecated it, and its note names that
version from the start. Each minor release since 0.39 ships a
focused migration guide describing exactly what to change and why
(`scripts/check-migration-guides.sh` enforces it from 0.39; some earlier
minors have none).

This page is the index — pick the guide that matches your jump.

## Jumping several minors: what changes your code

**From 0.40 to 0.79, these are the only releases whose guide can stop your code from compiling.**
The others change behaviour or appearance, or correct what the book said. Read every guide in
order, but expect code changes only here. (`snora-interaction` is for snora's own crates. If you depend on it directly, read
the guides of 0.71, 0.72, 0.74, 0.76 and 0.78 as well: each removes or closes something there.)

| Release | What breaks at compile time, if you use it |
|---|---|
| [0.40](migration-0.39-to-0.40.md) | your own `iced::advanced` calls, if you relied on `lucide-icons` enabling `advanced` |
| [0.42](migration-0.41-to-0.42.md) | `iced::widget::canvas` or `iced/tokio`, if your code relied on them arriving through `snora` |
| [0.45](migration-0.44-to-0.45.md) | `snora_design::{Emphasis, Size}` removed |
| [0.54](migration-0.53-to-0.54.md) | `default-features = false` on `snora`, `snora-widgets` or `snora-style` also turns off iced's defaults, if your own `iced` line does not keep them |
| [0.57](migration-0.56-to-0.57.md) | `sweep_expired` and `ToastLifetime::DEFAULT` removed; `snora-control` renamed `snora-interaction` |
| [0.59](migration-0.58-to-0.59.md) | `on_toast_hover`, `ToastHover`, `Holds::hover` removed |
| [0.60](migration-0.59-to-0.60.md) | `keyboard::dismiss_on_escape` removed |
| [0.63](migration-0.62-to-0.63.md) | `row_dir` and `row_dir_three` return a `LogicalRow`: code that names `Row` or calls `wrap`, `clip` or `extend` on it |
| [0.64](migration-0.63-to-0.64.md) | `next_zone`, `FocusZone`, `ZonePresence` removed; eight widget functions take a required `direction`; `Shortcuts::routes()` takes no argument |
| [0.67](migration-0.66-to-0.67.md) | `Icon` is `#[non_exhaustive]`: a `match` on it without a `_` arm |
| [0.70](migration-0.69-to-0.70.md) | `design::button`'s variants and `chip::filter`, `chip::removable` return `Button`, `Chip`, `Removable`, not an `Element`: add `.into()` where you returned, stored or collected one |
| [0.73](migration-0.72-to-0.73.md) | `on_toast_attention`, `ToastAttention`, `snora::toast::subscription`, `Holds`, `Toast::with_created_at`, `Toast::is_expired` removed |
| [0.74](migration-0.73-to-0.74.md) | `design::button`'s four `_maybe` variants, `design::chip::filter`, `snora::control` and `snora::design::control` take a required last `direction` |
| [0.78](migration-0.77-to-0.78.md) | `MenuAction` has a third variant: a `match` without a wildcard; `FocusTokens::ring_color` and `FocusTokens::new` removed |
| [0.79](migration-0.78-to-0.79.md) | `AppLayout::context_menu`, `header_menu`, `dialog` and `sheet` take a second argument, and the four fields hold a pair; `on_close_modals`, `escape` and the type `Escape` removed |

**0.41 changes no code, but it changes behaviour you may rely on:** overlays contain the pointer,
so a flow that relied on a click passing through an overlay changes.

**These guides correct something the book told you,** and say what to re-check: **0.50** (the
test harness's renderer), **0.52** (a record statement about non-color status), **0.53** (a
published guarantee), **0.54** (the keyboard claims), **0.59** (the header's dropdown),
**0.62** and **0.63** (two audits of the book,
each with a *"Re-check if you acted on…"* table), **0.66** (the icons page: a toast's intent, the
Lucide font, an SVG icon's colors), **0.67** (the third audit of the book, with a *"Re-check if you acted on…"* table),
**0.68** (the coverage work, whose tests corrected the book: a *"Re-check if you acted on…"* table),
**0.69** (the examples and the book's recipes used a button no key could press, and three examples held no toast),
**0.71** (the rustdoc audit: `header_menu`'s page told you to set it while no menu is open, which covers the page),
**0.73** (what 0.74 changes for text inputs: snora's own, not iced's used directly),
and **0.74** (where a long word is cut, and the threat model's "no IPC").

## Per-version guides

Each guide below is a record of its own release: it says what was true then, and is not rewritten to match later releases. A correction to a guide is a note beneath its sentence.

- [0.78 → 0.79](migration-0.78-to-0.79.md) — **`context_menu` and `header_menu` take the message that closes the menu, and `dialog` and `sheet` say how they close.** A filled slot
  covers the page. `on_close_menus` is deprecated.
- [0.77 → 0.78](migration-0.77-to-0.78.md) — **an open menu or select asks to be closed: a `match` on `MenuAction` needs one more
  arm.** Tab goes round. A list's rows are as wide as the list. `FocusTokens::ring_color` and `FocusTokens::new` are removed.
- [0.76 → 0.77](migration-0.76-to-0.77.md) — Tab works with nothing to wire. **If you stack a layer of your own over `render`, wrap your
  view in `answer_tab`,** or Tab does not reach it. `traverse` is deprecated. Toasts grow with the text, scroll, and stand aside from the
  focused control.
- [0.75 → 0.76](migration-0.75-to-0.76.md) — **no code change.** What does not fit is no longer lost: dialogs, side bars and inline
  menus scroll; headers, breadcrumbs and notices continue on a further line; long names are shown whole. A control with no
  visible size can no longer be pressed: a row of your own that squeezes its controls should wrap.
- [0.74 → 0.75](migration-0.74-to-0.75.md) — **no code change, unless you set `FocusTokens::ring_color`**: the focus ring's color is
  `palette.focus`, checked at 4.5:1. A press shows on every control, as a ring inside its edge: screenshots of pressed controls
  change. A control that is disabled lets go of focus, and Tab carries on from it. Long bars are no longer slow.
- [0.73 → 0.74](migration-0.73-to-0.74.md) — **a required last `direction` argument** on the seven functions that can make
  a disabled button, filter chip or control. Disabled ones are drawn legibly with a slash, and every one with words is
  wider, enabled too: screenshots and tight layouts change. New: a text input of snora's own. Two corrections: where
  a long word is cut, and the threat model's "no IPC".
- [0.72 → 0.73](migration-0.72-to-0.73.md) — **a break only for code that still names the toast relay**, deprecated
  in 0.70 and removed. A disabled checkbox, toggle, radio group, select or slider is drawn legibly with a slash, not
  faded: screenshots change. A build that draws in software only is supported. A correction: iced's own text inputs
  are not changed in 0.74.
- [0.71 → 0.72](migration-0.71-to-0.72.md) — **no code change for an application.** New on request: `snora::list`,
  whose rows keep their own state through every change, and the `system-appearance` feature, which follows the person's
  color scheme and contrast setting. A bad number no longer panics snora's own controls. `snora_interaction::Keyed` is
  removed.
- [0.70 → 0.71](migration-0.70-to-0.71.md) — **no code change for an application.** A disabled radio group is legible;
  a focused slider or radio group keeps its keys at an end; a sheet grows with text above 16 px and scrolls what does
  not fit; a tab bar wraps; a Ctrl chord carries no text. New on request: text to 200 %, 44 px targets, and a radio
  option that cannot be chosen yet. Re-check `header_menu` if you set it with no menu open.
- [0.69 → 0.70](migration-0.69-to-0.70.md) — **one compile change:** `design::button`'s variants and the chips return a
  small type that takes an `.id(..)`; add `.into()` where you returned one as an `Element`. Focus stays on a control
  with an id that stays the same when rows arrive (without one, nothing is different, and a debug build warns). The
  toast stack keeps each toast's time and sends `on_dismiss` when it runs out: `Holds::sweep` and `Holds::attend` do
  nothing now; they, the subscription and the attention relay are deprecated.
- [0.68 → 0.69](migration-0.68-to-0.69.md) — **no code change.** Focus moved without the pointer is scrolled into
  view; the soft presets and `Appearance` (`Tokens::presets()` lists eight); the high-contrast presets draw no shadow;
  snora's tick, chevron and × from its own font; a full toast stack shows the newest that fit; what to add if your
  application began as a copy of an example.
- [0.67 → 0.68](migration-0.67-to-0.68.md) — **no code change.** The focus ring sits 2 px off every control
  (`ring_offset` 4 or 5); a dropdown with no room below opens above; a select's chevron and a chip's × keep their
  width; the labelled side bar's inset, the radio options' and the icon-only rail's sizes; what to re-check after the
  coverage work.
- [0.66 → 0.67](migration-0.66-to-0.67.md) — **one compile-time break**: `Icon` is `#[non_exhaustive]`. Every toast
  and status notice carries a mark by shape (a toast is 360 px wide); `chip::tag`, a read-only tag; three more types
  nameable through `snora`; a form control's label no longer cut; what to re-check after the third audit.
- [0.65 → 0.66](migration-0.65-to-0.66.md) — **nothing breaks at compile time**: `keeps_focus(id)`
  for a disclosure, a radio group in a row, snora's own marks fixed under `lucide-icons` (and
  changed in shape where the font is loaded), focus no longer landing on a control nobody pressed.
- [0.64 → 0.65](migration-0.64-to-0.65.md) — **additions only**: a checkbox, a toggle, a radio
  group, a select and a slider the keyboard can reach (iced 0.14's cannot).
- [0.63 → 0.64](migration-0.63-to-0.64.md) — **breaking, on purpose**: the F6 types removed
  (`next_zone`, `FocusZone`, `ZonePresence`); eight widget functions take a required
  `direction`, and they, the context menu and snora's own text mirror under RTL;
  `Shortcuts::routes()` takes no argument.
- [0.62 → 0.63](migration-0.62-to-0.63.md) — **one compile-time break**: `row_dir` returns a
  `LogicalRow`. Right-to-left mirrored for real (the header, Tab order, focus across a flip);
  every word and non-text element snora draws measured as drawn; what to re-check where the
  second audit corrected the book.
- [0.61 → 0.62](migration-0.61-to-0.62.md) — **nothing breaks at compile time**: a right-hand
  sheet's width, F6 after a click, a notice's action color, 17 state colors,
  `Palette::text_contrast`, and `Ctrl+Enter` reaching your application.
- [0.60 → 0.61](migration-0.60-to-0.61.md) — **nothing breaks**: F6 moves focus between
  zones (`keyboard::focus_zone`), and `next_zone`, `FocusZone` and `ZonePresence` are
  deprecated; a snora control takes `.id()`, so a dialog can choose where focus starts.
- [0.59 → 0.60](migration-0.59-to-0.60.md) — **one breaking change**:
  `dismiss_on_escape` removed (deprecated since 0.57). ↓ ↑ Home End inside snora's
  menus; a covered page gets no pointer, and a wheel over a dialog's dim no longer
  closes it.
- [0.58 → 0.59](migration-0.58-to-0.59.md) — **one breaking change**: the 0.56
  toast-hover items removed (`on_toast_hover`, `ToastHover`, `Holds::hover`).
  `app_header`'s dropdown fixed: its items press, by pointer and keyboard, and it
  floats over the page; the empty `Space` in `header_menu` is no longer needed.
- [0.57 → 0.58](migration-0.57-to-0.58.md) — **additive, nothing breaks**: your
  own content as a keyboard-reachable control (`snora::control`,
  `snora::design::control`), with iced `button`'s builder.
- [0.56 → 0.57](migration-0.56-to-0.57.md) — **one breaking change**:
  `sweep_expired` and `ToastLifetime::DEFAULT` removed (deprecated since 0.54).
  Opt-in keyboard shortcuts (`AppLayout::shortcuts`); an Escape message per overlay
  (`AppLayout::escape`), with `dismiss_on_escape` deprecated; `snora-control` renamed
  `snora-interaction`.
- [0.55 → 0.56](migration-0.55-to-0.56.md) — **behaviour fixes, three
  deprecations**: a click presses and no longer focuses (0.55.0's ring after a
  click is gone); a held key presses once; focus after a removal moves to the
  nearest neighbour; a toast waits while the keyboard is on its ×
  (`on_toast_attention`, superseding `on_toast_hover`).
- [0.54 → 0.55](migration-0.54-to-0.55.md) — **behaviour changes, nothing removed**:
  every snora control is reachable from the keyboard once the application routes
  Tab (from 0.77 `render` does it); overlays block the keyboard as they block the
  pointer, and close on Escape; targets and icons grow with the text;
  `design::button::link`. No deprecations.
- [0.53 → 0.54](migration-0.53-to-0.54.md) — **behaviour changes, nothing removed**:
  toasts last as long as they take to read and errors stay until dismissed; the
  sidebar names its items on the rail; `iced-default` lets an application choose
  iced's features; two AAA presets. Two deprecations (`sweep_expired`,
  `ToastLifetime::DEFAULT`). **Corrects the book's keyboard claims**: read §6.
- [0.52 → 0.53](migration-0.52-to-0.53.md) — **no API change; appearance
  changes on the default path**: the modal dim on dark themes, underlined
  ancestor breadcrumbs, and toast text on six non-stock themes. **Corrects a
  published guarantee** ("unchanged from v0.25"): read §4.
- [0.51 → 0.52](migration-0.51-to-0.52.md) — **no breaking API change;
  appearance changes on the default path.** Labels follow the host's text size,
  long unbroken text wraps instead of being cut off, and disabled chips dim.
  **Narrows one published accessibility claim**: read §5.
- [0.50 → 0.51](migration-0.50-to-0.51.md) — **no breaking API change;
  rendered appearance changes** (tab bar edges, sidebar tooltip body, toast close
  target, lucide close glyphs). **Fixes accessibility defects a conformance record
  may cite**, one of them renderer-dependent: read §4.
- [0.49 → 0.50](migration-0.49-to-0.50.md) — **no API change, but a
  rendered-appearance change on the default path.** Sidebar buttons now
  render 48 × 48 (were 32 × 48) with a centred icon; rail width is unchanged,
  so nothing else moves. **Visual baselines that include a sidebar are
  invalidated.** Also: `iced_test` is not CPU-only, and a crash fix for
  simulator tests.
- [0.48 → 0.49](migration-0.48-to-0.49.md) — **not breaking, but read it.**
  Our advisory gate was blind to `unsound` advisories for two releases and
  hid three; two are fixed here, one is accepted and named in the threat
  model. **Contains one thing to check in your own `cargo-deny` config.**
  Found externally, by a non-consumer.
- [0.47 → 0.48](migration-0.47-to-0.48.md) — **not breaking; no code in
  the release at all.** The non-color cue decision is final rather than
  deferred — supply your own channel, nothing is coming to plan around.
  The 1.0 register was swept and the roadmap now states that its critical
  path is mostly external.
- [0.46 → 0.47](migration-0.46-to-0.47.md) — **not breaking; no code,
  appearance, API, or MSRV change.** `#![forbid(unsafe_code)]` now
  enforced in all five crates, and dependency advisory scanning adopted —
  including what its first run found: two vulnerabilities fixed (no
  consumer exposure), three unmaintained-crate advisories accepted and
  named. The release to re-read if you keep an assurance record.
- [0.45 → 0.46](migration-0.45-to-0.46.md) — **not breaking; no code,
  appearance, or API change.** The eight overlay laws now name the tests
  that guard them. Four published doc links repointed off a dead domain.
- [0.44 → 0.45](migration-0.44-to-0.45.md) — **breaking, but narrow:**
  `snora_design::{Emphasis, Size}` removed — read by nothing for 24
  minors, confirmed by all six adopting teams rather than assumed.
  Pays RFC-036's covenant reopening cost explicitly (D-3/D-4 reset).
  `cargo build` names the type directly if you are affected; almost
  nobody is.
- [0.43 → 0.44](migration-0.43-to-0.44.md) — **not breaking; no code,
  appearance, or API change.** Tests and register corrections. Repeats
  0.43's statement of what snora's prefabs do and do not distinguish.
- [0.42 → 0.43](migration-0.42-to-0.43.md) — **not breaking; no code,
  appearance, or API change.** Carries the positive statement of what
  snora's prefab toasts and notices do and do not distinguish: color
  alone, with the non-color channel supplied by your call site.
- [0.41 → 0.42](migration-0.41-to-0.42.md) — **rendered appearance
  change on the default path.** The engine's `Warning` and `Info` toast
  colors were under WCAG AA (`Info` found only by measuring all five
  intents, not one the audit named); the dismiss `×` no longer dims at
  rest / brightens on hover. Reference images of any toast are
  invalidated.
- [0.40 → 0.41](migration-0.40-to-0.41.md) — **breaking: a real bug
  fixed.** Overlays did not contain pointer input — a click inside a
  dialog dismissed it, a modal with no close sink blocked nothing, and
  clicking a toast pressed the widget beneath it. All four fixed; no
  configuration flag restores the old (buggy) behavior.
- [0.39 → 0.40](migration-0.39-to-0.40.md) — **possibly breaking, for a
  narrow case.** `lucide-icons` no longer transitively enables iced's
  `advanced` feature (or pulls in `iced`/`winit` at all in `snora-core`);
  an application relying on that transitive edge for its own
  `iced::advanced::` calls needs to enable `advanced` itself, one line.
  Fixes a docs.rs build failure on `snora-core`.
- [0.38 → 0.39](migration-0.38-to-0.39.md) — **nothing required.**
  `snora::focus` re-exports the zone-navigation vocabulary, so F6 users can drop
  a direct `snora-core` dependency; and our explanation of what makes the dialog
  card visible against the modal dim was wrong and is corrected. No value, no
  rendered output, no API removed.
- **0.37 → 0.38: no guide.** Not written, by the owner's ruling (RFC-079).
- [0.36 → 0.37](migration-0.36-to-0.37.md) — the `design`-path modal dim's
  alpha repaired for WCAG 2.1 SC 1.4.11 (was 2.85:1 in `light`, now
  >= 3.0:1 in all four presets) — an accessibility fix, not a restyle;
  the unstyled/engine path unaffected.
- [0.35 → 0.36](migration-0.35-to-0.36.md) — `chip::removable`'s dismiss
  button gained a fixed minimum width — a WCAG 2.5.8 pointer-target-size
  repair (measured 15.0px wide against the shipped font, now ~24.8px
  square); an appearance change, not an API change.
- **0.34 → 0.35: no guide.** Not written, by the owner's ruling (RFC-079).
- [0.33 → 0.34](migration-0.33-to-0.34.md) — `light`/`dark`'s `border` color
  repaired for WCAG 2.1 SC 1.4.11 (was 1.19-1.43:1 against surfaces, now
  >= 3.0:1) — an accessibility fix, not a restyle; `high_contrast_*`
  unaffected.
- [0.32 → 0.33](migration-0.32-to-0.33.md) — `snora_widgets::design::{style,
  theme}` removed; use `snora_style::*` directly, or
  `snora::design::style::*`/`snora::design::theme` (unaffected — the
  documented consumer route already pointed at `snora-style`).
- **0.31 → 0.32, 0.30 → 0.31 and 0.29 → 0.30: no guide.** One adopting
  team crossed them (0.25 → 0.39, August 2026). Not written, by the
  owner's ruling (RFC-079).
- [0.28 → 0.29](migration-0.28-to-0.29.md) — `snora-dialog-card` was
  attached to the wrong element since v0.27.0; re-pointed to the actual
  card, with a new `snora-dialog` identifier for the centring container
  it used to name.
- [0.27 → 0.28](migration-0.27-to-0.28.md) — layout width exposure
  (`responsive_render`) and stable identifiers on snora-rendered surfaces.
  Both additive; identifier names become a compatibility surface.
- [0.26 → 0.27](migration-0.26-to-0.27.md) — appearance milestone
  completed: dialog card, derived modal dim, token-derived chrome
  geometry. Opt-in **per call site**, not per feature flag.
- [0.25 → 0.26](migration-0.25-to-0.26.md) — `snora::design::theme`
  emits an `iced::Theme` from Snora Design tokens, so stock iced widgets
  follow your palette; DEC-02 amended to permit theme *emission*.
- [0.24 → 0.25](migration-0.24-to-0.25.md) — measurement methodology and
  documentation cleanup (size-probe crates; build-cost clean fix).
- [0.23 → 0.24](migration-0.23-to-0.24.md) — architect-review cleanup;
  **one breaking change** (chip selected state).
- [0.22 → 0.23](migration-0.22-to-0.23.md) — recipes and governance. No
  code changes.
- [0.21 → 0.22](migration-0.21-to-0.22.md) — code-quality and
  documentation audit. No breaking changes.
- [0.20 → 0.21](migration-0.20-to-0.21.md) — notice, chip and progress
  primitives added to Snora Design.
- [0.19 → 0.20](migration-0.19-to-0.20.md) — Snora Design activation;
  `snora-design` published.
- [0.18 → 0.19](migration-0.18-to-0.19.md) — Snora Design foundation
  (opt-in `design` feature). Additive.
- [0.10 → 0.11](migration-0.10-to-0.11.md) — `AppLayout` is now
  `#[non_exhaustive]` (builder path is the stable construction contract);
  toast ordering fix (newest toast now correctly closest to the anchor
  edge).
- [0.6 → 0.7](migration-0.6-to-0.7.md) — removal of the deprecated 0.6
  sheet aliases (`BottomSheet`, `SheetHeight`,
  `AppLayout::bottom_sheet`); two new navigation widgets (`Tab`,
  `Crumb`).
- [0.5 → 0.6](migration-0.5-to-0.6.md) — `BottomSheet` generalized to
  `Sheet` with four anchor edges; workspace split into three crates
  (`snora-core` / `snora-widgets` / `snora`).
- [0.4 → 0.5](migration-0.4-to-0.5.md) — `ToastPosition` introduced and
  defaulted to `TopEnd`; long-form documentation tree established.
- **0.1 → 0.4, 0.7 → 0.10 and 0.11 → 0.18: no guide.** Before the rule existed (RFC-079).

If you are jumping more than one minor — for example 0.5 directly to
0.7 — apply each guide in order. The deprecation pattern means doing
them in sequence is generally less work than skipping any single
intermediate.

## What stays stable

These hold across the pre-1.0 line and are not expected to break
until 1.0:

- The shape of `AppLayout::new(body).header(...).side_bar(...)` and
  the rest of its builder chain.
- The "skeleton + injected slots" model — every slot is an
  `iced::Element`; no trait to implement.
- Logical edges (`Edge::Start`, `Edge::End`,
  `LayoutDirection::Ltr` / `Rtl`) and their direction-dependent
  resolution.
- One close message for the modal overlays (`on_close_modals`).

The full pre-1.0 versioning policy is summarized at the top of
[CHANGELOG.md](https://github.com/nabbisen/snora/blob/main/CHANGELOG.md).

## Writing a migration guide

Copy [`migration-template.md`](migration-template.md) to
`migration-X.Y-to-X.Z.md`, fill in the sections the release needs, add a link to the
"Per-version guides" list above, and add the page to `docs/src/SUMMARY.md`.

The [versioning policy](../contributing/versioning-policy.md) defines
when a migration guide is required and what changelog label to use.
