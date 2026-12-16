# RFC-150, Unit 0: how a disabled control should look (a measurement)

**RFC.** [RFC-150](../../done/150-a-disabled-control-cannot-be-read.md), revision 2, accepted by the owner 2026-12-13.
**Release.** During 0.72. The build is 0.73, after the owner rules on the look.
**Nothing in a published crate changes.** Probes are throwaway, in a worktree of your own.
**Start:** now, alongside the list build (`../149-rows-that-arrive-leave-focus-on-another-control/list-build-handoff.md`).
If one has to wait, the list build goes first: 0.72 ships with it, and this only has to be done before 0.73 begins.

## What to draw

Two looks, side by side, and one more for the checkbox:
- **A (the candidate):**
  - a fade only as far as it stays legible: no accent, the label at the preset's muted text level (at least 4.5:1), the
    marks in a neutral color (at least 3:1);
  - **a slash at one size, the radio's (1.25 em), centred on the control's mark** (RFC-150 R-1's table).
- **B:** the enabled colors, accent included, with the same slash.
- **For the checkbox, in A:** one alternative whose mark cannot be taken for a tick, beside the slash. Choose it, and say
  why.

**The radio is drawn in A too** (R-5). Its dot loses its accent.

## The crops

1. **Each control in each look:** the checkbox, toggle, select, slider and radio.
   - **In each value:** off and on; a select with and without a choice; a slider at its start, middle and end; a radio
     group with a selection.
   - **Beside the same control enabled.**
   - **At 100 and 200 % text,** on all eight presets and two stock themes on the engine path.
2. **The mixed panel: the picture that decides.** A settings page with a master toggle off. Below it are a checkbox, a
   radio group, a select, a slider and a "Save" button, all disabled, with the application's "why" line beside them
   (R-7). Show the same panel enabled, in A and in B, on four presets: `light`, `dark`, `high_contrast_light` and
   `soft_dark`.
3. **The same crops in grey, and blurred,** as reduced acuity sees them. Say how you blurred, and why that amount.
   - The question is whether the state (enabled or not) and the value (on or off, which choice) survive without color
     and without sharp sight.
   - Mark each cell where they do not.
4. **Contrast of every part,** on tiny-skia and wgpu. Every label at least 4.5:1, and every mark and value part at
   least 3:1, in A. List each part that fails.
5. **Right to left,** for the toggle, the select and the slider.
6. **For Q-3 only, numbers and no design:** today's contrast of a disabled `design::button` (each variant), the chips,
   and `text_input`'s disabled value.

## What you must not decide

The look. **The owner rules from the crops** (Q-2). Give your observations, and the checkbox question in particular,
plainly: what each person might read. Do not give a verdict.

## Bounds

- A private X server for anything windowed (`Xwayland :97`), started and stopped by its process id.
- Nothing touches the owner's desktop settings, the session bus or `~/.config`.
- One target directory per worktree.

## Send back

`.git-exclude/review-request/rfc150-unit0/README.md`:
1. the mixed panel first, A and B, on the four presets;
2. then the checkbox question;
3. then the rest by the numbers above.

Put the crops in `evidence/`, named so that a reader can find one cell without a list.
