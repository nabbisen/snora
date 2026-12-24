# Developer handoff — RFC-160 Unit 0: a toast that is read whole and steps aside, measured, with a prototype

**Governing RFC.** [RFC-160](../../accepted/160-a-long-toast-loses-its-end-and-hides-what-the-reader-is-on.md), accepted by the owner 2026-12-24.
**Scheduled.** 0.77, and first in it: 0.77 is not cut without this RFC's units (ROADMAP, "Now").
**You can start now,** beside RFC-161's Unit 0. If you cannot do both, do this one first. Nothing lands from this unit: no push, no commit on `main`.

**Read first:** the architect's probe, figures and pictures in `.git-exclude/tasks/architect/scope077-evidence/`. The probe is to read, not to copy.

## 1. The long toast (R-1, R-2)

- **Prototype:** the width in proportion to the body text, as a sheet's size is, up to the window less its margins; then a scroll area for what still does not fit. Use `scrolling_layer`, and say
  what cannot be shared. Try `ScrollKeys::WhenFocusInside`: the focus is on the ×, so say whether that counts as inside.
- **Measure,** before and after: the longest message that is read whole without scrolling, and with it. Both paths, both directions, the five text steps, 800 × 600, 480 × 640 and 320 × 480.
  - Text: English, **Japanese**, one long word (a path), a title of two lines, and a toast with its mark off.
  - **Validate the probe:** compare with the height that the same text needs in a very tall window. The laid-out height alone is already clipped, and my first probe reported every toast as whole for that reason.
- **Must stay true:** at 100 % text, a toast that fits does not change by a pixel. The × and the mark are whole, and stay in sight while the text scrolls. A toast under the pointer or with focus
  on its × does not expire. The newest that fit whole are shown, and the others wait (`toast_overflow.rs`).
- **Say** what the wheel does over a toast that scrolls, at its ends too, and over one that does not. The page beneath must not begin to scroll by surprise.

## 2. The stack steps aside (R-3)

- **Prototype:** the stack moves along its own edge by the least distance that clears the focused control **and its ring**, and goes back when focus is elsewhere. It does not move while the pointer is on it.
- **Measure, with section 1's wider toasts:** the RFC's F-2 table again, for one and three toasts, in all six positions. Count each control that is wholly hidden, or partly, when it has focus.
- **Where there is no room to clear the control,** give the cells. For those, measure what a limit on the stack's height would give (half the window, say), and what the reader then loses.
- **Answer:**
  - Pointer on the toast and focus moved beneath it by Tab: what does the reader see, and what happens when the pointer leaves?
  - The control is in a scroll area, and focus scrolls it into view (RFC-147): which moves first, and do the two ever chase each other?
  - A new toast arrives above a focused control. An application moves focus with `focus(id)`. A dialog is open (Tab goes through the dialog, then the toasts).
  - Tab held down through a page: does the stack jump back and forth? Say what would calm it.

## Pictures for the owner

Before and after, at 100 and 200 %, in 800 × 600 and 480 × 640: an error with a message of 60 words, at its top and scrolled to its end; and a focused control that a toast covered. For the second, show **at least two ways** for the
stack to step aside, if you find more than one that holds. One of each right to left. Label them in plain words.

## Stop and ask

If no way of stepping aside clears the focused control in every cell of 480 × 640 and up, send the measurement as it is. Do not settle it in code.

## Not to do

- No new API and no setting. No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc160-unit0/README.md`, with `evidence/`.
