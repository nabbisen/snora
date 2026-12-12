# RFC-144 step 3, Unit 1: following the system (build)

**RFC.** `rfcs/accepted/144-selectable-and-customizable-appearance.md`, "Step 3", R-7, as narrowed at Unit 0's review.
**Unit 0's review:** `.git-exclude/reviewed/rfc144-step3-unit0/review-result.md`.
**Release.** 0.72. **Start now.**

## What to build

**An opt-in feature, `system-appearance`,** that only adds an API (shape A):

```rust
fn subscription(&self) -> Subscription<Message> {
    snora::system::appearance_changes().map(Message::System)
}
// in update:  self.appearance = system.resolve(DEFAULT);
```

- **One value** carries the system's scheme and contrast, each with "no preference". **No accent and no text size.**
- **Contrast has only what a desktop can report:** no preference, and more. The type is `#[non_exhaustive]`.
- **`resolve(default)`:**
  - a scheme with no preference is the default's scheme;
  - "more" is `High`, and never lowers contrast;
  - no preference is the default's contrast.
- Read with mundy's `stream`, with only the features it needs (`color-scheme`, `contrast`, and the runtime iced uses).
- **Names and the type's shape are yours to propose,** within the above. Say why each name cannot be misread.

## Before the book promises anything: run it on real systems

**This is the first commit.** A workflow you start by hand (`workflow_dispatch`, no schedule) runs a small probe of the
reader on three runners:
- **Ubuntu:** a real `xdg-desktop-portal` with a backend that serves the appearance settings, installed by the job;
- **macOS;**
- **Windows.**

For each runner:
- **Set the system's scheme, and its contrast where the runner allows it,** then read both: the first value, and a
  change while running.
- **Where a setting cannot be set on a runner, say so.** That cell is not promised.

**Its header says when to run it again:** when mundy, iced or winit moves. Record what was run in the request.

## Also measure

- **Is the default frame presented on screen before the system's value?** On the private X server, and by reading
  pixels, not `view()`. If it is, stop and report: the review rules on reading the value before the first frame.
- **The 2,270 ms first run from Unit 0,** if it appears again.

## The book

- **The feature's first doc sentence says what it adds:** on Linux, the same D-Bus crates that iced's
  `linux-theme-detection` brings, with the three accepted advisories.
- **A table, per platform, of what is followed, with only what ran on a runner.** Put it in the accessibility guide,
  and link it from the feature's doc.
- **The getting-started pages recommend it** (R-7). Say that the person sets their preference once, in the system.
- **Say not to read `iced::system::theme` as well:** two readers can disagree for a moment.
- Until the system answers, the application's default stands. Say so.
- Update `deny.toml`'s reasons for RUSTSEC-2026-0370, -0371 and -0372, so that they name both features.
- The migration guide and the CHANGELOG are mine.

## Keyboard route

None. Nothing is drawn, and nothing takes focus.

## Tests, each failing first

- `resolve`: every combination of default and system value.
- **The Linux reader against a portal stand-in in CI** (a private bus, as in Unit 0):
  - an answer;
  - a change while running;
  - no session;
  - no portal;
  - a portal that never answers, which gives no item and stalls nothing.
- **Nothing changes for an application without the feature:** a dependency-edge row in `check-dependency-edges.sh`,
  and the feature-matrix rows.

## Send back

`.git-exclude/review-request/rfc144-step3-unit1/README.md`: the runner table first, then the API, then the rest.
