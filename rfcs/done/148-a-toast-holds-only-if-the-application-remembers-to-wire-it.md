# RFC-148 — A toast is held only if the application remembers to wire it

**Status.** Done — shipped v0.70.0; the deprecated relay removed in v0.73.0, and what only it used in `snora-interaction` in v0.76.0. Accepted 2026-12-04 (owner): Q-1 yes, Q-2 yes (the two waiting variants are removed before the 0.69 cut),
Q-3 alongside 0.70.
**Raised.** 2026-12-04, from the dev team's second look at the open rulings
(`.git-exclude/review-request/open-rulings-2026-12-04/README.md` §4). The owner said yes to writing it on 2026-12-04
(`.git-exclude/tasks/architect/principles-check-2026-12-04.md`).
**Release target.** Ruled before the 0.69 cut, because it decides whether two variants on `main` are ever published.
Built alongside 0.70.
**Priority.** A keyboard or slow reader of an application that does not wire the holds loses toasts while reading
them, or before ever seeing them. That is most applications, judging by snora's own examples.

---

## The finding

- **Three holds keep a toast while the reader needs it:**
  - the pointer resting on it, and keyboard focus on its × (RFC-120);
  - waiting for room in a full stack (0.69, item T).

  All three work only if the application does three things:
  - passes `AppLayout::on_toast_attention(Message::ToastAttention)`;
  - routes that message to `Holds::attend`;
  - calls `Holds::sweep` instead of removing expired toasts itself.
- **Applications forget.** On 2026-12-04, three of snora's own five examples with toasts (`starter`, `rtl`,
  `workbench`) did not wire it. Their comments said "nothing is ever held". `starter` is the one adopters copy.
- **RFC-113 tried to steer by deprecation, and it did not work.** `Holds::sweep` satisfies the compiler with no
  wiring at all, so nothing warns.
- **The relay exists only to come back.** snora computes the attention, hands it to the application, and needs it
  handed straight back. The application adds nothing. Item T made the relay longer (`WaitingStarted` and
  `WaitingEnded` on `main`, unpublished), and round 3 had to make every release idempotent, because a rebuilt stack
  cannot know what was held.
- **The owner's philosophy, 2026-11-04:** no opt-in trap, and no two ways to do one thing. The relay is both.

## Where it should end up

**The toast stack keeps each toast's countdown itself. When it runs out, the stack publishes the toast's own
`on_dismiss` message: the message its × already publishes.**
- **The application does one thing,** which it already must do for the ×: remove the toast on its `on_dismiss`
  message.
- **There is no attention message, no `Holds`, no sweep and no tick.** Nothing can be forgotten, because nothing is
  asked.
- **All three holds become the stack's own state.** The pointer, the keyboard and waiting already live in the stack
  (item T's `ToastStack`). The countdown joins them.

## Proposal

**R-1. `ToastStack` keeps the countdown.**
- A toast's time runs only while it is shown, and nobody is on it, by pointer or by keyboard. When a hold ends, the
  whole reading time starts again: RFC-120's rule, unchanged.
- The stack wakes itself with `Shell::request_redraw_at` at the earliest deadline, so no application tick is needed.
- On expiry it publishes the toast's `on_dismiss` message, once. The application removes the toast as it does for
  the ×.
- **A rebuilt stack restarts every shown toast's time in full.** That is kinder than losing a hold, and it is the rule
  round 3 already chose for releases.

**R-2. One way only.**
- **Deprecated in the release that ships R-1:** `AppLayout::on_toast_attention`, `ToastAttention`, `Holds` and
  `Holds::sweep`, `Holds::attend`, and `Toast::is_expired`'s use as a sweep. Each note says the stack now does it,
  and that the application's `on_dismiss` handling is all that is needed.
- **Removed in the third minor after the one that deprecates them** (the versioning policy): deprecated in 0.70,
  removed in 0.73. *(Amended 2026-12-07 by the owner's 0.70 scope, `.git-exclude/tasks/architect/scope-0-70.md` Q-2. This said "at the next release
  that breaks anything anyway", a trigger nobody could date; one removal rule is the predictable one.)*
- **`Holds::sweep`'s and `Holds::attend`'s notes say first that they do nothing** ("Does nothing since 0.70: the
  stack keeps each toast's time. Delete the call."), so for the three minors they remain, no reader takes them to
  work (the same scope, Q-2's condition).
- **`WaitingStarted` and `WaitingEnded` are never published.** They are removed from `main` before the 0.69 cut, with
  `ToastReport`'s matching variants, and 0.69's CHANGELOG and migration guide no longer mention them.
- **Until R-1 ships, a waiting toast's time runs** for every application, as a squeezed toast's did in 0.68. That is
  no regression, and 0.69's book says so. The pointer and keyboard holds keep working for applications that wire the
  relay.

**R-3. `Holds::sweep` and `Holds::attend` do nothing from the release that ships R-1** (amended 2026-12-05). An
application that upgrades without editing still gets every hold the stack keeps: nothing can be forgotten.
- **The cost, named:** an application that expired toasts snora does not draw (its own widgets, or a queue it does not
  give the layout) through `sweep` alone has nothing expiring them, and its own tests that expire through `sweep` fail.
  The migration guide has a row for each.
- `subscription` keeps ticking until the application deletes it: making it inert could silently stop other work an
  application hangs on that tick.
- **Tests:** an application that still sweeps every tick keeps the toasts the stack holds, with the relay and without;
  one that both sweeps and handles `on_dismiss` sees each toast removed once.

**R-4. Keyboard route.** No new key. The × and its focus behave as now. A toast with keyboard focus on its × never
expires, whatever the application wired.

**R-5. The book and the tests.**
- **The book:**
  - `04-toasts.md` loses the wiring section. A toast's lifetime is described as the reader meets it.
  - `migration-0.6x-to-0.70.md` shows the lines an application deletes.
  - **The examples drop their wiring,** and `check-example-toast-wiring.sh` retires, as its header says.
- **Tests, each failing first:**
  - with no wiring at all, a toast with the pointer on it, with keyboard focus on its ×, or waiting in a full stack is
    not dismissed;
  - each is dismissed after its full reading time once released;
  - `on_dismiss` is published exactly once per expiry;
  - a rebuilt stack restarts the time;
  - a persistent toast never expires.

## Unit 0 (dev team, a measurement, no change promised)

1. **The wake-up:** does `request_redraw_at` wake an idle window at the deadline, on X11 and Wayland, both renderers,
   with the window unfocused, minimised and occluded? If a minimised window is not woken, does the toast then expire at
   the next redraw (late but correct), or never?
2. **The test rig:** can the headless rig advance time for the stack (a clock the tests control), or does the stack
   need an injectable clock? Say what each costs.
3. **Several windows:** each stack keeps its own countdown. Confirm nothing is shared.
4. **What is lost:** does any current application behaviour depend on the relay? For example, an application that
   logs attention or reads `created_at`. Search snora's examples, and say what the adopters' letters show.

## Questions for the owner (after Unit 0)

- **Q-1. The direction: the stack keeps the countdown, and the relay is deprecated.** **Suggest: yes.** The other way
  (make the relay loud, as RFC-113 tried) keeps an opt-in trap and two ways.
- **Q-2. The 0.69 variants.** **Suggest: remove `WaitingStarted` and `WaitingEnded` before the 0.69 cut.**
  - 0.69 then ships item T's stack, and a waiting toast's time runs, as in 0.68 (R-2).
  - The other way publishes two variants in 0.69 that 0.70 deprecates: the churn the owner's philosophy rules out.
  - **The cost is plain:** in 0.69 a transient toast can expire while waiting, as it could while squeezed in 0.68.
    Any toast a reader must not miss is `persistent()`, and every error is by default.
- **Q-3. When.** **Suggest:** alongside 0.70, after RFC-147.

## Correspondence

None now. The release news for the release that ships R-1 says which lines every application can delete. That is the
one change every adopter with toasts will see.
