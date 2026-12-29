# Following the system's appearance

With the opt-in `system-appearance` feature (see [Install](../getting-started/01-install.md#optional-features)), snora
tells your application what the person chose **in their system**: the color scheme (light, dark, or no preference), and
whether they asked for more contrast. It tells you once at the start and again whenever they change it, so the person sets
their preference once, in the system, and your application agrees with every other application that follows it. **It is
recommended** for any application that has a window of its own.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_system_appearance.rs:system_appearance_app}}
```

## What you can rely on, and what you cannot

- **Until the system answers, your default stands.** The application above is drawn with `DEFAULT` from its first frame.
  If the system says nothing (no session, no desktop portal on Linux), the item says "no preference" and the default
  stands. If the system never replies, there is no item, and nothing waits for one: there is no timeout.
- **`resolve` fills in what the system left open from your default:** a scheme the system chose is used, and none is the
  default's; "more contrast" is `ContrastLevel::High` (never lower than your default's), and none is your default's level
  (the two lines below show both).
- **Read the system once.** Do not also read `iced::system::theme` (or `iced::theme::Mode`) for the same purpose: two readers
  of one setting can disagree for a moment, and the window would be drawn by whichever spoke last. This feature reads it for
  you.
- **Only these two preferences are followed.** No accent color and no text size (those are the person's to set in your
  application: [text and target size](../design/text-and-target-size.md)), and there is no "less contrast": a person who
  wants it chooses a [soft preset](../design/soft-presets.md) in your settings, as before.
- **Your own settings win if you say so.** The feature only tells you; whether a person's choice inside your application
  overrides the system is your application's decision (keep the choice, and call `resolve` only when there is none).

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_system_appearance.rs:system_appearance_resolve}}
```

## What each platform reports

The table has two kinds of cell, kept apart: **where the value comes from** (read from the source of the crate that reads
it, mundy 0.2), and **what has been run on a real system**. The second comes from the `System appearance probe` workflow
(`.github/workflows/system-appearance-probe.yaml`), run by hand on GitHub's hosted runners (`ubuntu-26.04`,
`macos-26-arm64` and `windows-2025-vs2026`, December 2026): for each setting it sets the system's value, starts a small iced
application that reads it the way the feature does, reads the first value, then changes the system's value while the
application runs and waits up to 30 s for a second item. **A cell that says "not promised" has not been seen to work on a
runner, and snora does not promise it.** That is about what a runner can do, not a claim that a person's own machine
fails.

| Platform | Where the value comes from | Scheme: Dark set before the start, read at the start | Scheme: changed to Light while running | "More contrast": changed on while running | "More contrast": already on before the start |
|---|---|---|---|---|---|
| Linux | the desktop portal's `org.freedesktop.appearance` `color-scheme` and `contrast` (D-Bus: needs a portal that serves them, such as GNOME's or KDE's) | Dark, in each of 5 runs | heard, in each of 5 runs | heard, in each of 5 runs | `More`, in each of 3 runs |
| Windows | `UISettings` (the system's foreground color) and `AccessibilitySettings.HighContrast` | Dark, in each of 6 runs | heard, in each of 6 runs | heard, in each of 6 runs | `More`, in each of 3 runs |
| macOS | the effective appearance of the application, and `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` ("Increase contrast") | Dark, in each of 5 runs | heard, in each of 5 runs | **not promised: not heard** in any of 5 runs. The runner can only set it with `defaults write com.apple.universalaccess increaseContrast`, which may not be what System Settings does, so this does not say that a person's switch is missed, only that it was not shown | `More`, in each of 3 runs |

Three things the runs showed, so that you do not have to find them out:

- **The first item can be late.** Timed in a small iced application on a runner, from the start of `main` until the first item
  reached its `update`: in the first program on a freshly started runner, 0.1 to 0.7 s on Linux, 1.7 to 2.7 s on Windows and 0.7
  to 3.4 s on macOS; in a program started later in the same run, 0.02 to 0.03 s, 0.07 to 0.13 s and 0.5 to 0.8 s (three runs of
  each). The cause was not found. A person's machine was not measured (an application opened at login, just after the machine
  starts, may see the first kind of delay). Until an item arrives your default stands, which is why the application above has one
  from the start.
- **When the system answers at once, the window's first frame already shows its answer** (RFC-156, measured on runners from the
  window's own pixels): in 12 of 12 runs on macOS, 12 of 12 on Windows and 11 of 12 on Linux, where the other run showed the default
  for at most about 63 ms. **When the system is slow or silent (measured on Linux), nothing waits for it:** the first frame shows
  your default if the answer has not come, and it stands until it does. In a program started later in the run, that frame came
  about 200 ms later than with a system that answers at once, which matches iced's own read of the scheme; snora adds no wait. *Limits:* no desktop session (Linux had no window manager or
  compositor), three runs of each case, and on macOS a default frame shorter than the 0.5 to 2.2 s between two samples would not have been seen.
- **On Windows, High Contrast and the scheme move together.** Turning High Contrast on, with the High Contrast theme the runner
  turned on, made the same program report the scheme as Dark within about 0.2 s, in each of the 6 runs; a light High Contrast
  theme was not tried. Do not expect the scheme and the contrast preference to be independent there.
- **The Linux row is a portal at work.** The runner has none until the workflow installs `xdg-desktop-portal` and its GTK
  backend, and the runs set both values through that backend. A desktop without a portal gives "no preference" on both
  (above), which the runs did not test.

On a platform or a desktop that reports neither, both preferences are "no preference" and your default stands: nothing
breaks, and nothing follows.

**Cost, stated.** On Linux the feature adds the same D-Bus crates (`zbus`, through `mundy`) that iced's own
`linux-theme-detection` brings, with the three unmaintained-crate advisories `RUSTSEC-2026-0370` to `-0372` that the
[threat model](../reference/threat-model.md) accepts for them: **leave both features off and they are not in your
graph.** On Windows it adds mundy's `windows` crates, on macOS its `objc2` crates.
