# RFC-156 — An application's first frame may not follow the system

**Status.** Proposed 2026-12-19 (architect). For the owner's ruling: Q-1 to Q-3.

**Raised.**
- stikk's letter 001 §2 (2026-12-15) asks for "a way to have the desktop's first answer before the first frame".
- The owner ruled D-2 the same day: an RFC during 0.74, with these requirements and bounds:
  - **no extra call:** it reaches an application that enables `system-appearance`, with nothing else to wire;
  - **never slow to start where the system has no answer:** any wait is bounded, measured and stated in the book;
  - **measured on CI runners and on a private session bus with its own portal.** The owner's machine is used only with
    the owner's permission, read only, and never by changing a setting;
  - **no letter asks a team to measure.**
- Our reply to stikk (sent 2026-12-15) promised the RFC and the two requirements. It also said: "On macOS, a program
  started after the machine had settled still waited 0.5 to 0.8 s for its first answer. So a reader who chose dark may
  see the application's own default for over half a second, at every start."

**Release target.**
- **Ruled and measured during 0.74 and 0.75.** Unit 0 is a measurement, and it gates no release.
- **Any change ships in the first minor after it is built and reviewed.** It adds behaviour and removes nothing, so it
  needs no notice period.

---

## The findings

Read on `main` at `5d1fc94`, 2026-12-19, from snora's source and iced 0.14.0's, `iced_winit` 0.14.0's and mundy
0.2.3's (the versions in the lock file).

### F-1. Nobody has measured what an application's first frame shows on macOS or Windows

- **The book's figures** (`guides/accessibility.md`, "The first item can be late": 0.5 to 0.8 s on macOS, 0.07 to
  0.13 s on Windows, 0.02 to 0.03 s on Linux, in a program started later in the run) **came from a probe that calls
  mundy directly**, with no iced and no window (RFC-144 step 3 Unit 1, its Q-1).
- **On macOS that probe starts AppKit itself.** mundy's first call is `NSApplication::sharedApplication`
  (`mundy-0.2.3/src/macos/mod.rs:57`). In an iced application, winit starts AppKit when it builds its event loop
  (`iced_winit-0.14.0/src/lib.rs:79`), before snora's reader is created. **So the probe's macOS delay may not happen
  in an application at all.**
- **On macOS the first value is read at once.** When mundy's stream is created, it reads the preferences there and then
  (`macos/mod.rs:62`, `get_preferences`), and its first item is that value (`stream::once(initial_value)`).
- **On Linux and Windows the first value comes from elsewhere:** the portal over D-Bus, and a COM thread mundy starts
  (`windows/mod.rs:74`).
- **The one measurement of an application's first frame** (RFC-144 step 3 Unit 1: Linux, tiny-skia, a private X
  server, the window's own pixels):
  - with a stand-in portal that answered at once, **the first visible frame already followed the system in 4 of 4
    runs**. The sampler read about every 10 ms, so a shorter frame was not excluded;
  - with one that took 1.5 s, the default was on screen for about 3 s.
- **So our sentence to stikk was an inference** from a program that is not an application. It may be true, or it may
  not be. Nothing measured shows which.

### F-2. iced builds the application's subscription before its event loop starts

`iced_winit-0.14.0/src/lib.rs`, `run`, in this order:
1. boots the application (line 105);
2. queues the task that opens the window (108-115);
3. calls the application's `subscription()` and starts it (122-124). **That is when `appearance_changes()` is first
   called,** on the main thread, before any window exists;
4. starts the event loop.

Then:
- iced calls `subscription()` again after every update (line 1338).
- It creates each window hidden and shows it once its first user interface is built (`with_visible(false)`, line 326;
  `set_visible(true)`, line 697).

### F-3. iced already waits before its first frame on Linux, for its own reading of the scheme

- With iced's `linux-theme-detection` feature, iced reads the scheme with `mundy::Preferences::once_blocking(ColorScheme,
  200 ms)` before its event loop runs (`iced_winit-0.14.0/src/lib.rs:526-552`).
- That feature is one of iced's defaults, so **every snora application on snora's default features already waits up
  to 200 ms on Linux when the portal is silent.** The wait is iced's, and it reads the scheme only, for iced's own theme
  mode, not the application's `Appearance`.
- **On macOS and Windows, mundy's `once_blocking` ignores its time limit** (`macos/mod.rs:89`, `windows/mod.rs:93`: the
  parameter is `_timeout`). On Windows it joins a thread, with no bound at all. **A bounded read in snora would need a
  bound of its own.**

### F-4. What snora promises today

`snora::system`'s page says: "Until the system answers, your default stands", and a system that never replies "holds
nothing up". Both are true and tested. The book says the same, and tells applications to draw with a default from
their first frame.

---

## Proposal

### P-1. Measure what a person sees first, in an application, before choosing anything

**Unit 0 (dev team), a measurement.** It changes nothing in snora.
- **The subject:** a scratch iced application that enables `system-appearance`, outside the workspace. Its default
  differs from what the system is set to.
- **Where:** GitHub's Linux, macOS and Windows runners. On Linux, also a private session bus with a stand-in portal
  (`crates/snora/tests/system_appearance_portal.rs` already has one).
- **What it records,** per run, from the process's start:
  - when `view` first runs;
  - when the window becomes visible;
  - when the first item reaches `update`;
  - **which appearance the first presented frame shows.** Read it from the window's own pixels where the runner allows a
    capture. Elsewhere, use the order of the first item against the first presented frame (`iced::window::frames`).
    Say which method each row used.
- **The cases:** the system answering at once; a stand-in that answers after 0.3, 1 and 3 s; one that never answers;
  no portal. Each case is run as the first program on a fresh runner and as a later one, three runs at least.
- **Bounds:** nothing on the owner's machine, and no letter. The handoff restates "never touch the owner's settings",
  because it touches a session bus.

### P-2. Then choose one of three shapes, by criteria ruled now

**The criteria,** from D-2 and the reply already sent:
1. **No extra call.** An application that enables `system-appearance` gets it, with nothing else to wire.
2. **A silent system delays the first frame by a stated bound at most,** measured with iced's own 200 ms wait (F-3)
   included. The bound is chosen from Unit 0's numbers and printed in the book.
3. **One reader.** The application still reads the system once, through `appearance_changes()`.
4. **What a person sees first is stated in the book for each platform,** as measured.

**The shapes:**
- **S-1. Nothing changes in code.** If Unit 0 shows that the first visible frame already follows a system that answers
  promptly, on every platform, then the book says so exactly. It also says what happens when the system is slow.
  This meets every criterion at no cost.
- **S-2. A bounded first read, before the event loop.**
  - On the first call of `appearance_changes()` in the process, snora reads both preferences, waiting at most the bound.
    That first call is before the window exists (F-2).
  - The subscription's first item is that answer, and later calls do not read again.
  - It needs no extra call. Like iced's own read (F-3), it waits before the window, not after.
  - **Only if Unit 0 shows the item then reaches `update` before the first frame,** on every platform. Otherwise S-2
    adds a wait and gains nothing.
- **S-3. The window waits, hidden, for the first answer or the bound.**
  - snora does not own the application's window. So the application would set its window hidden and show it from a
    task: that is an extra call.
  - It fails criterion 1. **It comes back to the owner only if S-1 and S-2 both fail,** as a trade between the two
    requirements, never chosen by the architect.

**The architect brings Unit 0's numbers and a recommendation back to the owner** before anything is built, as RFC-154
did.

### P-3. What stikk and the book are told, and when

- **Nothing now.** Our sentence to stikk was hedged ("may see"), and it may yet hold. Correcting it before Unit 0
  would replace one unmeasured claim with another.
- **When the owner rules after Unit 0,** stikk receives one short answer to its request, with what was measured and what
  changed. stikk asked, so this meets the correspondence bar.
- **The book's "first item can be late" paragraph** then says what its figures measured (a program reading the system
  alone) and adds what Unit 0 measured in an application. If our inference to stikk turns out false, the migration
  guide carries the re-check line (RFC-155 A-1's rule).

---

## Questions for the owner

**Q-1. Unit 0 first: measure what an application's first visible frame shows, on Linux, macOS and Windows runners and
on a private session bus, within D-2's bounds, before any shape is chosen (P-1).** **Suggest: yes.**
- *Why:* our only figures for macOS and Windows come from a program that is not an application, and on macOS that
  program starts AppKit itself (F-1). Choosing a wait without knowing whether there is a flash would be deciding by a
  guess.

**Q-2. The four criteria of P-2, and the rule that S-3 (an extra call) comes back to you only if S-1 and S-2 both
fail.** **Suggest: yes.**
- *Why:* they are D-2's requirements and the reply already sent, written so that Unit 0's numbers decide between the
  shapes, not a preference.

**Q-3. stikk and the book hear nothing until you rule after Unit 0, and then one answer and one book correction
(P-3).** **Suggest: yes.**
- *Why:* one letter, sent once there is something measured to say, and to a team that asked.

---

## Review against snora's principles

| Principle | How this RFC meets it |
|---|---|
| **Clean, safe and secure** | Nothing changes until it is measured. A silent system can never hold up a start beyond a printed bound |
| **Robust** | The decision rests on an application's own first frame, on each platform, not on a probe's timing |
| **Nobody can misunderstand** | The book will say what each platform shows first, as measured, and what its old figures measured |
| **Accessible by default (ABDD)** | The reader who chose dark or more contrast is the one served. A bright first frame is the harm being measured |
| **Kind to elders** | A start with nothing on screen is its own harm ("did it start?"), so any wait is bounded and stated |
| **Keyboard required** | Nothing here draws or takes input |
| **Predictable** | The criteria are ruled before the numbers come in, and the shapes are chosen by them |
| **No opt-in trap; no two ways** | No extra call (criterion 1). One reader of the system (criterion 3) |
| **Less is more** | S-1, no code, is preferred whenever it meets the criteria |
| **Correspondence cost** | One answer to stikk, after the ruling. No team is asked to measure |
| **Not by initial cost; no hasty decisions** | The shape is chosen after measuring, by criteria, and S-3's trade goes to the owner |
| **Schedule-first, design-first** | On the ROADMAP (0.74 item 4). Unit 0 is this RFC's companion |
