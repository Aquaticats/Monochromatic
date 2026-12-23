# Cargo 1.102.0-nightly prints `Finished` while the program at the path is another build's, when a state newer than the sources stands in the target directory

## Symptom

A `cargo build` of a crate whose sources were last modified before the state its target directory records prints `Finished` in a fraction of a second without compiling anything,
and the program at `target/<profile>/<bin>` is the one that state's build compiled,
which can be another checkout's:

```text
Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 0.00s
```

Read here on 2026-12-02 in a crate of three lines that this record describes whole,
so anyone can repeat it:

```sh
# package/git-policy/cli: build once, then rewrite the source with another word and date it earlier than the state
cargo build --offline
printf 'fn main() {\n    println!("FROM_THESE_SOURCES");\n}\n' > src/main.rs
touch -d '2026-11-11T19:00:00Z' src/main.rs
cargo build --locked --offline
./target/debug/probe
```

The last two commands printed `Finished` in `0.00s` and `FROM_THE_STATE_AN_EARLIER_BUILD_MADE`:
the word the first build's source held,
not the word the file on disk holds.

One thing makes this a wrapper bug rather than a Cargo curiosity.
Adding a worktree of this repository can carry the source checkout's `target/` into the new worktree,
which `package/git-policy/cli/SPEC.md:1864` states as "The ignored files the new worktree carries are the source's as of the instant this add's snapshot was taken".
The program a run then measures,
or tests,
is another checkout's,
and the task said only what Cargo said.

## Root cause

Cargo decides whether to recompile a unit by comparing the modification times of its sources with the state it recorded for that unit in its fingerprint directory,
and a unit it calls fresh is not compiled.
What it then does with the artifact is the uplift:
the recorded artifact is linked over the path the build names.
Nothing there reads a file's contents,
so a source rewritten with new text and an older modification time is "not newer",
and its unit stays fresh.

This is Cargo's design and not a defect:
the modification time is Cargo's freshness signal,
which is why `cargo clean` exists,
and `cargo clean --help` names the profile it cleans.
Cargo's source was not cloned or read for this record,
and its book's "Build cache" page describes the two directories and the deposition of artifacts there
without stating the freshness rule.
So what is written here is what two real runs of `cargo 1.102.0-nightly (39eba940b 2026-11-27)` showed,
and that is what the case rests on.

So nothing upstream is wrong,
and no report is owed.
What was wrong was this package's task:
it handed a person a path and let Cargo's own success stand for a promise the task never made.

## Verification

Version under test:
`cargo 1.102.0-nightly (39eba940b 2026-11-27)` on x86-64 Linux,
`rustc 1.102.0-nightly (2be539647 2026-11-29)`.

The harness is the commands of the symptom section,
in a crate with no dependency and `--offline`,
so nothing reaches the network.
A state Cargo calls fresh leaves the earlier word.
The same crate,
after `cargo clean --offline --package <member>`,
compiles and leaves the word the file holds.

The package's own controls are the Rust tests under `package/git-policy/cli.container-tests/tests/fresh_build_cases/`:
`fresh_build_step_cases.rs` replays the captured step cases with disposable crates and native stand-ins,
including `accepted_removes_earlier_program`,
and `fresh_build_cli_tasks_cases.rs` holds the package task declarations.

### Real Git package builds checked at 2026-12-13T06:13:18+00:00

Codex checked the OVH Kubernetes task logs for issue #6446.
The command was `mise run //package/git-policy/cli:native:build`.
The task invoked the fresh-build step,
now `package/git-policy/cli.container-tests/src/bin/build_fresh.rs`,
and Cargo compiled `monochromatic-git-policy-cli`
from `package/git-policy/cli` at both revisions.

- At `f535e6bb85` the clean step reported `Removed 0 files`.
  The build succeeded and named `package/git-policy/cli/target/debug/monochromatic-git-policy-cli`.
- At `1ea95502cb` a run pointing at `/work/git-tests` refused the other target directory and exited 1.
- At `813889af86` the task used the package target.
  It removed 697 files before compiling and reported success at the package path.
  The selected host tests passed (670 passed and 11,716 skipped) as did both Clippy tasks.

A comparison with `git diff` found the same build step and helpers at both successful revisions
and at `711c8ca4e1`.
These runs cover the real crate and the refusal on the worker.
The fixture remains the proof that the wrong binary can be reused with misleading source timestamps.
The check is unapproved.

## Verified workarounds

- Run a build that compiles this crate whatever its state says.
  The cheapest one that does so:

  ```sh
  rm --force target/debug/<bin>
  cargo clean --offline --package <member>
  cargo build --locked --offline --bin <bin>
  ```

  Tradeoffs:
  the clean removes this crate's units only,
  so every dependency build stays and the rebuild is cheap.
  Measured on 2026-11-16,
  in the report issue 6446 quotes:
  0.21 s of clean and 22.06 s of build,
  against 1 m 51 s from an empty build directory.
  A build whose sources were written after the state is recompiled too,
  which costs that rebuild and nothing else.
  The `rm` is what makes the promise true even where Cargo uplifts a program over the path without compiling.
- Read the program's own output after the build rather than trusting `Finished`.
  Tradeoffs:
  it proves the program answers,
  not that it is this checkout's.

## What does not work

- `touch`ing the sources so they are newer than the state.
  It makes Cargo recompile this time,
  and a state that arrived from a checkout whose files carry later modification times still wins.
  It also rewrites the times of files a person did not edit.
- Removing the program at the path only.
  Cargo uplifts the recorded artifact back over it without compiling,
  so the other checkout's program returns and the build still prints `Finished`.
- Reading the build's own output.
  `Finished` is printed for a fresh unit as for a compiled one,
  so the output cannot tell the two apart.
- Waiting for the state to go stale.
  Nothing ages a fingerprint out;
  only a build,
  a clean or a removal changes it.

## Upstream filing decision

Nothing to add,
and nothing filed.

- **Is it really upstream's fault?**
  No.
  Freshness by modification time is Cargo's design and its documentation,
  and the uplift of a fresh unit's artifact follows from it.
- **Can upstream fix it?**
  Only by changing the freshness signal itself,
  which is the tool's contract with every build script in the ecosystem.
- **Are they supporting this use case?**
  The use case is "a build directory that arrived from another checkout",
  which no Cargo configuration promises.
- **Would the repo welcome our contribution?**
  Not asked,
  since no change is proposed.
- **Will they likely fix it?**
  No:
  the behaviour is documented.
- **Have we prototyped a minimal fix?**
  Not applicable.
  The fix belongs at the caller,
  and this repository's is `package/git-policy/cli.container-tests/src/bin/build_fresh.rs`.

The duplicate search ran on 2026-12-02 against `rust-lang/cargo` with `gh search issues` for `uplift artifact stale`,
`fingerprint mtime fresh rebuild` and `cargo build says Finished but binary is old`.
All three returned no issue.
No issue was opened and no comment posted.
