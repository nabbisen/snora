# Feedback and scope

This page explains how Snora evaluates feature requests and downstream
feedback, and how that evidence feeds into 1.0 readiness.

## What Snora's framework layer covers

Snora's value is in these areas:

- **Skeleton layout** — header, sidebar, body, footer, and their
  `LayoutDirection`-aware composition.
- **Overlay stacking** — deterministic z-stack (menus, modal dim, dialog,
  sheet, toasts), close sinks, and graceful degradation.
- **Close behavior** — `on_close_menus`, `on_close_modals`, and
  `AppLayout::escape`.
- **Layout direction (ABDD)** — logical `Edge::Start`/`End`, `LayoutDirection`,
  and automatic mirroring for sidebars, sheets, and toast anchors.
- **Operational quality** — toast lifecycle helpers, render-semantics
  guarantees, CI, and the binary-size / compile-time budgets.

## Feature-request triage

| Request type | Default response |
|---|---|
| Skeleton / overlay / direction issue | Open an RFC if signal is strong |
| Second toast variant (info, persistent ack) | Accepted when two apps need it |
| Tooltip vocabulary | Accepted when a second consumer type appears |
| Anchored popover | Accepted with a concrete consuming app |
| Form widgets / validation | Validation and form layout: out of scope. **Keyboard-reachable versions of a checkbox, toggle, radio group, select and slider: in scope, and shipped in 0.65.0** (RFC-134), because iced 0.14's cannot be reached by the keyboard |
| Table / chart / data-display | Out of scope — UI library territory |
| Decorative widgets (avatar, badge) | Out of scope — trivial inline |
| Chips | **In scope on the design path:** `snora::design::chip::{filter, removable, tag}` (RFC-032; `tag`, a read-only tag, RFC-141) |
| Snora-owned theming layer (state, cascade, registry) | Firm non-goal — use iced theming. Selectable appearances (the owner's 2026-11-27 ruling, built from 0.69) are values resolved to `Tokens`, not such a layer |
| Token-derived `iced::Theme` emission | Available under `design` — see `snora::design::theme` (RFC-038) |
| Translation / locale formatting beyond direction | Out of scope |
| `snora-test` public crate | Firm non-goal — `pub` fields + `iced_test` cover it |
| Game-loop / real-time rendering | Out of scope |
| Focus trap | **Tab is bounded to an open modal since 0.55** (RFC-119), built on `snora-interaction`'s `Inert`. The strict trap (a wrap with no empty press between the last control and the first) is not built |

## Real applications, and the 1.0 gates

Gate 3 of snora's 1.0 gates asks for "at least one third-party or production-grade app". **What those words mean,
and when 1.0 is declared, are the owner's judgment** (owner, 2026-11-12); `api-freeze-review.md` records the gates
and their evidence. This page does not define them.

*(Corrected 2026-11-28, from the 0.67 audit: this page defined a "third-party production app" with three
conditions, which is a definition the owner reserved.)*

If you are building a real application on snora, please use the
[downstream feedback](https://github.com/nabbisen/snora/issues/new?template=downstream-feedback.yml)
template to share your experience.

## How evidence affects the roadmap

A team's written requirements can be recorded in the
[consumer requirements register](consumer-requirements.md), with their status and evidence. Today it holds the six
tekstide stated on 2026-09-26; other teams' requests live in their correspondence and in the RFCs that acted on them.
*(Corrected 2026-11-28, from the 0.67 audit: this said every team's written requirements are recorded there.)*

Concrete app stories are the strongest signal for changing Snora's scope.
They carry more weight than:
- abstract feature requests ("what if Snora had X");
- popularity votes;
- comparisons to other frameworks.

If you want to influence the roadmap:
1. Open an issue with a concrete scenario.
2. Send a PR that demonstrates the design.
3. Share a downstream feedback record for your real app.

## The "Snora does not grow into a widget library" commitment

Snora is not a general widget library. What it ships, besides the layout engine:
- the chrome around `AppLayout` (header, sidebar, footer, menus, tab bar, breadcrumb);
- the five form controls the keyboard can reach, because iced 0.14's cannot be;
- and, on the opt-in design path, a small set of primitives (`button`, `card`, `chip`, `notice`, `progress`).

The non-goals in the table above are intentional.

**Before adding anything, ask:** does it serve the layout engine, the keyboard and direction guarantees, or the
design tokens? If it serves none, it belongs in the application.

*(Corrected 2026-11-28, from the 0.67 audit: this said every non-goal above is intentional while chips and form
controls ship, and gave as "the test" that an addition must need `AppLayout`, the z-stack or `LayoutDirection`,
which the design primitives do not. The restatement describes what ships. Narrowing it again is the owner's.)*
