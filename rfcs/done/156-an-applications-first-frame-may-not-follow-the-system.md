# RFC-156 — An application's first frame may not follow the system

**Status.** Done — shipped v0.74.0. **Accepted 2026-12-19 (owner): "Yes. Accepted."** Q-1 to Q-3 as suggested, verified against the principles
with four amendments (A-1 to A-4), and **F-1 corrected after acceptance: it was wrong** (see "The owner's ruling").
Handoff: `rfcs/handoffs/156-an-applications-first-frame-may-not-follow-the-system/unit0-handoff.md`. Proposed
2026-12-19 (architect).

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
- **Any change ships in the first minor after it is built and reviewed.** A shape that changes a printed sentence is a
  Changed entry with its migration-guide line (A-3, which corrects this line: it said such a change needs no notice
  because it "adds behaviour").

---

## The findings

Read on `main` at `5d1fc94`, 2026-12-19, from snora's source and iced 0.14.0's, `iced_winit` 0.14.0's and mundy
0.2.3's (the versions in the lock file).

### F-1. Nobody has measured which appearance an application's first frame shows

*Corrected after acceptance (2026-12-19). The first version of this finding said the book's figures came "from a probe
that calls mundy directly, with no iced and no window", which starts AppKit itself, so that the macOS delay "may not
happen in an application at all". **That was false.** It misread RFC-144 step 3 Unit 1's Q-1 ("from mundy directly to
`snora::system`") as "without iced". The probe's source shows otherwise.*

- **The book's figures** (`guides/accessibility.md`, "The first item can be late") **came from an iced application in
  a real window:** `scripts/system-appearance-probe`, run on GitHub's runners by the hand-run workflow
  `system-appearance-probe.yaml`.
  - At `14304c0` it handed mundy's stream to iced as a subscription. Since `670bea7`, the commit that wrote the
    figures, it uses `snora::system::appearance_changes()`.
  - Its `ms` counts from the start of `main` to the item reaching the application's `update`.
  - **So 0.5 to 0.8 s on macOS, in a program started later in the run, is an application's figure:** that is when the
    application learns the answer.
- **What it did not record:** when the window became visible, and which appearance its first presented frame showed.
  So whether a reader sees the default first, and for how long, is not measured on any platform's runner.
- **On macOS the value is ready at once, and still arrives late.**
  - mundy reads the preferences when its stream is created (`mundy-0.2.3/src/macos/mod.rs:62`, `get_preferences`). The
    stream is created when iced starts the subscription, before the event loop (F-2).
  - Yet the item reached `update` 0.5 to 0.8 s after `main` began. **So the delay is in how iced delivers the item,
    not in the system's answer.** A likely cause, not yet shown: the item waits behind iced's start-up, such as
    launching the event loop and creating the window and its GPU compositor.
  - This matters for P-2's S-2. An answer that is ready early is exactly what macOS already has, and it did not arrive
    early.
- **On Linux and Windows the first value comes from elsewhere:** the portal over D-Bus, and a COM thread mundy starts
  (`windows/mod.rs:74`).
- **The one measurement of an application's first frame** (RFC-144 step 3 Unit 1: Linux, tiny-skia, a private X
  server, the window's own pixels):
  - with a stand-in portal that answered at once, **the first visible frame already followed the system in 4 of 4
    runs**. The sampler read about every 10 ms, so a shorter frame was not excluded;
  - with one that took 1.5 s, the default was on screen for about 3 s.
- **So our sentence to stikk is half measured.** "Waited 0.5 to 0.8 s for its first answer" is an application's
  figure. "May see the application's own default for over half a second" is an inference about the frame. It is
  plausible, and not measured.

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

- **Nothing now.** Our sentence to stikk was hedged ("may see"), and it may yet hold (F-1, corrected). Correcting it
  before Unit 0 would replace one unmeasured claim with another.
- **When the owner rules after Unit 0,** stikk receives one short answer to its request, with what was measured and what
  changed. stikk asked, so this meets the correspondence bar.
- **The book's "first item can be late" paragraph** then adds what Unit 0 measured about the first frame. (What its
  figures time is said now, by A-4.) If our inference to stikk turns out false, the migration
  guide carries the re-check line (RFC-155 A-1's rule).

---

## Questions for the owner

**Q-1. Unit 0 first: measure what an application's first visible frame shows, on Linux, macOS and Windows runners and
on a private session bus, within D-2's bounds, before any shape is chosen (P-1).** **Suggest: yes.**
- *Why:* our figures for macOS and Windows time when the application learns the answer, not what its first frame
  shows (F-1, corrected after acceptance). Choosing a wait without knowing whether there is a flash would be deciding
  by a guess.

**Q-2. The four criteria of P-2, and the rule that S-3 (an extra call) comes back to you only if S-1 and S-2 both
fail.** **Suggest: yes.**
- *Why:* they are D-2's requirements and the reply already sent, written so that Unit 0's numbers decide between the
  shapes, not a preference.

**Q-3. stikk and the book hear nothing until you rule after Unit 0, and then one answer and one book correction
(P-3).** **Suggest: yes.**
- *Why:* one letter, sent once there is something measured to say, and to a team that asked.

---

## The owner's ruling (2026-12-19), verified against the principles

**"Yes. Accepted."** Each answer was checked again against the source on `main` at `b55d92d`, the probe and its
workflow, the D-2 ruling, the reply sent to stikk, and the owner's rules. **The check found the proposal's own
finding F-1 false.** It is corrected above. All three answers still hold, and four amendments tighten them.

- **V-1, Q-1 (measure first): holds, on corrected grounds, with A-1 and A-2.**
  - **Corrected premise:** the figures are an application's, but they time the item, not the frame (F-1). Unit 0 is
    still needed, now for a narrower reason: which appearance the first presented frame shows, and for how long.
  - *Within D-2's bounds and the owner's rules,* with two things the proposal left open:
    - **Found 1, no real windows on this machine** (the owner's rules, 2026-12-16). A nested X server joined the
      owner's desktop at the 0.73 cut. P-1's Linux cases with a window on "a private session bus" would have run here.
    - **Found 2, one probe already exists.** `system-appearance-probe.yaml` is hand-run only (`workflow_dispatch`),
      with its own Cargo project, and it already sets each runner's scheme and contrast. A second probe would be a
      second way to measure the same thing.
    - **Found 3, a negative result needs a positive control.** "No default frame seen" means nothing unless the method
      is first shown to see one, on that platform (the 2026-12-03 lesson: validate a negative probe).
  - **A-1.**
    - **Every case that opens a window runs on GitHub's runners only,** by extending the existing probe and its workflow
      (still `workflow_dispatch` only). On Linux the runner gives the private bus and the stand-in portal. On this
      machine only headless work is done, with no window.
    - **The probe change is reviewed and lands on `main` before it runs,** as RFC-144's probe did (`14304c0`). That
      keeps one `main` and creates no branch for anyone to delete.
  - **A-2.**
    - **Each platform's method first shows it can see a default first frame,** with a run in which the probe applies
      the item one second late. Only then may a "no default frame" row be reported for that platform.
    - Each row states the method's time resolution.
    - **Both preferences are measured where the runner can set them** (the workflow's own table: both on Ubuntu, the
      scheme on macOS and Windows; contrast where it takes effect). "More contrast" is a reader the feature serves too.
- **V-2, Q-2 (the criteria): holds, with A-3.**
  - *Predictable; the reply already sent:* the criteria are D-2's requirements as worded. The shapes include both that
    the reply named (a bounded wait, and a window shown once the system answers).
  - **Found 1, S-2 is in doubt on macOS** (F-1, corrected): an early answer is what macOS already has. S-2 stays a
    candidate, judged by Unit 0's ordering measurement like the others.
  - **Found 2, the release target was wrong for S-2.** The proposal said a change "adds behaviour and removes nothing,
    so it needs no notice period". S-2 would make printed promises false: `snora::system`'s page ("nothing waits for
    one: the subscription has no timeout and holds nothing up", `system.rs:41-42`) and the book's
    (`guides/accessibility.md:227`).
  - **A-3.** **Any shape that changes what is printed is a Changed entry, with its migration-guide line.** The
    recommendation after Unit 0 states which printed sentences it changes, and when they change. The release target now
    says so.
- **V-3, Q-3 (no word until the ruling): holds, with A-4.**
  - *Correspondence cost:* one letter, to a team that asked, after the ruling. Nothing is withdrawn now: the sentence
    sent to stikk is half measured and half plausible (F-1, corrected).
  - **Found, nobody can misunderstand:** the book's paragraph says "the first read of the color scheme … took 0.5 to
    0.8 s" without saying what was timed, so a reader may take it for how long their window shows the default. The
    ROADMAP's item 4, as I had written it, was false (it repeated F-1's error).
  - **A-4.** **Now, as facts, not new claims:**
    - **The book's paragraph says what its figures time:** from the start of `main` to the item reaching the
      application's `update`, in a small iced application on a runner. It also says that which appearance the first
      frame showed was not measured.
    - **The ROADMAP's item 4 is corrected the same way.**

    stikk hears nothing until the ruling, as Q-3 says.

## After Unit 0 (2026-12-22): brought back to the owner

Unit 0 Step B ran once on GitHub's runners (run 50480093546, on `ea6c280`): 42 jobs, 84 rows, 0 capture errors. **The
positive control saw its held default frame in 6 of 6 rows on each platform**, so each "no default frame seen" was read
by a method shown to see one. The full tables are in the dev team's request (`rfc156-unit0b`). The architect recounted the
at-once rows from the 84 raw row files. **Limits:** none of the runners was a desktop session (Linux was Xvfb with no
window manager or compositor; the macOS and Windows runners were headless sessions); macOS samples only every 479 to
2,197 ms, so a shorter default frame there is not excluded; each cell was run 3 times.

### What was measured

- **When the system answers at once, the first frame already shows its answer:**
  - macOS: 12 of 12 runs;
  - Windows: 12 of 12 runs;
  - Linux: 11 of 12 runs. In the one other run, the window's pixels showed the default for at most about 63 ms, while the
    program's own first-frame event said it showed the answer. Why the two disagree is not known.
- **The item reached `update` before the first frame in 36 of 36 at-once runs,** on every platform.
- **A silent or slow system (Linux, the stand-in portal):**
  - The first frame came about 200 ms later than with a system that answers at once, in a program started later in the run.
    The figure did not depend on how late the system answered (300 ms, 1 s, 3 s, or never). It matches iced's own
    200 ms read (F-3), which is INFERRED from the match and not shown by a run with that read off.
  - **The first frame did not wait for the answer.** The default stood until the item arrived.
  - In a program started first on a fresh runner, the cold start's own spread hides the delay.
- **The slow first frames on macOS (1.2 to 2.4 s) and Windows (1.6 to 2.2 s), in a program started first,** are the cold
  start. The control, whose system answers at once, has the same.

### Recommendation: S-1, nothing changes in code

Checked against the criteria ruled before the numbers came in (P-2):
1. **No extra call:** met. Nothing changes.
2. **A silent system delays the first frame by a stated bound at most:** met.
   - On Linux the bound is about 200 ms, and it is iced's own read. snora adds no wait.
   - On macOS and Windows no silent case can be made on a runner, and the cold start, not the system, sets the first frame.
   - The book prints both, as measured.
3. **One reader:** met.
4. **What a person sees first, stated for each platform as measured:** the book paragraph below.

**Why not S-2.** Its own condition (P-2) was "only if Unit 0 shows the item then reaches `update` before the first frame".
- When the system answers at once, the item already does so, in 36 of 36 runs. S-2 has nothing to bring forward.
- It would change what a slow system does:
  - every first frame would wait up to a new bound;
  - "holds nothing up" (`system.rs:41-42`) and the book's sentence would become false (A-3);
  - on macOS and Windows, mundy's read has no working time limit (F-3), so snora would need a bound mechanism of its own.
- The gain would be the default frame avoided for systems that answer late but within the bound. That is not measured on
  any desktop, and seen on runners only with a stand-in portal on Linux.
- This is judged by gain, not by cost: the measured gain for a prompt system is nil.

**S-3 does not come back.** It was only for the case where S-1 and S-2 both fail, and S-1 does not.

### What S-1 prints, and when (A-3)

**No printed promise is withdrawn or changed in meaning.** Two places gain what was measured:
- **`guides/accessibility.md`, "The first item can be late":** "Which appearance the window's first frame showed was not
  measured" is replaced with the paragraph above, in short, with the limits.
- **`snora::system`'s rustdoc (`system.rs:39-40`):** "Your application is drawn with its own default from its first frame"
  is true of the code, but a reader may take it as "the first frame always shows the default". It becomes: give your
  application a default from its first frame, since it stands until the system answers; when the system answered first
  (every runner measured but one Linux run), that frame already shows the answer.
  - A documentation entry, not Changed: no behaviour and no promise changes.

**Timing:** both are made at the 0.74 cut if the owner rules before it, otherwise in the next minor.

**stikk** then receives one short answer, as P-3 and V-3 said. Our sentence to stikk ("may see the application's own
default for over half a second") was true for a slow system and is not borne out for a prompt one. The answer says so, with
the measurement and its limits. No book sentence was false (A-4 had already said the frame was not measured), so the
migration guide needs no re-check line.

**Q-4. Choose S-1, with the two texts above, at the 0.74 cut if ruled before it, and one answer to stikk?** **Suggest: yes.**

The options, as asked by the owner (2026-12-22):

| | Option | For | Against |
|---|---|---|---|
| **A** | **S-1, texts at the 0.74 cut** (recommended) | Meets all four criteria; the book stops saying "not measured" as soon as it can; one answer to stikk with a released page to point at | None found |
| B | S-1, texts in 0.75 | A smaller 0.74 cut | The book keeps "not measured" for a release with the numbers in hand; nothing gained by waiting |
| C | S-2, a bounded first read | Would replace the default with the answer for a system that answers late but within the bound | Nothing to bring forward for a prompt system (36 of 36); every silent system's first frame waits; "holds nothing up" becomes false (a Changed entry); macOS and Windows need a bound of snora's own |
| D | S-3, the window hidden until the answer | The default is never seen | An extra call for every application (fails criterion 1); ruled to return only if S-1 and S-2 both fail |
| E | Measure more first (a desktop session; finer macOS sampling) | Narrows the limits above | No desktop session on a runner, and none on this machine (no real windows); S-1's criteria are already met, and a short macOS default frame, if any, is one S-2 would not remove either (the item is already first) |

## The owner's ruling after Unit 0 (2026-12-22)

**Option A: "Accepted."** S-1, nothing changes in code. It was checked against the earlier rulings before it was put to the owner:
- **D-2's criteria and P-2:** S-1 meets all four. S-2's own condition is already true without it, and S-3 returns only if S-1 and S-2
  fail.
- **A-3:** no printed promise is withdrawn or changed in meaning. The rustdoc lines are a documentation entry, not Changed.
- **V-3 and P-3:** one answer to stikk, who asked, after this ruling. No re-check line: no book sentence was false (A-4).
- **Not by initial cost:** the shapes that change behaviour were set aside for their measured gain (none for a prompt system), not
  for their cost.

**What follows, all the architect's, at the 0.74 cut:**
- the accessibility guide's paragraph;
- `snora::system`'s rustdoc lines (`system.rs:39-40`);
- the answer to stikk, sent with 0.74.

**No dev-team unit:** RFC-156 moves to `done/` once these ship.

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
