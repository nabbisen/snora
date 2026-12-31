# RFC-168 — A press cannot be told from a hover on three presets

**Status.** Accepted 2026-12-31 (owner): "Yes. Accepted." Proposed the same day (architect). Unit 1: `rfcs/handoffs/168-a-press-cannot-be-told-from-a-hover/unit1-handoff.md`.

**Raised.** By the architect's backlog (found 2026-12-10 for two presets) and 0.79's scoping (2026-12-31), accepted by the owner the same day: "Accepted as recommended."

**Release target.** 0.79. It does not hold the cut.

---

## The finding

A mouse is already hovering when it presses. Where *pressed* is drawn as *hovered* is, the press shows nothing. The controls of the suites' own list were drawn, on all eight presets and on the engine path, and the two frames compared. A header's menu and a radio group's options are not in it
(ΔE is the distance between two colors as seen; [RFC-129](../done/129-a-buttons-hovered-and-pressed-label-falls-under-the-floor.md) calls 3.0 visible). Figures: `.git-exclude/tasks/architect/scope079-evidence/pressed-against-hovered.txt`.

| Preset | Control | Pressed against hovered |
|---|---|---|
| `light_aaa` | `primary`, `danger` | 0.0, the same color |
| `dark_aaa` | `danger` | 0.0, the same color |
| `high_contrast_dark` | an inactive tab, an inactive side bar item | 0.8 |
| `high_contrast_dark` | both chips | 2.0 |
| the other presets' `primary` and `danger` | | 10 to 15 |

- **These presets are for the readers who most need to see that a press was taken.**
- **A key and a touch start from rest,** and are held by RFC-129's rule, that a pressed button or chip differs from rest.
- **Why:** RFC-129's rule asks that a state differs from *rest*. It never asked that the two states differ from each other.

## Proposal

> **R-1. A pressed control is visibly different from the same control hovered,** by the measure RFC-129 uses, and its label still holds its level.
> **R-2. A filled button's difference is as large as the other presets have today** (ΔE 10), not only just visible.

**No new cue is needed.** The scope proposal asked for one, such as an edge. That was wrong: there is room in the color itself. At ΔE 10 or more from hovered, `light_aaa`'s `primary` holds 12.9:1 and its `danger` 11.0:1, both
darker, and `dark_aaa`'s `danger` 9.0:1, lighter. They must hold 7:1. The step is one of lightness, so it is seen without color vision too.

**Every preset where the two already differ stays as it is, to the pixel.**

## Units

- **Unit 1:** measure first how far each of the controls above can move, then R-1 and R-2 in RFC-129's search, with a drawn test over every control and preset, shown failing on today's code. Include a header's menu, a radio group's options and a slider: the probe did not
  press an option, and a slider's press moves its thumb. **Stop and report** if a control cannot hold both its level and the difference.

## Checked against the owner's principles

- **Accessible by default:** nothing to switch on.
- **Predictable:** one rule for every control and preset.
- **Less is more:** no new mark, no setting, no API. The look that changes is three presets' pressed state only.

## Question for the owner, answered yes 2026-12-31

- **Q-1.** Are R-1 and R-2 accepted? *Suggested: yes.*
