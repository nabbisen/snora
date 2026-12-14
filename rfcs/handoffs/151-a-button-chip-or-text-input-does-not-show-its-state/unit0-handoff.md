# RFC-151, Unit 0: how a button, chip or text input should show its state (a measurement)

**The RFC:** `rfcs/accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md`, accepted by the owner on
2026-12-15. Read its findings (F-1 to F-8) and rules (R-1 to R-10) first.

**The release:**
- The disabled part (R-2, R-7) is built in **0.74**, once the owner has ruled on the look.
- The press (R-3), the edge (R-5) and the hint (R-6) ship in the first cut after each is ready.

**Nothing in a published crate changes.** Probes are throwaway, in a worktree of your own.

**When to start:** after the relay removal
(`../148-a-toast-holds-only-if-the-application-remembers-to-wire-it/removal-handoff.md`). 0.73 is cut as soon as the
removal lands, so the removal goes first.

## 1. First: the reach of changing the theme (R-8 (i), Q-3)

**This decides what the other sections can draw**, so it comes first and is sent on its own if it is ready first.

- **What to change, in the probe only:** the tiers snora's theme hands iced that F-3 and F-4 come from.
  - `secondary` (`base`, and `weak` and `strong` if they move with it): a readable hint.
  - `background.strong`: a text input's edge at 3:1 or more against the page.
- **Pick the probe values by R-5 and R-6's levels,** and say how you picked them. They are probes, not the answer.
- **Draw every iced 0.14.2 widget that reads a tier you changed,** before and after, on the same renderer:
  - from F-7: `button` (`secondary`), `container`, `pick_list`, `progress_bar`, `text_editor`, `text_input`, and
    `text::secondary`;
  - every user of `strong` that `design/theme.md` names (checkbox, rule, slider, and the pressed fill of
    `button::background` and `button::subtle`).
  - Read the iced source for any further user; do not stop at these lists.
- **For each widget, state:**
  - what changed, with crops;
  - the contrast of each changed part;
  - whether anything got worse, such as a separator now too strong, or a pressed fill whose text falls under its level.
- **Do this on all eight presets, and on two stock themes on the engine path,** at 100 % text. Then at 200 % for the
  text input.

## 2. The crops

**R-2, a disabled button or chip:**
- Candidates (a) to (c), and your (d) if you have one. Say why (d).
- `design::button` in each variant (primary, secondary, ghost, danger), and `chip::filter` selected and unselected.
- Each one beside the same control enabled.

**R-3, a press:**
- Each candidate (an inset, a thicker edge, an inner ring), at rest, hovered and pressed, in each button variant.
- **Show `light_aaa` and `dark_aaa` first** (F-5).

**R-6, the hint:**
- Each candidate (italic if iced allows it, a leading mark, a smaller size, a different empty look), empty and typed,
  side by side.
- **Say whether iced 0.14 can draw the hint in a font of its own.** If it cannot, drop italic, and say so.

**R-7, a disabled text input:** empty and typed, with the R-2 candidate that fits it.

**For all of these:**
- all eight presets, at 100 % and 200 % text;
- two stock themes on the engine path;
- **in grey, and blurred,** as for RFC-150. Use the same blur, and say so.
- Mark each cell where the state (enabled or not; pressed or only hovered; hint or typed) does not survive.

## 3. The mixed panel: the picture that decides

A settings page:
- RFC-150's five controls, disabled, with the application's "why" line;
- a disabled "Save" in each R-2 candidate;
- a text input, empty, and typed;
- the same page enabled.

Draw it on four presets: `light`, `dark`, `high_contrast_light` and `soft_dark`.

**Then the same page as R-9 recommends:** an enabled "Save" that says what is missing when pressed. Draw it after the
press, so the owner sees both designs.

## 4. The keyboard press (R-3, F-6)

- **What can `Control` draw between key-down and key-up?** Today it publishes on `KeyPressed` and never sets
  `is_pressed` for a key (`snora-interaction/src/control.rs`).
- Probe setting a pressed look on key-down and clearing it on key-up, **without changing when the message is
  published.** Report:
  - whether a frame shows it;
  - whether a held key's repeat, a focus change mid-press (Tab while Space is held), or a key-up that never arrives
    (the window loses focus) leaves it stuck;
  - what clears it in each case.
- **Use the private X server** (`Xwayland :97` and xdotool), never the owner's desktop.

## 5. Contrast of every part, on both renderers

- **On tiny-skia and wgpu:**
  - every label and value at the preset's text level, or at least 4.5:1 where R-2 says so;
  - every boundary, mark and cue at least 3:1;
  - the hint against a typed value, beside F-8's table.
- List each part that fails.
- **Right to left,** for R-2 (a), and for the leading-mark hint.

## What you must not decide

**The look.** The owner rules on it from the crops and the mixed panel (Q-2).
- Give your observations plainly: what each person might read, and where a cue could be taken for something else (a
  dashed edge for a drop target, say, or a leading mark for an icon).
- Do not give a verdict.

## Bounds

- **Use a private X server for anything windowed** (`Xwayland :97`), and start and stop it by its process id.
- **Never touch the owner's settings:** nothing touches the owner's desktop settings, the session bus or `~/.config`.
- **One target directory per worktree.**
- **wgpu on one thread,** under `flock`.

## Send back

Write it to `.git-exclude/review-request/rfc151-unit0/README.md`, in this order:
1. §1, the reach, as soon as it is ready, even before the rest;
2. the mixed panel on the four presets;
3. then the rest, by the numbers above.

Put the crops in `evidence/`, named so that a reader can find one cell without a list.
