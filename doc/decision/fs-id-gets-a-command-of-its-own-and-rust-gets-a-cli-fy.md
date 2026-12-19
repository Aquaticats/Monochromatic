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

## What is not decided

The general Rust `cli-fy`'s option text names its shape and two ways to compile a call,
"on top of Cargo scripts or rust-script",
without choosing between them or ruling out others.
How it compiles a call,
where it learns a function's argument types,
how it turns words into arguments and prints a result,
and where it lives are open,
and go to the owner as questions with the design proposal.

## Who did what

Claude Code ran the survey and asked the questions.
Pi writers build `package/fs-id/cli` and write the design proposal;
Claude Code rewords the reason and merges.
