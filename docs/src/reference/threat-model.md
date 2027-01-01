# Threat model

What snora's attack surface is, and — equally — what it is not.

If you are reporting a suspected vulnerability, see
[SECURITY.md](https://github.com/nabbisen/snora/blob/main/.github/SECURITY.md).

## What snora is, in security terms

**A library, linked into your application's process.** Its own code has no
network client or server, no persistence, no IPC, no child processes, no
credentials, and no privilege boundary of its own. It renders what your
application hands it and returns an `iced::Element`.

**One kind of IPC does reach your process through snora, on Linux:** a D-Bus
read of the desktop's color scheme. iced's `linux-theme-detection` makes it at
start, and snora's default build turns that feature on. snora's opt-in
`system-appearance` feature makes the same kind of call for the color scheme
and the contrast setting while the application runs. Leaving both off removes
it; see [Supply chain and release](#4-supply-chain-and-release).

That makes most of the usual categories inapplicable, and this document
says so rather than inventing risk to fill a template. **There is one
category that is not inapplicable**, and it is the reason this page
exists.

## 1. UI integrity — the category where our bug becomes your vulnerability

**snora composes the overlay z-stack and decides which layer receives
pointer input.** Your application does not do this; we do. So a defect in
containment is not a cosmetic bug in a framework — it is a security-relevant
defect in every application that trusts the framework.

**This is not hypothetical.** Release 0.41.0 fixed four places where
snora did not contain pointer input it was documented to contain. The
consequence, stated in that release's migration guide:

> A modal that does not block input is a UI-integrity issue: a
> confirmation dialog could be bypassed by clicking through it to the
> control it was meant to be guarding.

An application showing *"Delete everything? [Cancel] [Confirm]"* over a
page containing a **Delete** button relies on the dialog to stop a click
reaching that button. That reliance is reasonable, it is what the
documentation promises, and for four surfaces it was not true.

**What we do about it now:**

- Every containment claim in
  [overlay interaction semantics](overlay-interaction-semantics.md) records
  the tests that fail if the engine stops obeying it.
- The containment assertions are *negative* — they assert input is
  **blocked**, not merely that content is reachable.

**What this means for you.** If your application guards a destructive
action behind a snora overlay, that guard is only as good as our
containment. Treat a snora upgrade that touches overlay composition as
worth re-testing those flows — the migration guides flag when one does.

## 2. The application → snora boundary

**Almost everything you pass us is inert.** `Element`s are rendered,
strings are drawn. There is no evaluation, no template expansion, no
deserialisation of caller input.

**One exception, and it is a real one.**
[`Icon::Svg`](../guides/icons.md) takes a `std::path::PathBuf`. iced reads
that file from disk at render time and parses it as SVG.

**snora validates neither the path nor the file.** For an `assets/`
directory you ship, that is exactly right. If the path or its contents can
come from somewhere you do not control — a plugin directory, a theme a
user installs, anything downloaded — **the trust boundary is yours**, and
you are handing a filesystem read and an XML parser something you did not
write. snora adds no sandbox, no path restriction, and no size or
complexity limit beyond the SVG renderer's own.

The guide says this at the call site too, because a type signature that
takes a `PathBuf` does not tell you which of the two situations you are in.

## 3. The snora → dependency boundary

**About 270 third-party packages** reach an application on Linux under `--all-features`, and about 400
across every platform (273 and 401 at 0.74.0, counted with `cargo tree --workspace --all-features -e normal,build`,
then `--target all`; snora's own crates left out). snora contributes a small
fraction of the code that ends up in your binary; `iced`, `wgpu` and the
SVG stack contribute most of it.

We do not audit those by hand, and a page claiming we did would be worth
nothing. What we do is stated in
[the supply-chain section](#4-supply-chain-and-release) below.

**Zero `unsafe`.** snora's own six crates contain no `unsafe` code, and
every one of them carries `#![forbid(unsafe_code)]` — so this holds
**by mechanism, not by habit**: an `unsafe` block anywhere in
snora's own source fails to compile, rather than passing review unnoticed.
**The attribute itself is held by a test too:**
`crates/snora/tests/forbid_unsafe_guard.rs`'s
`every_publishable_library_crate_forbids_unsafe_code` fails if a
publishable library crate's `lib.rs` loses it.

Our dependencies contain a great deal of `unsafe`, as any GPU-backed
renderer must.

## 4. Supply chain and release

**Publishing does not go through a laptop.** Since 0.42.0, releases are
published by `release.yaml` on a signed tag push, authenticating to
crates.io with **Trusted Publishing (OIDC)**. There is no long-lived
registry token in this repository or in its secrets.

Before any upload the workflow refuses if the tag disagrees with
`[workspace.package].version`, or if the tagged commit has no completed,
successful CI run. Both refusals have been demonstrated firing.

**The release path's own dependencies are pinned, and the tag's signature is checked.** Each guard names what checks it:

- **Every GitHub Action is pinned to a full commit SHA,** with its release in a comment. A tag or a
  branch can be moved to other code; a commit cannot. `scripts/check-action-pins.sh` refuses any
  `uses:` that is not a 40-hex SHA with a comment, in the Workflow lint workflow, on every push.
- **No third-party action installs Rust.** `scripts/install-rust-toolchain.sh` runs `rustup`, which
  GitHub's runners ship, so the job that publishes runs one third-party action only: crates.io's own
  login step, pinned.
- **Every workflow declares its permissions,** read-only unless a job states more. The same script
  checks that each workflow declares them.
- **The publish job refuses a tag that the release key did not sign.** `scripts/check-tag-signature.sh`
  verifies the annotated tag against the public key in `.github/release-signing-key.asc`, before
  anything is installed. Its self-test runs in Workflow lint on every push, so `gpg` is proven on the
  runner before a release depends on it.
- **The pins are kept current** by Dependabot, for Actions only: one grouped pull request a month. Each new SHA is
  checked against its release tag in the action's own repository, and the pull request is merged only after that
  review and a green CI run. Nothing merges automatically.

**What these do not stop.** The checks run from the tagged commit's own files. So someone who can push
to this repository could weaken a check in a commit, then tag that commit, and they would still need
the signing key. Today one account has write access, the maintainer's. GitHub's "require SHA pinning"
and "Immutable releases" settings would add a platform-level lock. **They are deferred, with their
triggers** (a second account with write access, a release tag moved or deleted, or files attached to a
release), in the ROADMAP's ["Wanted, not scheduled"](https://github.com/nabbisen/snora/blob/main/ROADMAP.md#wanted-not-scheduled). The crates themselves need no
setting: crates.io never lets a published version be replaced.

**Advisory scanning:** the `supply-chain` workflow runs `cargo-deny`
weekly over the resolved `--all-features` graph — the same graph the
rest of CI builds. Advisories are fatal; licences, bans and
sources are reported without failing. The scanner is pinned to an exact
version and checksum-verified before it runs (a `cargo-deny` already
installed is used only when it is that version, and then as it is, not
checksum-verified), and it refuses rather
than reporting clean when it cannot be obtained or when the advisory
database cannot be fetched: an unscanned graph is not a clean one.

**One accepted advisory is memory corruption on the default rendering path, and not an unmaintained crate:**
`RUSTSEC-2026-0253`, a use-after-free in `lru`'s `LruCache::pop()` when a stored key's `Drop` panics. We cannot fix it:
`cryoglyph` 0.1.0, its only release, asks for `lru ^0.16`, which cannot admit the patched 0.18.2. It is reached through
`cryoglyph → iced_wgpu → iced_renderer → iced`.

**What the gate scans, and what it therefore cannot tell you.**
`cargo-deny` scans the **resolved dependency graph**, not `Cargo.lock`.
Those differ: a lockfile can carry entries for dependencies that no target we build ever compiles. **A lockfile-based scanner
such as `cargo audit` may therefore report an advisory that this document does not list.** That is not a disagreement between the
tools; it is the difference between *"is this compiled into anything we ship"* and *"is this named in the lockfile"*. Ours is the
first, and every count in this section is scoped to it.

**Your graph is a superset of ours, so this list can never be complete
for you.**

- **Feature selection.** snora declares `iced` with `default-features = false` and `features = ["tokio", "web-colors", "crisp"]`,
  and passes iced's defaults through its own `iced-default` feature. If you turn on more of iced's features, you resolve packages
  we never see: `image` brings `exr` and `rayon-core`, which are not in snora's lockfile at all.
- **Your own direct dependencies.** A crate that reaches snora only through a path we do not compile may be a first-class
  dependency of yours.

**So treat what follows as a description of snora's graph and not as a
bound on yours.** The reliable act is running a scanner against your own
graph; the reachability judgement that makes an advisory urgent or
negligible is a property of *that* graph, not of this page.

The scan is scheduled rather than per-push, and it is not a refusal in
`release.yaml`. Both are deliberate. Nothing reaches a consumer on a
push, so blocking pushes would cost real work for no protection; and an
advisory sometimes has no fixed version, so a workflow step that cannot
weigh severity or reachability would make snora unreleasable through no
fault of its own, and would be routed around the first time it was
wrong. The release-time decision is a human one, taken with the advisory
in front of the person taking it.

**What is accepted, and why.** Six **unmaintained-crate advisories, not vulnerabilities**, none with a published upgrade:

| Crate | Reached |
|---|---|
| `paste` | at build time, on macOS only in snora's own graph. Another dependency can bring it into an application's Linux graph |
| `rustybuzz` | at run time, on the SVG path (section 2) |
| `ttf-parser` | at run time, font parsing on the default text path |
| `zvariant`, `zbus_names`, `zvariant_derive` (`RUSTSEC-2026-0370` to `-0372`) | at run time, on Linux only, through iced's `linux-theme-detection` or snora's `system-appearance` (`mundy` → `zbus` 5). **Leave both features off to keep them out of your graph** |

Each has an `ignore` entry in `deny.toml` that states its reachability, why it is accepted, and the condition that retires it. The
gate runs with `--deny advisory-not-detected`, so an entry that stops matching the graph **fails the job and names itself for
deletion.** `scripts/check-dependency-edges.sh` holds that, with iced's defaults on, `system-appearance` adds no third-party crate.

**Four in the same tree were vulnerabilities, and they are fixed:** `RUSTSEC-2026-0724` (published 2026-12-26), and `-0740`, `-0741` and `-0752` (after
0.78.0). Before `zbus` 5.19.3 and `zvariant` 5.15.2, a program that may send to yours over D-Bus can cut it off from D-Bus, make it use up memory or
make it panic. `-0752` concerns only a program that offers a D-Bus service, which snora and iced do not. snora's lockfile has the fixed versions. **An
application has its own lockfile, and snora's does not change it:** on Linux, with iced's default `linux-theme-detection` or snora's
`system-appearance` on, run `cargo update -p zbus -p zvariant`.

`unpinned-build`, the weekly job that re-resolves the graph and fails if
it stops compiling, is the older mechanism and is not a substitute. It
watches upstream *movement*, not upstream *vulnerability*: a vulnerable version compiles too.

## Where this page was wrong

A threat model that quietly corrects itself is worth less than one that shows where it was wrong.

- **From 0.47.0 to 0.48.0 the advisory gate reported clean over a class it could not see.** cargo-deny's `unsound` setting leaves
  transitive dependencies out by default, which is every package snora has. A consumer found it by reading this page. The gate now
  refuses to run against a configuration that leaves an advisory class unset. It was hiding three advisories; two were fixed, and
  the third is `lru`'s, above.
- **Until 0.74 it said snora makes no IPC at all.** The D-Bus read described at the top is IPC.

## What snora does not defend

Stated so this document has a boundary, and so nobody reads an omission as
a claim:

- **Untrusted content you choose to render.** If you draw attacker-supplied
  text, we draw it. Length limits, escaping decisions and sanitisation are
  yours.
- **Rendering cost from pathological input.** A deeply nested SVG or an
  enormous string can make rendering slow. snora imposes no budget and has
  no timeout.
- **Your application's data, at rest or in transit.** snora never sees it
  leave the process.
- **Anything about the application's own authentication, authorisation, or
  session handling.** We render the UI; we do not know what it means.
- **Dependency behaviour at runtime.** We choose dependencies and watch for
  advisories; we do not sandbox them.

## Reporting

Privately, via
[GitHub security advisories](https://github.com/nabbisen/snora/security/advisories/new).
Acknowledgement within seven days, a fix or a clear timeline within thirty
days of acknowledgement. Full policy in
[SECURITY.md](https://github.com/nabbisen/snora/blob/main/.github/SECURITY.md).
