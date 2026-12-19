#!/usr/bin/env python3
"""Every workspace package that has tests is run by some CI test command (RFC-155 Unit 2, item 5).

The gap this closes: `examples/starter` had 7 tests, `cargo clippy --all-targets` compiled them, and no CI command ran them
(`grep -rn starter .github/ scripts/` found nothing); `examples/responsive_body` had the same gap before (`ci.yaml`'s step for it
records it). "A named step" had been forgotten twice, so the rule is a check, not another named step alone.

What it does, in two parts:
  1. **The commands.** Every `cargo test` command in `.github/workflows/*.yaml` (a command is what lies between `;`, `&&`, `||`, `|`
     or a line end, after `\\` continuations are joined) names packages with `-p` or `--package`, or all of them with `--workspace`
     (less its `--exclude`s). A command **does not run** a package's tests if it has `--no-run` (it only builds them), `--doc` (only
     the doc-tests) or `--list` / `--ignored`-less listing after `--` (it prints the names and runs nothing). Everything else does.
  2. **The packages.** Every workspace member (`cargo metadata`) that no command runs is looked at for tests: first by reading its
     sources for a test attribute (`#[test]`, `#[tokio::test]`), then, for a package where one is found, by `cargo test -p P
     --all-features -- --list`, which is what counts. A package with tests and no command that runs it **fails the check**, by name,
     with its test count.

What it cannot see (so that it is not read as more): a command that names a package inside a shell variable or a loop
(`for p in ...; do cargo test -p "$p"`) is not read as naming it; a package whose tests are all `#[ignore]` still counts as having
tests (`--list` lists them), and so does one whose command runs a subset (`--test X`, `--lib`); that the command is run in a job that
runs on every push is not checked. A package with tests that is outside the workspace (the system-appearance probe) is not a member and
is not looked at.

    python3 scripts/check-tests-are-run.py            check this checkout (needs `cargo`)
    python3 scripts/check-tests-are-run.py --workflows 'DIR/*.yaml'   read the workflow files of another directory (to try a plant)
    python3 scripts/check-tests-are-run.py --selftest  check the command reader on text this program makes itself (no `cargo`)

Run from the repository root; set `CARGO_TARGET_DIR` as for any cargo command.
"""

import glob
import json
import os
import re
import subprocess
import sys

WORKFLOWS = ".github/workflows/*.yaml"


def commands(text):
    """The `cargo test` commands of a workflow's text, each as a list of words (shell quoting is not interpreted: a quoted word stays one)."""
    joined = re.sub(r"\\\s*\n\s*", " ", text)
    out = []
    for line in joined.splitlines():
        for piece in re.split(r"&&|\|\||;|\|", line):
            words = piece.split()
            # `run: cargo test ...` (a YAML key), or a bare command line inside a block scalar.
            while words and (words[0] in ("run:", "-") or words[0].endswith(":")) and "cargo" not in words[0]:
                words = words[1:]
            for i in range(len(words) - 1):
                if words[i] == "cargo" and words[i + 1] == "test":
                    out.append(words[i + 2 :])
                    break
    return out


def runs_tests(words):
    """Whether a `cargo test` command (the words after `test`) runs tests. `--no-run` builds them; `--doc` runs doc-tests only;
    `-- --list` prints names and runs nothing."""
    if "--no-run" in words or "--doc" in words:
        return False
    if "--" in words and "--list" in words[words.index("--") :]:
        return False
    return True


def packages_named(words, members):
    """The workspace packages this command runs: `-p`/`--package` (also `-pNAME`, `--package=NAME`), or all but the `--exclude`s
    under `--workspace` / `--all`."""
    before = words[: words.index("--")] if "--" in words else words
    named, excluded = set(), set()
    i = 0
    while i < len(before):
        w = before[i]
        if w in ("-p", "--package") and i + 1 < len(before):
            named.add(before[i + 1].strip("\"'"))
            i += 1
        elif w.startswith("--package="):
            named.add(w.split("=", 1)[1].strip("\"'"))
        elif w.startswith("-p") and len(w) > 2 and not w.startswith("--"):
            named.add(w[2:].strip("\"'"))
        elif w == "--exclude" and i + 1 < len(before):
            excluded.add(before[i + 1].strip("\"'"))
            i += 1
        i += 1
    if "--workspace" in before or "--all" in before:
        named |= set(members)
    return named - excluded


def run_packages(texts, members):
    """The set of members that some command in `texts` runs, and the command that did, for the report."""
    run = {}
    for text in texts:
        for words in commands(text):
            if not runs_tests(words):
                continue
            for p in packages_named(words, members):
                run.setdefault(p, "cargo test " + " ".join(words))
    return {p: c for p, c in run.items() if p in members}


TEST_ATTRIBUTE = re.compile(r"^\s*#\[\s*(?:[A-Za-z_][A-Za-z0-9_]*::)*test\b", re.M)


def has_test_attribute(package_dir):
    for root, dirs, files in os.walk(package_dir):
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        for f in files:
            if f.endswith(".rs"):
                with open(os.path.join(root, f), encoding="utf-8", errors="replace") as fh:
                    if TEST_ATTRIBUTE.search(fh.read()):
                        return True
    return False


def listed_tests(name):
    """How many tests `cargo test -p NAME --all-features -- --list` lists (what a run would run), and the exit status."""
    p = subprocess.run(
        ["cargo", "test", "-p", name, "--all-features", "--", "--list"],
        capture_output=True,
        text=True,
    )
    if p.returncode != 0:
        print(p.stdout[-2000:] + p.stderr[-2000:])
        return None
    return sum(1 for line in p.stdout.splitlines() if line.endswith(": test"))


def selftest():
    members = {"a", "b", "c", "d", "e"}
    cases = [
        ("run: cargo test -p a", {"a"}),
        ("      cargo test -p a -p b --all-features", {"a", "b"}),
        ("run: |\n  cargo test -p a \\\n    --all-features -p c", {"a", "c"}),
        ("run: cargo test -p a --no-run", set()),
        ("run: cargo test -p a --doc", set()),
        ("run: cargo test -p a --all-features --test x -- --list | grep -q y", set()),
        ("run: cargo test --workspace --exclude b", {"a", "c", "d", "e"}),
        ("run: cargo test --workspace --doc", set()),
        ("run: cargo clippy -p a", set()),
        ("run: cargo build && cargo test --package=d && echo done", {"d"}),
        ("run: cargo test -pe", {"e"}),
        ("run: cargo test -p a -- --test-threads=1 --nocapture", {"a"}),
        ("run: cargo test -p notamember", set()),
    ]
    failed = 0
    for text, want in cases:
        got = set(run_packages([text], members))
        ok = got == want
        failed += not ok
        print(("ok   " if ok else "FAIL ") + repr(text) + " -> " + str(sorted(got)) + ("" if ok else " (wanted " + str(sorted(want)) + ")"))
    # The reader must also see the positive: a text with a command that runs a package names it.
    assert run_packages(["cargo test -p a"], members) == {"a": "cargo test -p a"}
    attr = [("#[test]\nfn a() {}", True), ("    #[tokio::test]\nasync fn a() {}", True), ("// #[test]\nfn a() {}", False), ("#[cfg(test)]\nmod t {}", False)]
    for src, want in attr:
        got = bool(TEST_ATTRIBUTE.search(src))
        ok = got == want
        failed += not ok
        print(("ok   " if ok else "FAIL ") + "attribute " + repr(src) + " -> " + str(got))
    print(f"{len(cases) + len(attr)} selftest checks, {failed} failures")
    return 1 if failed else 0


def main():
    if "--selftest" in sys.argv[1:]:
        return selftest()
    pattern = WORKFLOWS
    if "--workflows" in sys.argv[1:]:
        pattern = sys.argv[sys.argv.index("--workflows") + 1]
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--no-deps", "--format-version", "1"], capture_output=True, text=True, check=True
        ).stdout
    )
    ids = set(meta["workspace_members"])
    members = {p["name"]: os.path.dirname(p["manifest_path"]) for p in meta["packages"] if p["id"] in ids}
    texts = []
    for path in sorted(glob.glob(pattern)):
        with open(path, encoding="utf-8") as fh:
            texts.append(fh.read())
    if not texts:
        print(f"no workflow file matches {pattern!r}: a check that read nothing would pass")
        return 1
    run = run_packages(texts, members)
    print(f"{len(members)} workspace packages, {len(texts)} workflow files, {len(run)} packages run by a `cargo test` command")
    bad = []
    for name in sorted(members):
        if name in run:
            print(f"  run       {name}  <- {run[name]}")
            continue
        if not has_test_attribute(members[name]):
            print(f"  no tests  {name}  (no test attribute in its sources)")
            continue
        n = listed_tests(name)
        if n is None:
            print(f"  ERROR     {name}: `cargo test -- --list` failed")
            bad.append((name, None))
        elif n == 0:
            print(f"  no tests  {name}  (a test attribute, and nothing listed)")
        else:
            print(f"  NOT RUN   {name}: {n} tests, and no `cargo test` command in .github/workflows/ runs them")
            bad.append((name, n))
    if bad:
        print(
            "\nname the package in a CI test step (`cargo test -p NAME`): a test that no command runs is compiled by clippy "
            "and proves nothing."
        )
        return 1
    print("every workspace package with tests is run by some command")
    return 0


if __name__ == "__main__":
    sys.exit(main())
