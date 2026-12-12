# RFC-144 step 3, Unit 0: what can snora follow in the system, on each platform?

**RFC.** `rfcs/accepted/144-selectable-and-customizable-appearance.md`, "Step 3", R-7 (accepted 2026-11-28).
**Release.** 0.72. **This unit is a measurement: nothing in a published crate changes.**
**Start.** After tranche 4 is on `main`.

## Why measure first

R-7 says that an application can follow the system's scheme, contrast and accent through `mundy`. I read the sources
(`mundy` 0.2.3, `iced` 0.14.0, `iced_winit` 0.14.1) and found three things that the RFC did not know:

1. **iced already reports the scheme:** `iced::system::theme()` and `iced::system::theme_changes()`. A second
   subscription from snora would be a second way to learn one fact.
2. **`mundy` has no text size.** Its preferences are scheme, contrast, reduced motion, reduced transparency, accent,
   double-click interval and scrollbar visibility. **So the RFC's "a person sets contrast and text size once, in the
   system" is not true with it.** That sentence is withdrawn until this unit says what can be read.
3. **"Less" contrast looks unreachable on a desktop.** The Windows code carries a TODO for it, and the macOS code I saw
   reads only "increase contrast". R-7 promises "more" or "less".

Confirm or correct each one. A reading is not a run.

## What to find out

1. **A table, per platform** (Linux under GNOME, KDE and one without a portal; macOS; Windows), for the **scheme,
   contrast, accent and text size:**
   - which call gives it;
   - which values can occur;
   - whether a change arrives while the application runs;
   - **how you know: run, or read in the source.** Mark each cell. What you cannot run, say so. Do not promise it.
2. **Failure, by running it on Linux:** no D-Bus session, no portal, a portal that does not answer. For each: what is
   reported, how long it takes, and whether the first frame waits. R-7 requires "no preference", and never a guess.
3. **The text size.** Where does each system keep it, and can a program read it without a new dependency? If the answer
   is "not from anything we have", that is a complete answer.
4. **What it costs:**
   - crates added to the graph (`cargo tree`), for an application with `iced-default` and for one without
     `linux-theme-detection`;
   - the feature that each platform needs turned on in `mundy`;
   - the binary size and the compile time of a throwaway probe;
   - the license and advisory gates.
5. **Two readers of one setting.** If snora and iced both open a stream, do they agree, and can one arrive before the
   other? A window drawn light and then dark is a flash, and some readers are hurt by it.
6. **A throwaway prototype of two shapes,** each driving `Appearance` in a small application:
   - **A:** snora's `appearance_changes()` reports scheme, contrast and accent in one value (R-7 as written);
   - **B:** the scheme comes from iced's own subscription, and snora adds only what iced lacks.

   For each, show the application's code and count what a developer can forget. Say which you would choose.

## Bounds

- Work in a worktree of your own. Probes are throwaway and not committed.
- **Do not change the owner's desktop settings.** Use a private D-Bus session, with a portal of your own that answers
  what the test needs.
- Nothing may contact a network service.

## Send back

A review request at `.git-exclude/review-request/rfc144-step3-unit0/README.md`, with the table first, then the rest by
the numbers above, then your questions. The review rules the shape, and Unit 1's handoff follows.
