# fs-id gets a command of its own, and Rust gets a cli-fy

## The decisions

`fs-id` gets a Rust command of its own,
built in a new package `package/fs-id/cli` that reads its options with `clap` in the derive style.
The repository also gets a general Rust counterpart of `cli-fy` (`package/fy/cli`),
a command that calls a function of a Rust library from the command line;
how it works is not decided yet,
and its design is proposed in `doc/planning/` before anything is built.
When `findmnt` prints no UUID,
the reason an identity may change at the next reboot says so in plain words.

## What the owner asked and chose

On 2026-12-19 the owner asked about `fs-id`:
"Is this invokable as a cli?"
At that time it ran only as a developer example,
`task-run //package/fs-id/core-rust:print:identity -- <path>...`,
which needs the checkout and `cargo`.

The owner then asked:
"For js we have cli-fy as one of our packages.
What do we have for Rust (not just from me)?"
The answer Claude Code gave,
read from crates.io and the projects' sources the same day:

- Nothing in the repository calls a Rust function the way `cli-fy` calls an ESM export,
  because Rust cannot load a library and call into it at run time:
  a call has to be compiled into a program first.
- Every Rust command in the repository reads its options with `clap`,
  listed in `rust-catalog.toml`.
- `cli-fy` already reaches the Rust library through `@monochromatic-dev/fs-id-core`,
  with Node's `--experimental-ffi` flag,
  from a folder whose `node_modules` resolves that package.
- Cargo runs a single `.rs` file with its own dependencies only behind `-Zscript` on nightly:
  stable Cargo 1.100.1 answered "requires `-Zscript`",
  and [the tracking issue](https://github.com/rust-lang/cargo/issues/12207) was open.
  On nightly Cargo 1.102.0 a script with a `path` dependency on `monochromatic-fs-id` ran.
- `rust-script` 0.36.0 compiles an expression given with `--expr`;
  its `--dep` takes only a name and a version.
  `evcxr_repl` 0.23.0 loads a local crate with `:dep` and calls it interactively.
- `fncmd` 2.2.1 turns the parameters of `main` into `clap` options.

In the question tool the owner answered "1 and 3" to "How should fs-id be run from the command line?",
choosing these two options:

- "package/fs-id/cli (Recommended)":
  "A new Rust package that builds an `fs-id` binary,
  laid out like forbidden-strings/cli.
  Pros:
  `cargo install --path package/fs-id/cli` puts it on PATH;
  it starts at once and needs no Node.
  Cons:
  one more package (README,
  tests,
  lint),
  and an output format to keep stable."
- "Build a general Rust cli-fy":
  "A tool that calls any function of any crate by compiling a small program for each call,
  on top of Cargo scripts or rust-script.
  Pros:
  works for every Rust library here,
  not just fs-id.
  Cons:
  the first call of each function compiles (seconds),
  Cargo scripts need nightly,
  and argument types must be read from the crate,
  a large project."

The option the owner did not choose was documenting `cli-fy` through the TypeScript package and adding no code.

To "If fs-id gets its own Rust command,
which library reads its options?"
the owner chose "clap,
derive style (Recommended)":
"Options are the fields of one struct,
as in forbidden-strings/cli."
The options not chosen were `fncmd` and `lexopt`.

To "Should the reason say in plain words when findmnt printed no UUID,
instead of `no fs-uuid: "" cannot name a filesystem`?"
the owner chose "Reword it (Recommended)".

## The owner's answers on the Rust cli-fy design

On 2026-12-19,
in the question tool,
the owner answered the questions of
[`doc/planning/rust-cli-fy-calls-any-crate-function-design.md`](../planning/rust-cli-fy-calls-any-crate-function-design.md) (`054aaf77245`):

1.  Compiling a call:
    "Cargo script (Recommended)".
2.  Arguments:
    "Words + --expr (Recommended)",
    plain words for simple calls and a Rust expression for the rest.
3.  Output:
    "Display,
    else Debug (Recommended)".
4.  A returned error:
    "Stderr + nonzero (Recommended)".
5.  Async functions:
    the owner first asked "Why isn't "tokio only" option offered?
    Am I misunderstanding Rust?"
    The proposal had left "Tokio always" out.
    Measured here,
    a Tokio runtime made a tiny program's fresh build take 1.7 to 2.7 s against 90 to 128 ms without it,
    three fresh builds each.
    Asked again with that option and one Claude Code designed then,
    the owner chose "Tokio if crate uses it (Recommended)":
    a future is awaited on a Tokio runtime from the called crate's own locked Tokio when Tokio is among its dependencies,
    and on a small standard-library executor otherwise;
    a function that is not async is called outside any runtime.
    That design is not prototyped yet.
    Building it,
    Claude Code read "among its dependencies" as the crate's resolved normal dependency graph on this host,
    proc-macro dependencies left out,
    not only its direct dependencies:
    a gate review showed that a crate whose Tokio comes through a library panicked with "no reactor running" on the standard executor
    while already paying Tokio's build cost.
    Asked in the question tool on 2026-12-19 whether to keep that reading or read direct dependencies only,
    the owner chose "Whole tree (Recommended)",
    whose text read:
    "What's merged now.
    Pros:
    crates that get Tokio through a library work.
    Cons:
    a call's first run reads the dependency graph once (about 1.22x a plain first call;
    repeat calls cost the same as before)."
    Measured on 2026-12-19 against `main`:
    a repeat call costs the same (0.98 to 1.02 times),
    a first call of a crate without Tokio costs about 1.23 to 1.29 times,
    because the graph is read once and the decision is then kept with the call's entry.
6.  A wrong function name:
    "Compiler error + --list (Recommended)",
    the list from rustdoc's JSON output on demand.
7.  Finding the crate:
    "Also search repo by name",
    over the recommended path-only lookup,
    so a bare package name is found across this repository.
    The proposal measured that search at about 160.8 ms a call without an index.
8.  Build profile:
    "Debug,
    --release opt-in (Recommended)".
9.  Cache:
    "Called crate's target",
    over the recommended per-user cache folder.
    A crate already built there lends its compiled dependencies to the first call;
    the folder is the one `cargo metadata` names,
    and `cargo clean` removes the tool's entries with it.
10. Package:
    "package/fy/cli-rust (Recommended)",
    Cargo package `monochromatic-rust-cli-fy`.
11. Command:
    "rust-cli-fy (Recommended)".
12. Command line:
    "Positional + --expr (Recommended)",
    `rust-cli-fy <crate> <function> [word]...`.
13. Libraries:
    "Add cargo_metadata + rustdoc-types",
    over catalog crates only.
    `rustdoc-types` has to match the format version of the nightly rustdoc it reads,
    and both crates enter `rust-catalog.toml` through the repository's dependency vetting.

## Building it

Asked whether to start building with these answers,
the owner chose "Build now (Recommended)",
whose text read:
"A Pi writer builds package/fy/cli-rust in its own worktree from the proposal plus your answers,
prototyping the Tokio detection first and showing each test fails when its code is broken;
it also brings the proposal in line with your answers.
A Claude Sonnet reviewer reads it before I merge."
It is built in pieces,
each run short enough to finish:
first the plain-word call end to end,
then `--expr` and async functions,
then `--list`.

## Who did what

Claude Code ran the survey and asked the questions.

Claude Code reworded the reason in `ef8b2632011`.
The new test `linux_says_when_findmnt_prints_no_uuid` failed on the old code with the old text and passes with the change.

A Pi writer on DeepSeek built `package/fs-id/cli` (`da5ebe23e0b`).
A gate review on Claude Sonnet found that output lines did not name their path,
reasons and paths were not escaped,
`--no-follow` did not do what its name says,
`--help` showed the code's comments,
an order test could not fail where CI runs it,
and a relative Windows path lost its stable identity when canonicalizing was skipped.
The same writer fixed them in `26946731162`,
showing each new test fail with its fix removed.
Claude Code decided that each output line starts with its path;
that choice is the owner's to veto.
The flag is now `--no-canonicalize`,
and the library makes a path absolute without resolving links when it skips canonicalizing.
Claude Code merged the branch into `main` as `9b6a5283074`,
after the command's tests,
the library's tests,
`clippy` and the TypeScript type check passed on the merged tree on Linux.
macOS and Windows built and tested it in a dispatched run of the push checks on 2026-12-19
([`doc/decision/the-typescript-filesystem-identity-package-calls-the-rust-one.md`](the-typescript-filesystem-identity-package-calls-the-rust-one.md),
"Checked on macOS and Windows in CI").

Piece one of the Rust `cli-fy`,
the plain-word call,
was built by a Pi writer,
held by a gate review on Claude Sonnet,
fixed by the same writer,
and merged into `main` as `d88f1281ac5` after its tests,
`clippy` and real calls passed on the merged tree.

The repository-wide name search (`a5528eb3fcc`),
`--list` (`f96a8ac9cc1`),
`--expr` (`81cc7a4f1bd`) and async calls (merged as `6e49aff1967`,
after four gate reviews and five fix rounds) were each built by a fresh Pi writer,
held by a gate review on Claude Sonnet,
fixed by the same writer,
and merged after their tests,
`clippy` and real calls passed on the merged tree.

The daily CI run of 2026-12-19 (`50473600576`) failed `a_preserved_path_is_not_canonicalized` on Windows.
That test came with the command's `--no-canonicalize`:
it plays Linux on any host and expected `findmnt --target /alias`,
while `std::path::absolute` on a Windows host makes the path `D:\alias`.
The library behaved as designed;
`bcec33d43fc` takes the expected target from the same call the library makes.

A Pi writer wrote the design proposal
[`doc/planning/rust-cli-fy-calls-any-crate-function-design.md`](../planning/rust-cli-fy-calls-any-crate-function-design.md) (`537e0bf9667`);
a review on Claude Sonnet sent it back for a revision.

Reading the merged async code,
Claude Code found that the fifth round cached a standard-executor fallback whatever its cause,
so a failure the cache key does not cover (a package missing from an offline registry index) stuck after it was gone;
the same writer fixed it (`a5a48129e76`,
merged as `d9cacbf24d2`),
with a test that fails without the fix.

## Continuous integration runs the suites

The push checks ran neither the `rust-cli-fy` suite nor the `cargo-shadow` suite.
Asked in the question tool on 2026-12-19,
the owner chose "Add to push checks (Recommended)",
whose text read:
"Pros:
a change to either package gets its tests on every push that touches it.
Cons:
more CI time on those pushes,
and the rust-cli-fy suite needs some adapting first (reviewers found it assumes no CARGO_TARGET_DIR,
a stable toolchain,
and the ps command)."

Both suites are in the push checks.
`rust-cli-fy` merged as `2b90647199c` after a gate review and a fix round;
its first push run on `main` (`50524736021`) ran 224 tests and recorded the check.
`cargo-shadow` merged as `028e901ebb1` after a gate review and several rounds on the runner:
the job starts a lingering user manager so its control-group tests run,
and a dispatched run on the merged branch (`50544573428`) printed `1732 tests run: 1732 passed, 30 skipped`,
the same 30 that skip on this machine,
with the runner-only skips printing their reasons.

## The gate review reports

Each gate review on Claude Sonnet is kept whole in
[`fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy-gate-reviews-2026-12-19/`](fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy-gate-reviews-2026-12-19/),
named after the piece it read and its round.
