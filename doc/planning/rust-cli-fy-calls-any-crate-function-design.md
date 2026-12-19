# A general Rust counterpart of cli-fy: design and options

Status:
design proposal authored 2026-12-18T23:05:00-05:00,
unapproved and non-final.
Nothing in this proposal is built.
The owner's earlier answer
([`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md))
accepted only the shape:
a tool that calls a function of a Rust crate by compiling a small program for each call.
How it compiles a call,
where it learns argument types,
how it turns words into arguments and prints the result,
and where the package lives are open questions answered by this proposal
and put to the owner in the "Questions for the owner" section.
The questions whose answers this document proposes are decisions,
with their reasons,
under "Decisions this proposal makes".
Who checked what is in "Measurements on this machine" and "What was verified".

## Purpose and scope

`cli-fy` calls any ESM export from the command line
(`package/fy/cli/README.md`).
The owner chose a general Rust counterpart
that calls a function of a crate by compiling a small program for each call,
because it works for every Rust library in the repository,
not only `fs-id`.
A first version should let a person run,
for example,
`rust-cli-fy monochromatic-fs-id resolve_fs_id /` from the repository and see the `Debug` form of the call's result.
It should resolve local Cargo packages from the current Cargo workspace or an explicit crate path,
and leave the called crate untouched.

The rules of this document are design rules:
the proposal reports what was measured,
what was read from source,
what is assumed,
and what is open.
It does not decide the owner's answers.

## Concepts the design rests on

This section keeps facts,
resolved by reading source or running a command on this machine,
apart from assumptions and limits.

### What cli-fy does

Facts from the source:

- `cli-fy <specifier> <export> [args...]` resolves an ESM specifier,
  imports the module,
  reads the named export,
  and calls it if it is a function
  (`package/fy/cli/README.md`,
  `package/fy/cli/src/index.ts:119-162`).
- It coerces each argument by trying `JSON.parse`,
  and falls back to the raw word when parsing fails
  (`package/fy/cli/src/coerce.ts:14-46`).
- It prints the result with `console.log`
  (`package/fy/cli/src/index.ts:162`),
  and a missing export names every available export in the error
  (`package/fy/cli/src/index.ts:133-142`).
- Resolution searches the working directory's `node_modules`,
  the monorepo root's `node_modules`,
  and global package locations
  (`package/fy/cli/src/resolve.ts`,
  `package/fy/cli/src/global-package-locations.ts`,
  `package/fy/cli/src/pnpm-global-locations.ts`).

Assumption and limit:
Rust has no runtime equivalent of importing an untyped export and calling it.
The function must be named in compiled code,
so a Rust counterpart compiles a program that calls the function.
The compile cost,
the type constraints,
and the cache are therefore part of the design.

### How a generated call can avoid reading argument types

Facts from compiled probes on this machine:

- A generated program can define a trait,
  `FromCliArgument<'a>`,
  with a method returning a value of the parameter type,
  and a generic function `argument<'a, T: FromCliArgument<'a>>(word: &'a str) -> Result<T, String>`.
  Calling `argument(&words[0])` in the argument position of `resolve_fs_id` lets the compiler infer `T = &Path`
  from `resolve_fs_id`'s signature.
  The same inference worked for `&str`,
  `String`,
  `PathBuf`,
  and `i64` in one compiled probe.
- Implementations for `&str` and `&Path` are concrete borrowed implementations.
  Rust refuses to compile a blanket implementation for every `T: FromStr` beside the concrete `&str` implementation,
  with error E0119,
  so the adapter must list the borrowed types and the primitive types it supports
  instead of using one blanket implementation.
- The probe compiled and ran with the default nightly `rustc 1.102.0-nightly (781473635 2026-12-17)`.
  For four command-line words it printed `/srv/data`,
  `str:hello`,
  `owned:world`,
  and `42`,
  the last from an integer helper that added one to the word `41`.

Limits from the same probes:

- A parameter whose type is a generic parameter,
  such as `P: AsRef<Path>`,
  fails with E0283,
  "type annotations needed".
  The compiler has no concrete `T` to infer from the bound alone.
- A parameter taking a method receiver is not a free function path in the generated call:
  the receiver value has to be constructed first,
  and no rule in this proposal constructs one.
- An `async` function returns an opaque future.
  Printing it with `{:?}` fails with error E0277 because `impl Future` does not implement `Debug`.
  Calling it needs an executor and a way to await the result,
  neither of which the generic wrapper supplies.
- A return type without `Debug` fails to compile with error E0277,
  for example a struct `Secret` without a `Debug` implementation.
- A `Result` return is only printed through `Debug`:
  `Ok(2)` and `Err("refused")` both exited with status 0.
  The wrapper does not know that the return type is a `Result` without reading its type,
  so it cannot fail the process on `Err` by inference alone.
- Type-directed conversion,
  rather than blind JSON-first parsing,
  is what lets `&Path` and `&str` keep the raw word.
  Blind JSON-first parsing would turn a word such as `42` into a JSON number
  before the target type is considered,
  which breaks a path or string whose text is `42`.
  JSON for structs or arrays would also add a `serde_json` or `serde` dependency to every generated program.
  The measured adapter uses no third-party crate,
  only `std`.

### Cargo scripts

Facts verified on this machine:

- Stable Cargo `1.100.1 (3acc79c0c 2026-11-05)` refuses a single `.rs` file with a Cargo frontmatter manifest:
  `error: running the file ... requires -Zscript`,
  with exit status 101.
- Default `cargo`,
  which is `cargo 1.102.0-nightly (7eba9fe95 2026-12-11)` through the repository's shadow,
  runs a single file with `-Zscript` and a path dependency
  and prints the identity.
- Cargo script frontmatter is a `---cargo` TOML block at the top of the file.
  The Cargo unstable reference says single-file packages disallow `[workspace]`,
  `[lib]`,
  `[[bin]]`,
  and several package fields,
  and that their default target directory and lockfile live under `$CARGO_HOME`
  ([Cargo unstable reference](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#script)).
- The Cargo tracking issue for script
  ([rust-lang/cargo#12207](https://github.com/rust-lang/cargo/issues/12207)) is open,
  and the open pull request to stabilize it
  ([rust-lang/cargo#16569](https://github.com/rust-lang/cargo/pull/16569)) had not been merged when checked on 2026-12-18.
- The repository's toolchain plan keeps Rust nightly at the latest release
  and the owner's recorded rule is "Rust nightly should always be latest"
  (`doc/planning/toolchain-always-latest.md:58`,
  `doc/planning/toolchain-always-latest.md:89`),
  while containers pass their locked nightly to their builds
  (`doc/planning/toolchain-always-latest.md:254-284`).

Assumption and limit:
The repository's nightly-always-latest stance makes `-Zscript` usable here,
but it remains an unstable Cargo feature
and it fails on stable Cargo,
including Cargo `1.100.1` on this machine.

### Generated Cargo packages

Facts verified on this machine:

- A generated ordinary package with a `Cargo.toml` and `src/main.rs` built with
  `rustup run stable cargo build --offline` in a fresh directory and a fresh build directory,
  exited 0 in 2.17 s (Cargo's line),
  and its `cli_fy_call` binary ran.
- The same package shape built and ran under the default nightly in the first-call measurements.
- Each package declares an empty `[workspace]` in the prototype,
  so no ancestor manifest can absorb it.
  This costs two files where a Cargo script costs one,
  but it stays an ordinary stable Cargo package.

### rust-script

Facts read from the `0.36.0` source of [fornwall/rust-script](https://github.com/fornwall/rust-script/tree/0.36.0)
(`src/main.rs`,
`src/manifest.rs`,
`src/arguments.rs`,
`src/platform.rs`):

- `--dep` accepts a package name or `name=version`
  ([`src/arguments.rs:100`](https://github.com/fornwall/rust-script/blob/0.36.0/src/arguments.rs#L100));
  it cannot express a path dependency.
  Path dependencies can be placed in an embedded manifest,
  and relative paths are rewritten against the base path
  ([`src/manifest.rs:118`](https://github.com/fornwall/rust-script/blob/0.36.0/src/manifest.rs#L118),
  [`src/manifest.rs:1297-1313`](https://github.com/fornwall/rust-script/blob/0.36.0/src/manifest.rs#L1297-L1313)).
- The generated Cargo package and the compiled binary live in the user's `rust-script` cache:
  `generated_projects_cache_path()` is under the cache directory,
  and `binary_cache_path()` is a separate directory
  ([`src/platform.rs:47-51`](https://github.com/fornwall/rust-script/blob/0.36.0/src/platform.rs#L47-L51)).
- For a script file,
  the cache identity is a hash of the script path
  ([`src/main.rs:683`](https://github.com/fornwall/rust-script/blob/0.36.0/src/main.rs#L683));
  for an expression it hashes the expression and dependencies.
- The freshness check that skips Cargo compares only the cached binary's
  creation or modification time with the script file's and manifest's times
  ([`src/main.rs:417-433`](https://github.com/fornwall/rust-script/blob/0.36.0/src/main.rs#L417-L433)).
  A change to a path dependency's source updates neither file,
  so `rust-script` runs the old binary until the script is touched,
  `--force` is given,
  or Cargo is run for another reason.
- `rust-script` is not installed on this machine
  and is not in `chromapm.lock.json`.

Assumption and limit:
Reusing `rust-script` would make the tool depend on an external binary
whose cache invalidation does not cover local crate source changes.
The tool could pass `--force` to avoid stale binaries,
at the cost of compiling on every call,
or manage its own copy of a script and cache.

### evcxr_repl

Facts read from the project's `COMMON.md` and the crates.io page for `0.23.0`:

- `evcxr` is an interactive Rust REPL.
  It loads a local crate with `:dep /path/to/crate`
  or `:dep name = { path = "." }`
  ([Evcxr common usage](https://github.com/evcxr/evcxr/blob/main/COMMON.md)).
- Variables persist between inputs,
  the default output formatter is `{:?}`,
  and using `await` automatically builds and starts a Tokio runtime
  (`COMMON.md`).
- Installing it needs the `rust-src` rustup component
  ([crates.io: evcxr_repl 0.23.0](https://crates.io/crates/evcxr_repl/0.23.0)).
- Neither `evcxr` nor `rust-src` is installed on this machine:
  `command -v evcxr` found nothing,
  and `rustup component list --installed` named neither `rust-src` nor `rust-docs-json`.

Assumption and limit:
It is a stateful REPL,
not a one-shot compiled CLI.
A tool built on it would have to feed input,
parse REPL output,
and manage a process life.
No noninteractive flag was read from the documentation.

### Rustdoc JSON and source parsing for names and types

Facts verified on this machine:

- `cargo rustdoc --offline --manifest-path package/fs-id/core-rust/Cargo.toml --lib -- -Z unstable-options --output-format json`
  completed in 2.803 s of wall time on a cold target directory
  (2.09 s in Cargo's own "Finished" line),
  and wrote a 280003-byte `monochromatic_fs_id.json` with format version 61.
- The JSON held the exact signature of `resolve_fs_id`:
  one input `path: &Path`,
  output `Result<FsIdResolution, FsIdError>`,
  and public items including the free functions `resolve_fs_id` and `resolve_fs_id_with`.
- Cargo requires nightly and `-Z unstable-options` for JSON output;
  the rustdoc unstable-features page names JSON output as experimental
  ([rustdoc unstable features](https://doc.rust-lang.org/rustdoc/unstable-features.html#json)).
- Parsing the source without rustdoc would require a parser crate such as `syn`
  (not in `rust-catalog.toml` today),
  would not expand macros or evaluate `cfg`,
  and would have to reconstruct visibility and re-exports.
  Rustdoc JSON is compiler-resolved,
  costs an extra rustdoc build on a cold cache,
  and can change its `format_version` with a nightly update.

Assumption and limit:
Rustdoc JSON gives accurate names and signatures,
but it is an unstable nightly format and adds a build step.
Source parsing is cheaper to start but can disagree with the compiler.

### Cache location and invalidation

Facts and constraints:

- The host Cargo configuration redirects intermediate build artifacts to `$CARGO_HOME/build/<workspace-path-hash>`
  (`doc/decision/cargo-build-dir-host-cache.md:27`),
  and `CARGO_BUILD_BUILD_DIR` overrides that directory
  (`doc/decision/cargo-build-dir-host-cache.md:118`).
- The measurement set `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` inside each fresh trial directory,
  so deleting one entry would delete all of its build output.
- Other repository programs keep per-user caches under `$XDG_CACHE_HOME/monochromatic-dev/...` or `~/.cache/...`
  (`package/pi-plugin/bash-poke/README.md:62-63`,
  `package/ide/app/README.md:962`).

Design decision for the recommended options:
a cache entry lives under `${XDG_CACHE_HOME:-$HOME/.cache}/monochromatic-dev/rust-cli-fy/`,
keyed by a SHA-256 digest of:

- the canonical crate manifest path and package name,
- the crate's `Cargo.lock` contents,
- the crate's source tree contents (manifest,
  build script,
  and `.rs` files,
  excluding `target`),
- the function path and argument adapter version,
- the generated source template version and the tool version,
- the `rustc` and `cargo` versions and target triple,
- any feature or profile flags passed to the tool.

A changed key creates a new entry;
an entry matching the key runs its cached binary directly.
The lockfile alone would miss edits to the called crate's own source,
which is why the source fingerprint is in the key.
The entry stores the generated package or script,
its Cargo lockfile,
`target/`,
and `build/`;
one deletion of the cache root reclaims all of it.
Concurrent calls for the same key should build in a temporary entry
and rename it into place
(lock-free first,
with a per-entry lock only around the build),
so no caller runs a half-written binary.

### Where the package would live

Facts and naming rules:

- `package/fy/cli` is the Node `cli-fy`.
- `package/fs-id/core-rust` is the Rust counterpart of `package/fs-id/core`;
  the suffix `-rust` names the Rust sibling in that family.
- Rule `SGD` makes package paths singular and gives a workspace package the name
  `@monochromatic-dev/` plus its path with `/` replaced by `-`.
- The singular-folder decision says Rust crate names are out of scope
  and crate names are binary identities
  (`doc/planning/singular-dir-name-invariant.md`).
- Rule `VGW` asks a folder name to say what its contents do,
  and rule `MKY` asks a name to be clear to someone who knows only Git.

Proposed location:
`package/fy/cli-rust`,
a Rust package whose crate and binary are `rust-cli-fy`.
The path mirrors `package/fs-id/core-rust` and stays beside `package/fy/cli`;
if it ever gains a `package.json`,
its name under `SGD` would be `@monochromatic-dev/fy-cli-rust`.
The binary name `rust-cli-fy` says it is the Rust `cli-fy`
and does not collide with the Node `cli-fy` binary.

## Options

All options take the same form of command:

```text
rust-cli-fy <crate> <function-path> [argument]...
```

`<crate>` is a Cargo package name found by `cargo metadata` in the current workspace,
or a crate directory path.
`<function-path>` is a validated sequence of Rust identifiers separated by `::`,
and the generated call is `<crate_ident>::<function-path>(...)`.
A crate outside the workspace,
such as a crates.io dependency not in `Cargo.toml`,
is not resolved by the first version of any option;
that is recorded as a decision under "Decisions this proposal makes".

The common generic adapter takes each argument word,
uses the target parameter type inferred by the compiler,
and prints the return value with `Debug`.
The options differ in how they compile and cache the generated program.

### Option A: generated Cargo package with inferred arguments and a binary cache

How it works:
- The tool resolves the crate with `cargo metadata --format-version 1`,
  computes the cache key from the source fingerprint,
  and writes an ordinary package in the cache entry:
  a `Cargo.toml` with `publish = false`,
  an empty `[workspace]`,
  a path dependency on the called crate,
  and a `src/main.rs` containing the adapter and the call.
- On a cache miss it runs `cargo build --offline`
  (or without `--offline` when the caller allows network access)
  with `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` inside the entry,
  then runs `<entry>/target/debug/cli_fy_call <arguments...>`.
- On a cache hit it runs the cached binary directly.

Dependencies:
- Tool:
  Rust toolchain to build the tool;
  `clap` with derive for the command line,
  `serde` and `serde_json` for `cargo metadata` and rustdoc JSON,
  `sha2` for the cache key,
  `directories` for the user cache path,
  and `tempfile` for staging cache entries.
  All are in `rust-catalog.toml`.
- Generated program:
  only `std` plus the called crate
  (`monochromatic-fs-id` for the measurement).
  Cargo also builds the called crate's own dependency graph
  (for `fs-id`:
  `tracing`,
  `rustix`,
  and their transitive crates).
- Tools:
  `cargo`,
  `rustc`,
  and a system linker.
  Stable Cargo `1.100.1` built the generated package
  and the nightly `1.102.0` measured it.
  A crate that uses nightly features needs the matching nightly toolchain.
  No `rust-src`,
  `rustdoc`,
  or third-party script runner is needed.

What it stores or changes permanently:
- One directory under the user cache root per cache key:
  `Cargo.toml`,
  `src/main.rs`,
  `Cargo.lock`,
  `target/`,
  and `build/`.
- Nothing in the called crate,
  the checkout,
  or the project's `Cargo.lock`.

Input and output:
```text
rust-cli-fy monochromatic-fs-id resolve_fs_id /
```
prints the measured result shape:
```text
Ok(FsIdResolution { value: FsId("zfs-fsid_<value>"), source: ZfsFsid, reason: None })
```
The literal identity value is omitted from this record;
the shape and exit status were measured.
A nonexistent path prints an `Err(Path { ... })` line and exited 0 with the generic wrapper,
which is the return-status limit described under the adapter concepts.

Pros:
- Works with stable or nightly Cargo,
  so it does not depend on an unstable Cargo flag.
- Full control of the generated manifest,
  target directory,
  build directory,
  and lockfile.
- Same first-call and repeated-call speed as Option B within measurement spread
  (see "Measurements on this machine").
- Uses only standard Cargo behavior and the called crate's own dependencies.

Cons:
- Writes two generated files instead of one script file.
- Pays the full compile of the called crate's dependency graph on a cache miss.
- Inherits the generic adapter's limits:
  no generic parameters,
  methods,
  `async`,
  or automatic `Result` status without a flag or signature data.
- Must hash the called crate's source tree to invalidate correctly.
- Does not cross-compile by default.

What would rule it out:
A requirement to call a function with Cargo not installed,
a requirement for a single-file generated artifact with no package directory,
or a requirement to call generic methods that the adapter cannot express.

### Option B: Cargo script with inferred arguments and a binary cache

How it works:
- The tool writes one `call.rs` in the cache entry,
  with a `---cargo` frontmatter manifest holding the edition and a path dependency on the called crate,
  followed by the same adapter and call as Option A.
- On a cache miss it runs `cargo --offline -Zscript <entry>/call.rs <arguments...>`
  with `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` inside the entry.
- On a cache hit it runs `<entry>/target/debug/call <arguments...>` directly.

Dependencies:
- Tool:
  the same dependency set as Option A.
- Generated program:
  only `std` plus the called crate and its Cargo dependency graph.
- Tools:
  nightly `cargo` and `rustc` with `-Zscript`,
  plus the linker.
  The measured version was `cargo 1.102.0-nightly (7eba9fe95 2026-12-11)`.
  Stable Cargo `1.100.1` refused the file,
  and the tracking issue is open.

What it stores or changes permanently:
- One directory under the user cache root per cache key:
  `call.rs`,
  `Cargo.lock` from Cargo script (inside its target directory
  unless moved),
  `target/`,
  and `build/`.
- Nothing in the called crate,
  the checkout,
  or the project's `Cargo.lock`.
- Cargo's default for a single-file package is a target directory under `$CARGO_HOME`;
  this option overrides that into the cache entry.

Input and output:
```text
rust-cli-fy monochromatic-fs-id resolve_fs_id /
```
prints the same measured `Ok(FsIdResolution { ... })` shape as Option A.

Pros:
- One generated source file per cache entry,
  which is easy to inspect and reproduce with one Cargo command.
- Cargo resolves the embedded manifest and the crate dependency graph.
- Same measured first-call and repeated-call behavior as Option A within spread.

Cons:
- Needs nightly Cargo and an unstable flag,
  and Cargo `1.100.1` refused it.
- Single-file manifests disallow `[workspace]`,
  `[[bin]]`,
  and some package fields.
- Inherits the same generic adapter limits as Option A.
- Cargo script behavior and manifest rules are still evolving behind an open issue.

What would rule it out:
A requirement to work with stable Cargo only,
or an owner decision that the repository should not depend on the unstable `-Zscript` flag for a shipped tool.

### Option C: rust-script wrapper

How it works:
- The tool generates a rust-script source file with an embedded Cargo manifest containing the path dependency,
  and the same adapter and call.
- It invokes the external `rust-script` binary on that file,
  which generates a Cargo package,
  compiles it into the user's `rust-script` binary cache,
  and runs the binary.
- On an unchanged script file,
  `rust-script` starts the cached binary directly.

Dependencies:
- Tool:
  the same wrapper dependencies as Option A,
  plus the external `rust-script` binary `0.36.0`
  (not in `chromapm.lock.json`,
  not installed on this machine).
- `rust-script` 0.36.0 requires Rust 1.74 or newer to run;
  it invokes Cargo and rustc itself.
- Generated program:
  only `std` plus the called crate's Cargo graph,
  as in Option A.

What it stores or changes permanently:
- `rust-script` writes generated packages under its own user cache
  (`generated_projects_cache_path()`),
  and compiled binaries under its `binary_cache_path()`
  (`platform.rs:47-51`).
- It automatically removes old generated project directories by age;
  the binary cache and its freshness check are controlled by `rust-script`.
- A tool-owned script file would also need a stable path and mtime.

Input and output:
```text
rust-cli-fy monochromatic-fs-id resolve_fs_id /
```
prints the same `Debug` result shape through the generated program.
The call is executed by the `rust-script` binary cache;
no separate first-call measurement was made because the binary is not installed.

Pros:
- A maintained external runner already handles embedded manifests,
  path dependencies in manifests,
  Cargo invocation,
  and binary caching.
- Works on stable Rust at the runner's MSRV.
- `--expr` and `--loop` exist for other uses,
  though this option would use a script file to pass arguments.

Cons:
- Adds an external tool that the repository does not lock or install through `chromapm`.
- `--dep` cannot express a path dependency,
  so the tool must generate and manage an embedded manifest or script file.
- Its freshness check compares only the script and manifest times
  (`main.rs:417-433`);
  editing the called crate's source does not invalidate the cached binary.
  Passing `--force` avoids stale binaries but compiles every call.
- Cache location and build directory are owned by `rust-script`,
  not by the tool.

What would rule it out:
A requirement that edits to a local crate take effect on the next call
without touching the script or forcing a rebuild,
or a requirement that all dependencies come from the repository lock.

### Option D: evcxr_repl evaluation

How it works:
- `evcxr` starts an interactive Rust REPL,
  loads the crate with `:dep /path/to/crate`,
  and evaluates a call such as `monochromatic_fs_id::resolve_fs_id(std::path::Path::new("/"))`.
- A tool would feed commands to the REPL,
  parse its result,
  and either keep one process alive or start it per call.
- The expression form is Rust source built from the function path and arguments;
  argument conversion still needs generated code or explicit Rust literals.

Dependencies:
- Tool:
  `evcxr_repl` `0.23.0` binary from crates.io,
  not installed on this machine,
  and the `rust-src` rustup component,
  also absent.
- Rust toolchain and Cargo used by evcxr;
  argument parsing and error handling need a pseudo-terminal or a protocol wrapper
  if the tool drives the REPL.
- Generated code uses the called crate through `:dep`,
  with no additional crate for the example.

What it stores or changes permanently:
- REPL variables,
  definitions,
  and the loaded crate live in the process memory
  until it exits or panics;
  a panic or abort restarts the evaluator and loses variables
  (`COMMON.md`).
- Evcxr can keep a compile cache when configured with `:cache <size>`
  (`COMMON.md`),
  and uses its config directory for `init.evcxr` if configured.
- Installing `rust-src` and `evcxr_repl` changes the machine's toolchain setup.

Input and output:
The input is REPL commands:
```text
:dep package/fs-id/core-rust
use monochromatic_fs_id::resolve_fs_id;
use std::path::Path;
resolve_fs_id(Path::new("/"))
```
The default formatter is `{:?}` (`COMMON.md`),
so the result has the same `Ok(FsIdResolution { ... })` shape,
surrounded by the REPL's prompts and diagnostics.
No measurement was made because `evcxr_repl` and `rust-src` are absent.

Pros:
- Keeps a loaded crate and variables across evaluations.
- Handles `async` with an automatic Tokio runtime and has good compiler errors.
- Loads local crates with `:dep` and recognizes `rust-src` workflows.

Cons:
- Interactive process and output framing are a poor match for a one-shot CLI.
- Needs `rust-src` and a separate third-party binary.
- REPL state and restart behavior complicate scripting and exit codes.
- No noninteractive flag was found in the documentation read.

What would rule it out:
A requirement for a deterministic one-shot command with plain stdout
and a normal exit status,
or a requirement to work without installing additional toolchain components.

### Option E: rustdoc-JSON signature-aware generator

How it works:
- On top of Option A or Option B,
  the tool runs `cargo rustdoc -Z unstable-options --output-format json`
  and parses the crate's public items.
- It can then list available functions when a name is wrong,
  know whether the return is a `Result`,
  detect `async` functions,
  and generate typed argument conversions and an `Ok`/`Err` handler.
- Successful calls without a missing name could still use the generic adapter;
  the rustdoc JSON would be requested on `--list` or after a failed name lookup.

Dependencies:
- The compile mechanism and tool dependencies of Option A or B.
- Nightly `cargo`,
  `rustc`,
  and `rustdoc` with `-Z unstable-options`
  for JSON output;
  the measured toolchain was nightly `1.102.0`.
- `serde_json` in the tool for the JSON;
  using a full `rustdoc-types` crate would add a crate not in `rust-catalog.toml` today.
- Source parsing instead would add `syn` (also not in the catalog) and still need Cargo metadata for paths.

What it stores or changes permanently:
- Option A or B cache entry,
  plus a cached rustdoc JSON file placed under the same cache key (or the tool's metadata cache).
- Rustdoc JSON depends on the rustc version and `format_version`
  (61 for the measured crate),
  so the cache key must include the toolchain version.
- No change to the called crate beyond Cargo writing its normal rustdoc output into the target directory.

Input and output:
```text
rust-cli-fy monochromatic-fs-id resolve_fs_id /
```
can print the same `Debug` result through the base option,
or a typed handler can print an unwrapped value and fail on `Err`.
For a missing name,
the proposed diagnostic is:
```text
Function "resolve_fs_id_no_such" not found in monochromatic-fs-id.
Available functions: resolve_fs_id, resolve_fs_id_with
```
The names shown were read from the measured JSON,
which also contained associated methods such as `is_stable` and `name`;
the listing would report free functions separately from methods.

Pros:
- Accurate names and signatures from the compiler,
  including re-exports.
- Enables useful wrong-name diagnostics and a `--list` command.
- Gives enough information for `Result` status and `async` wrappers,
  which the generic adapter lacks.
- Can generate type-specific argument conversion for crate types.

Cons:
- Adds a rustdoc build on a cold metadata cache:
  2.803 s wall time and 280003 bytes for the tiny `fs-id` crate.
  Larger crates were not measured and could cost much more.
- Rustdoc JSON is unstable,
  nightly-only,
  and its format version can change.
- Still needs rules for generic functions,
  methods,
  and trait objects.
- Source parsing avoids the build but is less accurate and adds a parser crate.

What would rule it out:
A requirement to avoid nightly rustdoc or unstable JSON,
or a first-call budget where the extra rustdoc build is not acceptable.

### Option F: resident evaluation server

This is the unconstrained-resource option.
How it works:
- A long-lived process per crate loads the crate once,
  either through the `evcxr` library or a custom compiler loop,
  and accepts call requests over a pipe or Unix socket.
- The client sends the function path and arguments;
  the server compiles or evaluates the call in its loaded context
  and returns the `Debug` output.

Dependencies:
- The `evcxr` library `0.23.0` or a custom server built on Cargo/rustc,
  plus `rust-src` if evcxr is used,
  and an IPC layer (standard Unix sockets or a crate such as `serde`/`serde_json`
  for framing).
- The tool's normal CLI dependencies;
  the server adds process management,
  socket permissions,
  and lifecycle code.

What it stores or changes permanently:
- A server process per crate or per user,
  with loaded code and variables in memory,
  plus its own cache and a socket path in the user's runtime directory.
- The process must be started,
  stopped,
  and cleaned up;
  a crash loses state and a stale socket must be detected.

Input and output:
The client sends a call equivalent to `monochromatic-fs-id resolve_fs_id /`;
the server prints or returns the same `Debug` result line.
No such server exists in this repository and none was measured.

Pros:
- Amortizes loading the crate across many calls.
- Can retain a REPL-like session if repeated calls need shared state.
- Handles `async` if the server owns an executor.

Cons:
- Introduces a long-lived process,
  protocol,
  concurrency,
  and cleanup failure modes
  that a one-shot compiler does not have.
- Memory and state persist across calls,
  and callers must reason about restarts and lost sessions.
- No measured need exists yet;
  the one-shot cached binary already takes about 1.7 ms per call.

What would rule it out:
Any requirement for stateless calls,
simple failure handling,
or no background process.

### Other alternatives considered

`cargo-eval` is another external script evaluator mentioned by evcxr's docs;
it has the same external-tool shape as Option C,
with the same cache-invalidation question,
so it is not carried further here.
Writing a new per-crate `clap` command for each function is the status quo
the owner rejected in favor of a general tool.
`fncmd` generates options from a `main` signature,
the reverse direction of calling an arbitrary function,
so it is not a compile mechanism for this tool.

## Ranking

Ranking:
A > B > E > C > D > F,
because the job is a reliable one-shot call to a local Rust function
with fast repeated calls and predictable behavior when the crate changes.

Reasons for each adjacent pair:

- A above B:
  both measured the same within run-to-run spread on first call and on cached binary runs,
  but A works with stable Cargo as well as nightly,
  controls its manifest and directories explicitly,
  and does not rest on an unstable flag with an open tracking issue.
  B's single-file shape is simpler to inspect,
  but that gain does not outweigh requiring nightly Cargo and `-Zscript`.
- B above E:
  B needs no rustdoc build on a successful call.
  E adds measured cold rustdoc cost of 2.803 s and an unstable JSON format,
  useful for listing and typed return handling,
  but those are additions on top of A or B rather than a reason to make every call pay for them.
- E above C:
  E keeps compilation and caching inside the repository's own tool,
  with compiler-accurate names and a sound invalidation key.
  C depends on an external `0.36.0` binary not in the repository lock,
  and its cache freshness check ignores changes to path dependencies.
- C above D:
  C is a one-shot compiled command with plain stdout and normal arguments.
  D is an interactive REPL with prompt framing,
  a separate `rust-src` requirement,
  and process-state failure modes.
  C's stale-cache defect is a known limitation with a workaround;
  D's shape is a worse fit for the CLI.
- D above F:
  D is an existing maintained evaluator with documented features and errors.
  F adds a custom daemon,
  protocol,
  concurrency,
  and lifecycle with no measured need yet.
  If a resident process is wanted later,
  measuring a real repeated-call workload should decide it.

## Measurements on this machine

### Conditions

- Host toolchain used for the measurement:
  default `cargo 1.102.0-nightly (7eba9fe95 2026-12-11)`
  and `rustc 1.102.0-nightly (781473635 2026-12-17)`.
  Stable for the compatibility check was `cargo 1.100.1 (3acc79c0c 2026-11-05)`
  and `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Function under test:
  `monochromatic_fs_id::resolve_fs_id`,
  from `package/fs-id/core-rust/src/resolving_an_identity.rs:167`,
  returning `Result<FsIdResolution, FsIdError>`.
- Argument:
  `/`.
- Generated programs:
  the adapter from the "How a generated call can avoid reading argument types" section,
  with `argument(&words[0])` feeding `resolve_fs_id`.
- Both arms ran inside one `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` scope with
  `-p MemoryMax=8G -p TasksMax=2048 -p CPUQuota=400% -p IOWeight=1`.
- Each first-call trial used a new directory and set
  `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` to new directories inside it,
  so the host Cargo build directory did not supply a previous build.
  Cargo ran with `--offline`;
  the dependencies were already in the local Cargo registry cache.
- First-call trials were interleaved between the two options,
  five trials per option.
  Repeated cached-binary runs were interleaved,
  twenty runs per option.
  Cargo re-entry was measured as a secondary check,
  five runs per option.
- The measurement harness and its raw output were kept with the run;
  commands were the following shapes with `<entry>` as the trial directory:
```sh
# generated package first call
cargo build --offline --manifest-path <entry>/Cargo.toml --target-dir <entry>/target
<entry>/target/debug/cli_fy_call /

# generated package repeated call through Cargo
cargo build --offline --manifest-path <entry>/Cargo.toml --target-dir <entry>/target

# Cargo script first call and repeated call through Cargo
cargo --offline -Zscript <entry>/call.rs /

# cached binary repeated call for either option
<entry>/target/debug/cli_fy_call /
<entry>/target/debug/call /
```

### First call

The generated package arm ran `cargo build` and then the binary in one trial;
the Cargo script arm ran one `cargo --offline -Zscript` command that compiled
and ran the script.

Generated package:
median 2160.5 ms,
minimum 2013.6 ms,
maximum 2257.4 ms,
standard deviation 83.4 ms,
five trials.

Cargo script:
median 2074.1 ms,
minimum 2020.2 ms,
maximum 2142.0 ms,
standard deviation 39.8 ms,
five trials.

The ranges overlap:
the smallest generated-package trial was faster than the largest Cargo-script trial,
and the difference between medians is smaller than the standard deviation of the generated-package arm.
No first-call speed winner can be named from this spread.

Raw first-call times,
in trial order:

- Generated package:
  2199.4 ms,
  2257.4 ms,
  2013.6 ms,
  2103.8 ms,
  2160.5 ms.
- Cargo script:
  2074.1 ms,
  2142.0 ms,
  2056.4 ms,
  2020.2 ms,
  2084.2 ms.

### Repeated call

Direct cached binary:
- Generated package:
  median 1.71 ms,
  minimum 1.34 ms,
  maximum 2.61 ms,
  standard deviation 0.26 ms,
  twenty runs.
- Cargo script:
  median 1.76 ms,
  minimum 1.39 ms,
  maximum 2.35 ms,
  standard deviation 0.24 ms,
  twenty runs.

The repeated-call spreads overlap as well.
Both options spend about the same time when the cached binary runs directly.

Repeated call through Cargo without bypassing it:
- Generated package:
  median 26.5 ms,
  minimum 25.5 ms,
  maximum 50.8 ms,
  standard deviation 9.9 ms,
  five runs.
- Cargo script:
  median 19.4 ms,
  minimum 17.9 ms,
  maximum 40.9 ms,
  standard deviation 8.8 ms,
  five runs.

Both had one higher first value in this small run
(50.8 ms for the package,
40.9 ms for the script);
the medians show the direct binary cache saves roughly 17 to 25 ms per call on this workload.
This secondary check was not used to rank the options.

### Output observed

Both first-call arms printed the same shape from `resolve_fs_id` on `/`:
```text
Ok(FsIdResolution { value: FsId("zfs-fsid_<value>"), source: ZfsFsid, reason: None })
```
The literal identity value is omitted from this record.
For a path that does not exist,
the cached generated binary printed:
```text
Err(Path { path: "/no/such/path", source: Os { code: 2, kind: NotFound, message: "No such file or directory" } })
```
and exited with status 0,
confirming the `Result` status limitation of the generic wrapper.

### What was verified elsewhere

- The stable compatibility check built the generated package with `rustup run stable cargo build --offline`
  and exited 0 in 2.17 s (Cargo's line),
  with the `cli_fy_call` binary present.
- The stable refusal of Cargo script was captured as `error: running the file ... requires -Zscript`,
  exit 101.
- The rustdoc JSON probe built the JSON in 2.803 s wall time
  and 280003 bytes for `monochromatic-fs-id`.
- The adapter probes recorded the `Debug` limit,
  the generic-parameter failure,
  the async failure,
  the `Result` exit status,
  and the `FromStr` overlap error.
- `rust-script` source facts came from tag `0.36.0`;
  the binary was not installed and no timing was taken.
- `evcxr_repl` facts came from its documentation;
  neither the binary nor `rust-src` was installed,
  so no timing was taken.

## Decisions this proposal makes

These are the smaller choices the proposal adopts unless the owner vetoes them.

- Local crates only in the first version:
  `<crate>` resolves through `cargo metadata` in the current Cargo workspace
  or as an explicit path to a crate directory.
  Crates.io and git dependencies not already in a local manifest are out of
  scope because the owner's stated goal is every Rust library in this repository.
  Supporting a registry crate later would add a version or manifest option.
- Function paths are validated as Rust identifier segments separated by `::`.
  This keeps user input from becoming arbitrary generated source;
  arguments themselves never enter the generated source,
  they are read from the process arguments.
- Argument conversion is type-directed with the compiler-inferred adapter,
  not blind JSON-first parsing.
  It gives `&Path`,
  `&str`,
  and primitive types the expected value without a `serde_json` dependency in every generated program.
  A `--unwrap-result` flag is the simple opt-in for a `Result` return
  when the caller knows the function returns one;
  it matches `Ok` and `Err`,
  prints the value or error with `Debug`,
  and exits nonzero on `Err`.
  With no flag,
  the default is `Debug` printing and status 0 for both variants.
  `--async` is not supported by the generic wrapper;
  an async function needs the typed generator of Option E or a later design.
- The cache is per user under `${XDG_CACHE_HOME:-$HOME/.cache}/monochromatic-dev/rust-cli-fy/`
  rather than in each checkout,
  because one cache can serve calls to crates in any checkout
  and does not add ignored files to a repository.
  The cache key includes source and lockfile content,
  function,
  adapter,
  tool,
  and toolchain versions.
  A cache entry is replaced when its key changes,
  and the whole cache can be removed by deleting that folder.
- The package path is `package/fy/cli-rust`,
  with crate and binary name `rust-cli-fy`,
  following the `package/fs-id/core-rust` sibling convention.
- Function listing and wrong-name diagnostics use rustdoc JSON only when
  `--list` is asked or when a name fails to compile,
  so a successful first call does not pay the measured 2.803 s rustdoc step.
  The tool parses the subset of rustdoc JSON it needs with `serde_json`
  and reports an unsupported `format_version` instead of guessing.

## Questions for the owner

Each question lists options with pros and cons,
and the ranking against the option's job.
The owner may combine compatible choices.

### Question 1: How should a call be compiled

Options:

- Option A,
  generated Cargo package with an inferred-argument adapter and a binary cache (recommended):
  pros are stable and nightly Cargo support,
  full control of the generated manifest and cache directories,
  and measured repeated-call speed of about 1.7 ms;
  cons are two generated files,
  the full first compile of the dependency graph,
  and the generic adapter's type limits.
  It ranks first by reliability on any toolchain;
  its first call measured 2160.5 ms median.
- Option B,
  Cargo script with the same adapter and cache:
  pros are one generated file and the same measured speed;
  cons are nightly Cargo only,
  the unstable `-Zscript` flag with an open tracking issue,
  and the single-file manifest restrictions.
  It ranks second because its only gain over A is one fewer generated file,
  while it depends on an unstable flag.
- Option C,
  `rust-script` wrapper:
  pros are an existing runner with embedded-manifest support;
  cons are an external binary not in the repository lock,
  `--dep` cannot express a path dependency,
  and its cache freshness check misses path-dependency source changes.
  It ranks below E because of the stale-binary risk.
- Option D,
  `evcxr_repl`:
  pros are persistent state and an automatic async runtime;
  cons are interactive framing,
  a separate `rust-src` requirement,
  and process lifecycle.
  It ranks below C because it is a poor fit for a one-shot command.
- Option F,
  resident evaluation server:
  pros are amortized loading for many calls;
  cons are a daemon,
  protocol,
  concurrency,
  and state.
  It ranks last because no measured need exists.
- Option E is not a separate compile mechanism:
  it adds rustdoc JSON on top of A or B,
  and its choice is Question 2.

### Question 2: Where should argument types and result handling come from

Options:

- Inferred adapter now,
  rustdoc JSON for listing and wrong names
  (recommended):
  pros are no rustdoc build on a successful first call,
  compiler-inferred `&Path` and primitive arguments,
  and a small generated program with only `std` and the called crate;
  cons are no generic-parameter calls,
  no methods,
  no async,
  and `Debug`-only return printing with `--unwrap-result` as an explicit opt-in.
  It ranks first because it handles the measured `resolve_fs_id` call without extra build cost.
- Rustdoc JSON signature-aware generation for every call:
  pros are exact argument types,
  wrong-name listing,
  `Result` status,
  and async detection;
  cons are the measured 2.803 s cold rustdoc step for a tiny crate,
  nightly-only unstable JSON,
  and unknown cost on large crates.
  It ranks second because it adds real capability at a real first-call cost.
- Source parsing with a parser crate such as `syn`:
  pros are no rustdoc build and no nightly rustdoc format;
  cons are a new catalog dependency,
  no macro expansion or `cfg` evaluation,
  and reconstructed visibility and re-exports.
  It ranks third because it can disagree with the compiler.
- Blind JSON-first parsing with `serde_json`:
  pros are closer to JavaScript `JSON.parse` behavior for structured values;
  cons are a `serde_json` dependency in every generated program,
  and JSON-first conversion breaks numeric-looking paths and strings
  unless the adapter still dispatches on the target type.
  It ranks below the type-directed adapter because it adds cost and ambiguity.

### Question 3: Where should compiled programs be cached

Options:

- Per-user cache under `${XDG_CACHE_HOME:-$HOME/.cache}/monochromatic-dev/rust-cli-fy/`,
  keyed by source,
  lockfile,
  tool,
  and toolchain content (recommended):
  pros are one shared cache across checkouts,
  no repository pollution,
  and one folder to delete;
  cons are persistent disk use and the cost of hashing crate sources on each call.
  It ranks first because it serves any checkout and makes invalidation explicit.
- Per-checkout `.cache/rust-cli-fy/`:
  pros are isolation per checkout and no cross-checkout cache sharing;
  cons are duplicated builds and disk use in every checkout,
  still requiring the same source-key computation.
  It ranks second because it gains isolation at the cost of duplication.
- No tool-managed binary cache,
  always invoke Cargo:
  pros are simpler code and Cargo's own freshness checks;
  cons are the measured repeated Cargo re-entry cost,
  with medians 26.5 ms and 19.4 ms against about 1.7 ms for cached binaries.
  It ranks third because repeated calls are roughly an order of magnitude slower.

### Question 4: Where should the package live and what should the command be called

Options:

- `package/fy/cli-rust`,
  crate and binary `rust-cli-fy` (recommended):
  pros are parity with `package/fs-id/core-rust`,
  a place beside the Node `package/fy/cli`,
  and a binary name that says Rust cli-fy;
  cons are two CLI packages in the `fy` family and a crate name that differs from the folder path.
  It ranks first because the sibling convention is already in the repository.
- `package/fy/rust-cli`,
  crate and binary `rust-cli-fy`:
  pros are a language-first folder name;
  cons are inconsistency with the `core-rust` convention.
  It ranks second because it is clear but less consistent.
- Add a Rust binary inside the existing `package/fy/cli`:
  pros are one `fy` folder;
  cons are a mixed TypeScript and Rust package,
  two build systems in one package,
  and a package name that no longer names one language.
  It ranks third because the mixed package complicates tasks and linting.

## What remains open

- The owner's answers to the questions in this document.
- No implementation exists,
  so all generated-program shapes,
  cache keys,
  and error outputs are proposed or prototyped,
  not shipped behavior.
- `rust-script` and `evcxr_repl` were read from documentation and source
  but not installed or timed.
- Rustdoc JSON on larger crates and crate source hashing cost on large crates were not measured.
- Cross-compilation,
  registry crate versions,
  and methods or generic functions are outside the first proposal.
