# Developer handoff — RFC-159 Unit 0: what disappears when there is no room, measured, with a prototype

**Governing RFC.** [RFC-159](../../accepted/159-what-does-not-fit-is-gone-and-can-still-be-pressed.md), accepted by the owner 2026-12-23.
**Scheduled.** 0.76, and first in it: 0.76 is not cut without this RFC's Units 1 to 3 (ROADMAP, "Now").
**You can start now.** Do it before RFC-158's Unit 0 if you cannot do both. Nothing lands from this unit: no push, no commit on `main`.

## Measure: crowded scenes (R-4)

1. **For every snora surface that holds several things, put in more than fits.** At least: the dialog, the side bar in each `SideBarLabels` form, the footer's
   slot, a menu, a context menu, a sheet, a toast stack, a card, a notice, a radio group, a select's open list. Add any that you find, and list those you left out with the reason.
   - Both paths, both directions, the five text steps, windows of 800 × 600 and 480 × 640.
   - For each control: its size and place, **whether Tab stops on it, and whether Enter then presses it.**
2. **Show that the probe sees the fault** on the RFC's own two cases before you report a "none". The architect's probe is
   `.git-exclude/tasks/architect/rfc159-evidence/zz_fit.rs`, to read and not to copy.
3. What is lost for want of **width** beside a long name is RFC-158's. Name it there.

## Prototype

- **R-1, the dialog; R-2, the side bar.** The sheet already grows, scrolls, brings focus into view and answers Page Up, Page Down, Home and End
  (0.69, 0.71). Use its mechanism, and say what cannot be shared.
- **R-3, a control with no visible size:** Tab skips it, and Enter, Space and a shortcut do nothing. It is about the control's own size after layout, and **not**
  about being scrolled out of view: a control in a scroll area must still take focus and be scrolled to.

## Answer, by measuring

- **What fits does not change by a pixel,** on every example and every existing drawn test. Name any that does.
- **A dialog whose content already scrolls,** or fills the height (`Length::Fill`): what happens inside a second scroll area, and does anything panic? Applications have
  such dialogs, so an upgrade must not break them. This may decide the shape; if it does, stop and say so first.
- **The guide's workaround** (text in a `scrollable` of fixed height, buttons outside it) must go on working beside the fix.
- When a dialog opens and scrolls: what is shown first, and where is the first Tab? Does an outside click still close it, and does the wheel over the dim still do nothing (RFC-125)?
- Does the scrollbar take room or lie over the content, and is the focus ring whole at the edges?
- The side bar: do F6, the arrow keys if any, and focus after a press keep their behavior? Is the active item in view when the bar first appears?
- R-3: does any existing test rely on a control of no size being focusable? When a control loses its size while focused, focus should go as RFC-157 says
  for a disabled one. Say if that cannot be done.

## Pictures for the owner

Before and after, at 100 and 200 % in 800 × 600: the "Delete these files?" dialog, and a side bar of 10 items. One of each right to left. Label them in plain words. The after pictures
show the state when it first appears, and after Tab reaches the last control.

## Not to do

- No new API and no setting. No fixed row of buttons in a dialog, and no shrinking of text: the RFC weighed them.
- No real windows. Never touch the owner's settings. Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc159-unit0/README.md`, with `evidence/`.
