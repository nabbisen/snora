# RFC-154 — snora chooses every application's executor

**Status.** Done — shipped v0.74.0. **Decided after Unit 0 (owner, 2026-12-19): "Yes." to Q-K1 to Q-K3: snora keeps `tokio`, on purpose, and says
so.** P-1 and P-2 are withdrawn; Q-1', Q-2 and Q-3 fall with them. K-1 and K-2 are made in the book, the README and
`Cargo.toml`'s comment, and K-3 on the ROADMAP, in one architect commit. No crate's code or features change, there is
no notice, and the RFC moves to `done/` at the 0.74 cut.
**Accepted 2026-12-19 (owner), as amended: "Yes. Approved."** Q-1 (amended), Q-2 and Q-3 as suggested.
Unit 0: `rfcs/handoffs/154-snora-chooses-every-applications-executor/unit0-handoff.md`. Proposed 2026-12-19 (architect). **Amended 2026-12-19** after the owner's review ("almost approved"): P-1
and Q-1 narrowed, P-2's notice widened. See "Amended after the owner's review".

**Raised.** The owner's 0.74 scope (Q-5 and its amendment A-5, 2026-12-16):
- `tokio` has been owed a decision since 0.73 removed its only user;
- the RFC is short and written early in 0.74, so that it can be ruled before the cut;
- the quiet break is measured before anything is announced.

**Release target.**
- **Unit 0, a measurement:** during 0.74, before the cut.
- **The notice:** in the 0.74 guide and letter, if this is ruled and Unit 0 is reviewed by the cut. Otherwise 0.74
  carries only the advice that is true either way, and the notice moves to 0.75.
- **The change:** in the third minor after the notice. That is 0.77 if the notice is in 0.74.

---

## The findings

Read on `main` at `37241a5`, 2026-12-19, from snora's `Cargo.toml` and iced 0.14.0's source.

**What snora enables.** snora's own `iced` line is `default-features = false, features = ["tokio", "web-colors",
"crisp"]`. iced's defaults, `thread-pool` among them, come through snora's default-on `iced-default` feature (RFC-112).

**How iced picks an executor** (`iced_futures-0.14.0/src/backend/default.rs`): **`tokio` if it is on, else `smol`, else
`thread-pool`, else none.** With none, nothing a task or a subscription starts is ever polled. Cargo features only add
up, so snora's `tokio` decides for every application:
- **It overrides an application that chose `smol`,** because `tokio` comes first.
- **It replaces iced's own default, `thread-pool`,** for every application.
- **It costs every application the `tokio` crate,** used or not. The build time and size of that are not measured.

**What snora uses it for: nothing, since 0.73.** Its only user, `toast::subscription` (`iced::time::every`), was removed
in 0.73.0, as `Cargo.toml:92-96` records.
- **One part of snora needs *an* executor, and only one:** `snora::system::appearance_changes()`, an
  `iced::Subscription::run` stream, which nothing polls without one. It is behind the opt-in `system-appearance` feature.
  Nothing else in snora's crates or examples starts a future (`Subscription::run`, `Task::perform`, `Task::future`,
  `time::every`: one hit, `system.rs:168`).
- **It does not need `tokio`.** The reader is mundy's stream on `async-io`, which runs its own reactor
  (`crates/snora/Cargo.toml:123-144`).

**What an application loses if snora stops enabling `tokio`.** Read from iced's source, and not yet run:

| what the application does | without `tokio` of its own | kind |
|---|---|---|
| calls `iced::time::every` or `repeat` | the function does not exist: `iced/src/time.rs` re-exports it only with `tokio`, `smol` or wasm | **loud:** a compile error |
| awaits a `tokio` API (a timer, a socket) inside a `Task` | the future runs on `thread-pool`, where there is no `tokio` reactor; `tokio` panics when it is first polled | **quiet:** at run time |
| turns iced's defaults off (snora's `iced-default` off) and names no executor | **corrected after acceptance:** iced does not build. `iced-0.14.0/src/lib.rs:487-497` is a `compile_error!`: "No futures executor has been enabled! You must enable an executor feature. Available options: thread-pool, tokio, or smol." (This row first said nothing is polled.) | **loud:** a compile error that names the fix |
| follows the quick start | nothing: it already names `tokio` on its own `iced` line (`README.md:73`, `getting-started/01-install.md:13`) | none |

**Two of the four are quiet, and one is snora's own subscription.** So removing `tokio` alone would trade a hidden choice
for a hidden silence.

---

## Proposal

### P-1. snora asks for an executor only where it uses one, and only the one that gives way

- **snora's `iced` line names no executor:** `["web-colors", "crisp"]`.
- **The `system-appearance` feature asks for `iced/thread-pool`,** because `appearance_changes()` needs one to run.
- **`thread-pool` is the last choice in iced's order.** It gives way to any executor the application names (`tokio` or
  `smol`), and it is there when the application names none.
- **The rule, which nobody can misunderstand:** *snora asks for an executor only with the feature that uses one, and
  only the one that gives way to yours.*
- **What it closes:** the `smol` override. *(It also said "and the silent case for snora's own subscription", which does
  not exist: see "Found after acceptance".)*
- **What it leaves to the application, as iced does:** one that turns iced's defaults off and names no executor has
  none for its own tasks. That is what RFC-112 gave back: what the application turns off stays off.
- **What it costs:** nothing new. `thread-pool` is iced's own default, already in the build through `iced-default`.

### P-2. When, and how it is announced

- **The change ships in the third minor after the notice:** 0.77 if the notice is in 0.74. That is the deprecation
  rule's distance; a Cargo feature cannot carry `#[deprecated]`.
- **The notice says, in one line each:**
  - if your code calls `iced::time::every` or `repeat`, or awaits a `tokio` API inside a task, name `tokio` on your own
    `iced` line now: `iced = { version = "0.14", features = ["tokio"] }`;
  - if you turned iced's defaults off (`iced-default` off on snora, `default-features = false` on `iced`), name an
    executor on your own `iced` line now: `thread-pool`, `tokio` or `smol`;
  - from 0.77 snora no longer enables `tokio`. It names no executor, except `thread-pool` with `system-appearance`, which
    gives way to yours.
- **Where the notice is printed, so that a team we do not write to can find it:** the CHANGELOG's *Deprecated* section,
  with the release that makes the change (the governance rule for anything announced for removal), the 0.74 guide, and
  the install page.
- **The quick start keeps `features = ["tokio"]` until 0.77,** so an application started before then does not come to
  rely on what snora is about to stop enabling. **At 0.77 it drops it:** `iced = "0.14"`. A new application then pays
  for no runtime it does not use (*less is more*).
- **The 0.74 letter carries the notice**, which is already ruled to go to every team, at no extra correspondence.
  - knotra names `tokio` on its own line (`threat-model.md:209`), so it is unaffected.
  - The other teams' lines are not recorded. The letter asks nothing of them: it gives the one line.

### Unit 0: the measurement (dev team, during 0.74)

A scratch application outside the workspace, with its own target directory. No real window: the executor and the
features are read directly.

- **M-1, which executor each feature set picks:** `std::any::type_name` of iced's default executor for
  - snora today (`main`) alone;
  - snora today, with the application naming `smol`;
  - snora with P-1, alone (`iced-default` on);
  - snora with P-1, with the application naming `tokio`, then `smol`;
  - snora with P-1, `iced-default` off and `system-appearance` on, the application naming no executor (`thread-pool`
    is expected);
  - the same with `system-appearance` off (none is expected, as iced alone gives).
- **M-2, the quiet break, run:** a future awaiting `tokio::time::sleep`, spawned on the executor P-1 gives.
  - Record what happens: the panic's message, and whether it takes down the application or only that task.
  - Then show that the one line (`tokio` on the application's own `iced`) makes it run.
- **M-3, no executor at all (corrected after acceptance):** build the scratch application with iced's defaults off,
  snora's `iced-default` off, and no executor named. Quote iced's compile error. Then show that one word
  (`thread-pool` on the application's own `iced`) builds it, and that a `Subscription::run` stream of its own is polled.
- **M-6, snora's own builds:** every `cargo` build, test or check in `.github/workflows/` and `scripts/` that turns
  `iced-default` off. Each must still name an executor once snora's `tokio` is gone. Read on `37241a5`, every one of
  them includes `iced-default` (`ci.yaml` 178-218 and 248, `check-design-additive.sh` 45-46), and
  `check-dependency-edges.sh` only runs `cargo tree`. List them mechanically, and confirm.
- **M-4, the loud case:** the compile error of `iced::time::every` without `tokio`, quoted.
- **M-5, the cost:** the quick-start application's clean build time (three runs each, as a range) and release binary
  size, with snora's `tokio` and with P-1's `thread-pool`. Same machine, same toolchain, both through the heat guard.
- **Never touch the owner's settings.** No D-Bus, dconf or portal is read or written. M-3 uses a stream of its own,
  not the appearance reader, for exactly that reason.

**What Unit 0 can change:** if M-2 or M-3 shows a break this RFC did not foresee, or M-5 shows that keeping `tokio` costs
almost nothing, the architect brings it back to the owner before anything is announced.

---

## Amended after the owner's review (2026-12-19)

The owner: "Your suggestions are almost approved. Verify carefully each of them matches my fundamental philosophy."

- **Q-1 was wrong in one way, and is amended.**
  - Only `snora::system::appearance_changes()` runs a future. It is behind the opt-in `system-appearance` feature
    (`crates/snora/Cargo.toml:89`), and nothing else in snora's crates or examples starts one.
  - The first P-1 put `thread-pool` on snora's common line. That gives an executor to every application, including the
    many with no use for one. An application that turned iced's defaults off could not turn it off.
  - That is the inert opt-out that RFC-112 removed, and *less is more* fails as well.
  - **Amended:** the common line names no executor, and `system-appearance` asks for `thread-pool`.
- **Q-2 holds. Its notice is widened in two ways.**
  - *Safe* asked that a run-time break be "impossible to miss". A letter reaches only the teams we write to, so the notice
    is also printed in the CHANGELOG's *Deprecated* section with the release that makes the change, and on the install
    page.
  - The notice gains the line for an application that turned iced's defaults off: name an executor. With the amended
    P-1 it no longer gets one from snora.
  - The `tokio` panic is at run time, but not silent. It names the missing runtime when the future is first polled,
    and M-2 records its exact words.
- **Q-3 holds.** The quick start keeps `tokio` until the change, so nothing new comes to rely on what is about to go.
  At 0.77 it drops it: `iced = "0.14"`, whose defaults include `thread-pool`.

## Found after acceptance (2026-12-19)

**The silent case does not exist.** Found by the architect while writing Unit 0's handoff, after the owner approved
the RFC as amended.
- iced 0.14 refuses to build with no executor. Its `src/lib.rs:487-497` is a `compile_error!` that names the three
  options.
- So an application that turns iced's defaults off and names no executor is told so when it builds. Nothing runs
  silently unpolled.
- The table's third row is corrected in place, and M-3 measures the compile error.

**What this changes, and what it does not:**
- **It does not make the approved Q-1 unsafe.** With `thread-pool` asked for by `system-appearance`, every case is
  still loud or works.
- **It removes Q-1's reason for that one request.** The amendment's `thread-pool` with `system-appearance` was there to
  close the silent case. Without it, an application that uses `system-appearance`, turns iced's defaults off and names
  no executor is stopped by iced's own error, which names the one word to add.
- **So the simpler rule is available:** *snora names no executor at all. iced requires the application to have one,
  and says so when it builds.* Fewer exceptions (*less is more*). It is also the rule nobody can misunderstand, because
  there is nothing of snora's to learn.
- **snora's own builds are unaffected either way** (M-6, read on `37241a5`). Every build that turns `iced-default` off
  turns it back on, or only runs `cargo tree`.

**Q-1' (new, for the owner): snora names no executor at all.** That drops the amendment's `thread-pool` with
`system-appearance`. **Suggest: yes,** subject to Unit 0's M-3 quoting the error from a real build. Until it is
ruled, the approved Q-1 stands, and Unit 0 measures both.

## After Unit 0 (2026-12-19): brought back to the owner

Unit 0 measured on `0ee4f3c` (review request `rfc154-unit0`, accepted as a measurement). It met this RFC's own clause:
"if M-2 … shows a break this RFC did not foresee, or M-5 shows that keeping `tokio` costs almost nothing, the
architect brings it back to the owner before anything is announced". **Both happened.** Nothing is built or
announced.

**What was measured:**
- **U-1, the break the RFC did not foresee (M-2).** On `thread-pool`, the executor an application lands on without
  `tokio`, **each task that panics kills one worker thread for good**.
  - Measured with a `tokio` timer and with a plain panic that involves no `tokio`.
  - The cause, confirmed in the source: `futures-executor-0.3.34` `thread_pool.rs`'s worker loop calls `task.run()` with
    no `catch_unwind`, and nothing respawns the worker. iced catches nothing either.
  - On a 32-CPU machine, plain futures still ran after 8 panics and not after 64. **Pinned to one CPU, the pool was dead
    after the first.**
  - After that, **every task and every subscription of the application stops, with no message.** The window stays
    open, and the application no longer updates.
  - `tokio` and `smol` survived 1256 panics each.
- **U-2, the cost (M-5).** Keeping `tokio` costs an application **one crate** (`tokio` itself: 241 against 240),
  **0.4 MB of a 23 MB release binary (1.7 %)**, and **no measurable build time** (20 to 25 s active either way, with
  overlapping CPU times).
- **U-3 (M-3).** No executor at all is iced's compile error, from a real build: Q-1' is safe.
- **U-4 (M-1).** Today snora's `tokio` overrides an application that names `smol`: confirmed.

**Weighed again against the principles:**
- **Safe, robust: this now decides it.** Every snora application that names no executor runs on `tokio` today.
  - The change would move it to an executor where a panicking task, which is a bug and will happen somewhere, quietly
    takes the application's async work down with it, after a handful of panics, or after one on a small machine.
  - The reader sees an application that has stopped responding, and is given no message. An elder or low-vision
    reader cannot tell why.
  - That is a worse failure than the one this RFC set out to remove.
- **Less is more, not by initial cost:** what the change saves is one crate and 1.7 %. That was the RFC's third reason,
  and it is gone.
- **Nobody can misunderstand:** the real defect is that snora's choice is *hidden*. Saying it, with its reason, fixes
  that. Removing it is not needed.
- **What keeping it still costs:** an application cannot choose `smol` (U-4). No application has asked for it. Under the
  2026-11-28 ruling (protective steps need a trigger), it is recorded with its trigger, not acted on.

**Suggested, in place of the change (P-1 and P-2 are withdrawn if the owner agrees):**
- **K-1. snora keeps `tokio`, on purpose, and says so.**
  - The install page, and the comment on snora's `iced` line, say three things:
    - snora runs every application on iced's `tokio` executor;
    - why: a task that panics does not stop the application's other work, which on iced's `thread-pool` it does
      (measured, RFC-154);
    - what it means: `iced::time::every` is available, and another executor cannot be chosen.
  - The `Cargo.toml` comment's "The feature stays for now … to be decided on its own" becomes that statement.
- **K-2. The quick start drops `features = ["tokio"]`:** `iced = "0.14"`.
  - Once snora states that it supplies `tokio`, the line says the same thing in a second place, which is *less is more*
    and one way.
  - An application that awaits `tokio` APIs of its own may still name it, and nothing changes for it.
- **K-3. The `smol` override is recorded on the ROADMAP's "Wanted, not scheduled" table,** with its trigger: the first
  application that needs an executor other than `tokio`. The form is then a default-on feature that carries `tokio`
  (the RFC-112 pattern), decided then.
- **No notice, and no line in the 0.74 letter:** nothing changes for any application. The letter already goes for the
  text input; adding a line about something that does not change would fail the correspondence bar.
- **What K-1 and K-2 are:** a book and comment change, made by the architect. snora's code and features do not change,
  and nothing reopens.

**Questions for the owner:**
- **Q-K1. Keep `tokio`, on purpose, stated with its reason; P-1 and P-2 withdrawn.** **Suggest: yes.**
- **Q-K2. The quick start drops `features = ["tokio"]`.** **Suggest: yes.**
- **Q-K3. The `smol` override recorded as a deferral with its trigger.** **Suggest: yes.**

Q-1' is then moot, and Q-2 and Q-3 (the timing and the quick start until the change) fall with P-2.

## The owner's ruling after Unit 0 (2026-12-19), checked against earlier rulings

**"Yes."** to Q-K1, Q-K2 and Q-K3.

- **RFC-112's rule does not cover the executor, and the record says so.** The rule is: "a feature that decides how snora
  draws is snora's; a feature that decides what draws, or where it runs, is the application's".
  - `tokio` decides neither. It decides whether an application keeps working after one of its tasks panics.
  - So it is not kept by RFC-112's rule. It is kept by this ruling, as a promise snora makes, and
    `scripts/check-workspace-iced-features.sh` and `Cargo.toml` say so in those words.
  - The route back to RFC-112's form, a default-on feature an application can turn off, is K-3's deferral.
- **Predictable:** nothing changes for any application, so there is no notice. The 0.74 letter carries no line about it
  (the correspondence bar).
- **Less is more:** the quick start loses a line that only repeated what snora supplies.

## Questions for the owner

- **Q-1 (amended). snora stops enabling `tokio`, and asks for `thread-pool` only with `system-appearance`,** the one
  feature that runs a future. **Suggest: yes,** subject to Unit 0.
- **Q-2. The change ships in the third minor after the notice:** 0.77 if Unit 0 is reviewed before the 0.74 cut, and
  otherwise 0.78. **Suggest: yes.**
- **Q-3. The quick start keeps `tokio` until the change, then drops it.** **Suggest: yes.**

**Alternatives weighed:**
- **Keep `tokio` for good, and say so in the book.** That is honest, but snora goes on choosing, and overriding, an
  executor it does not use. *Not suggested.*
- **Drop `tokio` and name nothing.** *First not suggested,* for a silent case that does not exist: see "Found after
  acceptance" and Q-1'.
- **Name `thread-pool` on snora's own line, for everyone** (this RFC's first Q-1). It would put an executor in every
  application, used or not, and an application that turned iced's defaults off could not turn this one off. That is the
  inert opt-out RFC-112 removed. *Withdrawn.*
- **Change it in 0.74 or 0.75, without the three minors.** A run-time break with too little notice. *Not suggested.*

---

## Review against snora's principles

- **Nobody can misunderstand:** one rule. snora asks for an executor only where it uses one, and the application's
  choice always wins.
- **Safe:** the quiet break is measured before it is announced (A-5). It is announced three minors ahead, with the
  one line that prevents it, in the CHANGELOG as well as the letter. The case of no executor at all is iced's
  compile error, which names the fix.
- **Predictable:** the version is named (0.77, or 0.78), by the deprecation rule's distance.
- **Less is more:** an application pays for no runtime it does not use. snora asks for nothing on its common line, and
  for iced's own default only with the feature that needs it.
- **No hasty decision, not decided by initial cost:** nothing forces the change. It is decided because snora's choice is
  hidden and overrides the application's own.
- **Correspondence cost:** none extra. The notice rides on the 0.74 letter, which is already ruled.
- **Earlier rulings, checked:**
  - RFC-112 (what a consumer turns off must stay off): kept. The first Q-1 broke it for `thread-pool`, and the
    amendment is that correction.
  - A-5: followed. Measure first, name the exact version, and if not ruled by the cut, give only the advice.
  - The 0.42 guide's "structurally required" was true then, and 0.73's removal ended it. The record stays as it is.
