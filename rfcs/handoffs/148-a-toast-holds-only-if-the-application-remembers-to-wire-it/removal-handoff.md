# Handoff: RFC-148's relay is removed (0.73)

**For:** the dev team.
**From:** the architect, 2026-12-15.
**Ruled by:**
- the versioning policy (owner, 2026-11-08): a deprecated item is removed in the third minor after its deprecation;
- the 0.70 scope, Q-2 (owner, 2026-12-07);
- the 0.73 scope, Q-1 (owner, 2026-12-15): 0.73 is RFC-150 and this removal, and is cut as soon as this lands.

**The dev team can start now.** Nothing else waits on this, and this waits on nothing.

---

## 1. What goes

The items deprecated in 0.70.0, each of whose notes says "Removed in 0.73.0":

| Crate | Item |
|---|---|
| `snora-core` | `AppLayout::on_toast_attention` (the method) **and the public field of the same name** |
| `snora-core` | `ToastAttention` |
| `snora-core` | `Toast::with_created_at`, `Toast::is_expired` |
| `snora` | `toast::subscription` (the tick) |
| `snora` | `toast::Holds`, with `Holds::attend` and `Holds::sweep` |

**About the field `AppLayout::on_toast_attention`:**
- It was never `#[deprecated]` itself.
- Its type names `ToastAttention`, so any code that touched it has been warned since 0.70.
- It cannot outlive the type. Remove it with the method, and say so in your README.

**What stays: `Toast::created_at`.**
- It is data an application may read, for example to show a toast's age, and `Toast::new` still sets it.
- **Change its doc:** remove "Only the deprecated `Toast::is_expired` reads it". It should say plainly that snora does
  not read it.

## 2. Everything that names them, besides the items

From `git grep` on `origin/main` at `a5295cf`. Re-run it yourself: the list is a start, not a guarantee.
- **Source comments and allowances:**
  - `snora-core/src/layout.rs`'s module-level `#![allow(deprecated)]`, and `lib.rs`'s;
  - `snora/src/toast.rs`'s module doc and its `#![allow(deprecated)]`, and `snora/src/lib.rs`'s;
  - `snora/src/render.rs:355`, which reads the field;
  - `snora-interaction/src/control.rs:465` and `toast_stack.rs:156`.
  - **Every `#[allow(deprecated)]` that existed only for these items goes.** One that also covers `Control::on_key`
    stays, because that removal is 0.74's.
- **The clippy-claims allowance:**
  - `toast::subscription` is one of the two allowed callers of `iced::Subscription`, in
    `scripts/clippy-claims/clippy.toml`.
  - Remove it, and the comments that name it: `ci.yaml:82`, `crates/snora/Cargo.toml:19`, and `snora/src/system.rs:52`,
    `:156` and `:165`.
  - `:165`'s reason string says "the only one besides the toast sweep". After this, it is the only one.
  - **Show that the step still fails** on a planted `iced::Subscription::run` outside the allowed function.
- **Tests:**
  - `public_signature_guard.rs`: its own doc (around line 1988) says this half fails at the removal, and the three
    names move to `REMOVED`. Do exactly that, and add the others you remove to `REMOVED` too.
  - `public_fields.rs`, `toast_countdown.rs`, `toast_overflow.rs`, `toast_close_button.rs`, `covered_pointer.rs`,
    `focus_follows_removal.rs`.
- **The book:**
  - `getting-started/04-toasts.md`;
  - `reference/vocabulary.md`, `reference/architecture.md`;
  - `contributing/api-freeze-review.md`, `contributing/versioning-policy.md`.
- **Left as written:** every old migration guide (`migration-0.41-to-0.42.md` through `migration-0.71-to-0.72.md`),
  released CHANGELOG entries, and the RFCs. They describe the releases they were for.

## 3. Tests: lose nothing that still has a subject

- **A test whose subject is a removed item is deleted.** An example is a test that `sweep` does nothing. List each one
  in the README with one line on why.
- **A test that used a removed item only as setup is rewritten without it,** and keeps its claim. An example is
  `with_created_at` used to age a toast.
  - Show each rewritten test still able to fail, failing-first, from a named backup restored with `cp` then `touch`,
    and checked with `sha256sum -c`.
  - **A rewrite that can no longer fail is a finding.** Report it; do not drop it quietly.
- **The guard:** show it failing with one removed name planted back as a public item, then passing once removed.

## 4. CHANGELOG, and the migration notes

- **The CHANGELOG:** under `[Unreleased]`, a `### Removed` entry naming the items. Each gets its replacement in a few
  words; most are "delete the call". This is a break, so say so.
- **The migration guide is mine at the cut.** In your README, give a short table: each item, what an application
  writes instead, and whether it was a no-op since 0.70.

## 5. Gates and landing

- **Gates:** every command of every `ci.yaml` job, as for RFC-150 Unit 1, with the summary lines recorded. This
  includes:
  - the default-features step;
  - MSRV `--locked`;
  - `mdbook test`;
  - the clippy-claims step.
- **wgpu:** the touched targets on one thread, under `flock`. CI runs the rest.
- **Commits:** every pushed commit must compile on its own. Fold any fix into the commit that needs it before pushing.
- **The review:** send it for review first, with `.git-exclude/review-request/rfc148-relay-removal/README.md` as the
  entry point.
- **The landing, after approval:**
  - rebase on `origin/main`, then `git log origin/main..HEAD`, then `git push origin HEAD:main`;
  - give the SHA and CI's two wgpu times in a "Landed" section.
  - **If a permission check refuses the push, cite the owner's authorization in the README:** of 2026-11-18, that the
    dev team may commit and push what it makes once approved. Then retry.
- **Keyboard:** no control is added or changed.
