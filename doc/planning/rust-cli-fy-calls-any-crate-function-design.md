# A general Rust counterpart of cli-fy: design and options

Status:
design proposal revised 2026-12-19T04:42:13+00:00,
accepted by the owner on 2026-12-19,
with the thirteen answers recorded in [the decision record][decision],
in sections "The owner's answers on the Rust cli-fy design" and "Building it".
Nothing in this proposal is built yet.
The owner's earlier answer
([the decision record][decision]) accepted the shape and named two ways to compile a call,
"on top of Cargo scripts or rust-script".
This revision answers the reviewer's findings,
keeps facts,
assumptions and limits apart,
and records the questions that the owner has since answered in "Questions for the owner".
Pi writer wrote this revision;
the checks it ran and their results are in "Measurements on this machine".

## Summary

Purpose:
design a general Rust counterpart of `cli-fy`
that calls a function of a local Rust crate by compiling a small program and runs it from the command line.

What this proposal recommends to the owner:
- compile with a **Cargo script** (one of the two ways the owner named),
  one shared target directory and build directory per crate,
  toolchain and profile,
  and always let Cargo check freshness before running the cached binary;
- copy the called crate's `Cargo.lock` into the generated entry and use the crate's locked versions,
  then pass `--locked` on later calls;
- accept plain argument words through a compiler-inferred converter and add a Rust expression escape hatch for structs,
  generics,
  methods and closures;
- print `Display` where a type provides it and `Debug` otherwise,
  and exit nonzero when a `Result` is an error;
- keep one generated entry per crate,
  toolchain and profile under the user's cache folder,
  and delete it only by an explicit user action or `--clear-cache`;
- live at `package/fy/cli-rust` as Cargo package `monochromatic-rust-cli-fy` with binary `rust-cli-fy`.

The owner's answers accepted the rest of this summary and overruled four details:
answer 5 awaits async futures on the called crate's own locked Tokio when it depends on Tokio
and on a standard-library executor otherwise,
answer 7 also searches this repository for a bare crate name,
answer 9 puts generated entries in the called crate's target directory,
and answer 13 adds `cargo_metadata` and `rustdoc-types` to `rust-catalog.toml`.

What this proposal does not recommend:
- `rust-script` is one of the owner's named forms,
  but its cache freshness check ignores path-dependency source changes and
  non-Rust inputs unless the tool adds its own fingerprint or forces a rebuild on every call.
- An ordinary generated Cargo package is not one of the two named forms.
  It is offered as the second compile option because it works with stable Cargo
  and has an ordinary `Cargo.lock` beside its manifest,
  at a measured repeated-call cost of about 10 ms more than Cargo script.

How the owner responded:
on 2026-12-19 the owner answered every numbered question in "Questions for the owner" by naming the option chosen,
recorded in [the decision record][decision],
and chose "Build now" after those answers.
The sections whose recommendation an answer overruled name that answer where they stand.
The measurement harness and raw output are committed beside this proposal in
[the measurement record][measurement-output].

## Purpose and scope

`cli-fy` calls any ESM export from the command line
(`package/fy/cli/README.md`).
The owner chose a general Rust counterpart
that calls a function of a crate by compiling a small program for each call,
because it works for every Rust library in the repository,
not only `fs-id`.
A concrete call is:
```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```
The proposal leaves the called crate untouched.
It writes only generated entries in a cache directory and build output inside those entries.
The owner's answer 9 overruled that cache location:
generated entries live in the called crate's target directory,
the folder `cargo metadata` names.

## Concepts the design rests on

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

Limit:
Rust has no runtime equivalent of importing an untyped export and calling it.
The function must be named in compiled code,
so a Rust counterpart compiles a program that calls the function.

### Finding a crate and its library name

Facts measured on this machine:

- The repository has no root `Cargo.toml`.
  `cargo metadata` from the repository root exited 101 with an error saying no
  `Cargo.toml` was found in that folder or any parent directory.
- On 2026-12-19 the measurement found 50 tracked package manifests under `package/` excluding vendored crates;
  all 50 carry their own `[workspace]` table.
- Ten of those packages have a library target name that differs from the package name.
  Examples include `monochromatic-before-enter` with library `before_enter`,
  `monochromatic-file-enforcer-cli` with `file_enforcer_cli`,
  `ide` with `ide_app`,
  and `terminal` with `terminal_app`.
  The measurement checked each mismatch against `cargo metadata --no-deps --format-version 1`.
- Reading all 50 package manifests for names took 4.2 ms after a `git ls-files` listing of 156.6 ms,
  about 160.8 ms together,
  on the measured run.
- `cargo metadata --no-deps --format-version 1` took a median of 18.2 ms over seven rounds,
  minimum 16.9 ms,
  maximum 27.7 ms.
  `cargo metadata --format-version 1` without `--no-deps` took a median of 228.4 ms,
  minimum 198.5 ms,
  maximum 484.7 ms.

Consequences for the design:
- `<crate>` can be a manifest path or a crate directory.
  A package name can be resolved only inside a Cargo workspace that contains it,
  which is Cargo's own rule.
  The example in the Purpose section therefore names the manifest path.
- The Rust path in generated code comes from the **library target name** from `cargo metadata`,
  never from the package name.
  Deriving it from the package name would fail to compile for those ten packages.
- A repository-wide package-name search would add about 160.8 ms per call
  unless the tool kept its own index.
  The owner question on crate lookup offers this choice.

### Turning words, expressions and return values into output

Facts from compiled probes on this machine:

- A generated program can define a trait with a method returning a value of the parameter type,
  and a generic function `argument<'a, T: FromCliArgument<'a>>(word: &'a str) -> Result<T, String>`.
  A call such as `let path: &Path = argument(&words[0])?;`
  or `resolve_fs_id(argument(&words[0])?)` lets the compiler infer `T = &Path` from the target function's signature.
  The probe compiled and ran for `&Path`,
  `&str`,
  `String`,
  `PathBuf` and `i64`.
- A blanket `FromStr` implementation beside the concrete `&str` implementation is refused by Rust with E0119,
  so the converter lists borrowed and primitive types explicitly.
- A parameter whose type is a generic parameter,
  such as `P: AsRef<Path>`,
  fails with E0283 "type annotations needed" unless the caller writes a concrete type.
  A method receiver is not a free function path,
  and a function with a struct parameter,
  such as `resolve_fs_id_with` with `ResolveOptions`,
  fails with E0308 when given a string word.
- A return type must implement `Debug` or `Display` for the generated printer.
  Autoref specialization in stable Rust,
  with trait implementations for `&Wrap<T>` (requires `Debug`),
  `&&Wrap<T>` (requires `Display`),
  and `&&&Wrap<Result<T, E>>`,
  selected `Display` for a string,
  `Debug` for a `Debug`-only type,
  and treated `Result::Err` as a failure.
  It compiled on stable `rustc 1.100.1` and nightly `rustc 1.102.0`.
  The probe exited 1 on `Err` with `[result err] "refused"`,
  printed `[display] str:42` for a string,
  and printed `[debug] DebugOnly` for a type with no `Display`.
- A 15-line standard-library `block_on` polled a future returning `Result<u32, String>` and printed `[future] Ok(5)`.
  That covers futures that need no runtime.
  A Tokio future still needs a Tokio runtime.
- A word adapter covers only parameters whose types are among the converter's
  supported borrowed types and primitive types.
  Across `fs-id`,
  `jsonc-edit`,
  `forbidden-strings` core and `file-enforcer` core,
  the measured coverage was 39 of 88 public free functions (44%).
  The per-crate counts were:
  - `fs-id`:
    1 of 2,
    because `resolve_fs_id` takes `&Path` and `resolve_fs_id_with` takes `ResolveOptions`.
  - `jsonc-edit`:
    5 of 21.
  - `forbidden-strings` core:
    1 of 1.
  - `file-enforcer` core:
    32 of 64.
  The count is a crude upper bound:
  it uses item visibility and does not prove that every public type is reachable from outside the crate.
- An alternative input form is a Rust expression.
  An expression can name structs,
  `Option`,
  closures,
  generic arguments with turbofish,
  and methods,
  and the compiler type-checks it.
  Counting all public free functions in the same four crates gives 88 of 88
  as a crude upper bound for expression input;
  methods are not included in that count.
- Blind JSON-first parsing differs from type-directed conversion:
  a word `42` becomes a JSON number before the target type is known,
  which breaks a path or string whose text is `42`.
  JSON for structs also needs a `serde` or `serde_json` dependency in every generated program.

The owner's answer 5 overruled the standard-library-only recommendation for async functions:
a future is awaited on a Tokio runtime from the called crate's own locked Tokio
when Tokio is among its dependencies,
and on a small standard-library executor otherwise;
a function that is not async is called outside any runtime.
That design is not prototyped yet.

Limits and assumptions:
- The word converter cannot call generic functions,
  methods,
  or functions taking structs and enums unless an expression mode or generated type-specific code is chosen.
- A wrong argument count fails at compile time,
  costing roughly a first-call compile,
  and no negative cache records the failure.
- The expression mode accepts arbitrary Rust source written by the caller.
  That is trusted the same way as writing a test or calling the crate directly.
- Building a crate runs the crate's `build.rs` and proc-macros and runs the crate's code.
  This tool has no sandbox around that trust boundary.

### Keeping builds correct, fast and inside the lock policy

Facts verified on this machine:

- Cargo's freshness check rebuilt a generated package after:
  - editing a file read through `include_str!` in a path dependency:
    build 136.2 ms,
    output changed from `data-one` to `data-two`;
  - editing a build-script input file watched by `cargo::rerun-if-changed`:
    build 102.2 ms,
    output changed from `build-one` to `build-two`;
  - editing the path dependency's Rust source:
    build 106.7 ms,
    output changed to `source-two`.
  All three used `cargo build --offline --locked` and the same shared target directory.
- Copying `package/fs-id/core-rust/Cargo.lock` into a generated package and
  building without `--locked` added only the generated root package `cli_fy_call` at version `0.0.0`.
  Every dependency version equaled the crate lock's version.
  A later `cargo build --locked` succeeded.
  The Cargo script copy behaved the same way,
  adding only root package `call` at version `0.0.0`.
- Running `cargo metadata` on a clean generated package took a median of 228.4 ms while `--no-deps` took 18.2 ms.
  Hashing all Rust files of `fs-id` took 2.3 ms for 10 files and 85,944 bytes;
  hashing all Rust files of `git-policy/cli` took 1199.2 ms for 4,801 files
  and 63,825,132 bytes in the measurement harness.
- The host Cargo configuration redirects intermediate build artifacts to `$CARGO_HOME/build/<workspace-path-hash>`
  (`doc/decision/cargo-build-dir-host-cache.md:27`),
  and `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` moved both final
  artifacts and intermediates into the measured cache entry.
- Repository policy (`rust-catalog.toml:15-41`) requires `minimumReleaseAge = 1440`,
  `trustPolicy = "no-downgrade"` and `trustLockfile = true`.
  The `cargo` shadow checks those rules for a repository workspace with a `Cargo.lock`;
  outside a repository with `rust-catalog.toml`,
  and in a workspace without a `Cargo.lock`,
  the shadow does nothing
  (`package/cargo-shadow/cli/README.md:132-134`).
  A generated directory under a user cache is therefore outside the shadow's
  policy check unless the tool copies and checks the called crate's lock itself.
  The owner's answer 9 puts the generated entry in the called crate's target directory instead of a user cache,
  and the tool still copies and checks the called crate's lock itself.

Design consequences:
- Never trust a tool-computed source hash to decide freshness.
  Invoke Cargo for every call so Cargo can check path dependencies,
  `include_str!` targets,
  build-script inputs,
  environment variables,
  `.cargo/config.toml` and the lockfile.
- Share one target directory and one build directory per crate,
  toolchain and profile,
  because changing only the generated `main.rs` in an already built target took a median of 92.5 ms over three runs
  (minimum 91.8 ms,
  maximum 133.8 ms).
  A fresh entry per function would rebuild the dependency graph for every function.
- Copy the called crate's `Cargo.lock` into the entry before building.
  On the first build,
  or after the source lock changes,
  allow Cargo to add the generated root package entry,
  compare every dependency version against the crate lock,
  and refuse the entry if any dependency version differs.
  Then run later calls with `--locked`.
  This keeps the resolved versions equal to the crate's own lock,
  whose versions the repository's policy already governs.

### Tools the options can rest on

Cargo scripts:
- Stable Cargo `1.100.1` refused a single `.rs` file with a Cargo frontmatter manifest:
  `error: running the file ... requires -Zscript`,
  exit 101.
  Default nightly `cargo 1.102.0-nightly` ran the same file with `-Zscript`.
- The tracking issue
  ([rust-lang/cargo#12207](https://github.com/rust-lang/cargo/issues/12207)) is open,
  and the stabilization pull request
  ([rust-lang/cargo#16569](https://github.com/rust-lang/cargo/pull/16569))
  was open and unmerged when checked on 2026-12-18.
  If it lands,
  Cargo script no longer needs nightly or `-Zscript`,
  which changes one con of that option.
- The Cargo unstable reference says single-file packages disallow `[workspace]`,
  `[lib]`,
  `[[bin]]` and several package fields,
  and that their default target directory and lockfile live under `$CARGO_HOME`
  ([Cargo unstable reference](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#script)).
- Passing an explicit lockfile path to a Cargo script used
  `-Zunstable-options --config resolver.lockfile-path=".../Cargo.lock"` and worked on the measured nightly.
  Without that extra unstable option,
  the generated lockfile sits in the build directory's hash subdirectory.
- The repository keeps Rust nightly at the latest release
  (`doc/planning/toolchain-always-latest.md:58`,
  `doc/planning/toolchain-always-latest.md:89`),
  and the owner's recorded rule is "Rust nightly should always be latest".

Generated Cargo packages:
- An ordinary package with `Cargo.toml` and `src/main.rs` built with stable
  `rustup run stable cargo build --offline` and with nightly.
- It has an ordinary `Cargo.lock` beside its manifest,
  so copying the crate lock needs no extra unstable Cargo option.
- It is not one of the two ways the owner named.

rust-script 0.36.0
([fornwall/rust-script tag 0.36.0](https://github.com/fornwall/rust-script/tree/0.36.0)):
- `--dep` accepts a package name or `name=version`
  ([`src/arguments.rs:100`](https://github.com/fornwall/rust-script/blob/0.36.0/src/arguments.rs#L100));
  it cannot express a path dependency.
  Path dependencies fit in its embedded manifest,
  with relative paths rewritten against the base path
  ([`src/manifest.rs:118`](https://github.com/fornwall/rust-script/blob/0.36.0/src/manifest.rs#L118),
  [`src/manifest.rs:1297-1313`](https://github.com/fornwall/rust-script/blob/0.36.0/src/manifest.rs#L1297-L1313)).
- Generated packages and binaries live under the user's `rust-script` cache
  ([`src/platform.rs:47-51`](https://github.com/fornwall/rust-script/blob/0.36.0/src/platform.rs#L47-L51)).
- For a script file,
  the cache id hashes the script path
  ([`src/main.rs:683`](https://github.com/fornwall/rust-script/blob/0.36.0/src/main.rs#L683)).
- The check that skips Cargo compares only the cached binary's time with the script's and manifest's modification times
  ([`src/main.rs:417-433`](https://github.com/fornwall/rust-script/blob/0.36.0/src/main.rs#L417-L433)).
  It does not see a changed path dependency,
  a changed `include_str!` target,
  or a changed build-script input.
- `rust-script` is not installed on this machine and is not in `chromapm.lock.json`.

evcxr 0.23.0:
- `evcxr` is a library around a Rust evaluation context.
  `EvalContext::eval` at `evcxr/src/eval_context.rs:485` evaluates a code string and returns `EvalOutputs`;
  `ContextState::add_dep` adds local path dependencies
  (`evcxr/src/eval_context.rs:1419`).
  Its crate dependencies include `libloading` and the `ra_ap_*` rust-analyzer crates (`evcxr/Cargo.toml`).
  Its README says the library is mainly for its Jupyter kernel and REPL and invites a note before another use
  ([Evcxr library README](https://github.com/evcxr/evcxr/blob/main/evcxr/README.md)).
- `evcxr_repl` has a `--disable-readline` option
  (`evcxr_repl/src/bin/evcxr.rs:251`) and reads stdin line by line with `read_line` when that option is set
  (`evcxr_repl/src/bin/evcxr.rs:239`,
  `evcxr_repl/src/bin/evcxr.rs:329-330`),
  so it needs no pseudo-terminal.
  The documentation's earlier claim that no noninteractive route was found was too narrow.
- Installing `evcxr_repl` needs the `rust-src` component
  ([crates.io: evcxr_repl 0.23.0](https://crates.io/crates/evcxr_repl/0.23.0));
  neither the binary nor `rust-src` is installed on this machine.
- Evcxr uses its own compilation and caching path;
  it does not copy the called crate's lock into a generated Cargo lock by itself.

rustdoc JSON and source parsing:
- `cargo rustdoc --offline --manifest-path ... --lib -- -Z unstable-options --output-format json`
  produced format version 61 JSON for the four coverage crates.
  Cold times were:
  - `fs-id`:
    3144.5 ms,
    280,408 bytes.
  - `jsonc-edit`:
    749.0 ms,
    692,455 bytes.
  - `forbidden-strings` core:
    3541.1 ms,
    270,596 bytes.
  - `file-enforcer` core:
    4848.2 ms,
    2,021,027 bytes.
  Reusing a target directory already populated by a call build took 1153.2 ms
  the first time and 479.5 ms the second time for `fs-id`.
- Rustdoc JSON gives accurate public names and signatures,
  requires nightly and `-Z unstable-options`,
  and its format version is unstable.
- `rustc` already reports a missing function with `error[E0425]: cannot find function ... in crate ...`;
  naming the available functions needs rustdoc JSON or source parsing.
- Parsing source with a crate such as `syn` needs a new catalog dependency,
  does not expand macros or evaluate `cfg`,
  and has to reconstruct visibility and re-exports.

Cache location,
eviction and platform paths:
- The `directories` crate already in `rust-catalog.toml` returns the platform cache directory on Linux,
  macOS and Windows.
  Reading `${XDG_CACHE_HOME:-$HOME/.cache}` by hand would miss macOS and Windows conventions.
- One entry per crate,
  toolchain and profile means the number of entries grows with crates used,
  not with calls or functions.
  The proposal has no age-based deletion;
  the user can delete the cache folder or ask for `--clear-cache`.
- A per-entry file lock around writing and building avoids two callers overwriting the same generated source.
  Cargo already locks its target directory for build output.

The owner's answer 9 overruled the per-user cache recommendation for this location:
entries live in the called crate's target directory,
the folder `cargo metadata` names;
a crate already built there lends its compiled dependencies to the first call,
and `cargo clean` removes the tool's entries with it.

### Where the package would live

Facts and naming rules:

- `package/fy/cli` is the Node `cli-fy`.
- `package/fs-id/core-rust` is the Rust sibling of `package/fs-id/core`.
- Rule `SGD` makes package paths singular and names a workspace package
  `@monochromatic-dev/` plus its path with `/` replaced by `-`.
- Rule `VGW` asks a folder name to say what its contents do;
  rule `MKY` asks a name to be clear to someone who knows only Git.
- In the measured tree,
  28 of 50 package names begin with `monochromatic-`,
  and CLI crates often pair a `monochromatic-*` package with a shorter binary,
  for example `package/file-enforcer/cli` has package name
  `monochromatic-file-enforcer-cli` and binary `file-enforcer`.
- A plain crate name such as `before-enter` or `terminal` also exists.

The owner question on the package path lists the concrete choices:
`package/fy/cli-rust` with Cargo package `monochromatic-rust-cli-fy` and binary `rust-cli-fy`,
`package/fy/rust-cli` with plain crate and binary `rust-cli-fy`,
or adding a Rust binary inside the existing `package/fy/cli`.

## Options

All options call a local crate through the same general shape:
a crate path or manifest path,
a function path,
and arguments.
The options differ in how they compile and cache the generated program,
and each option can use either plain argument words,
a Rust expression,
or both.
The owner questions choose the mechanism and the input mode separately.

### Option 1: Cargo script with one shared target per crate

How it works:
- Resolve the crate manifest and read its package name and library target
  name with `cargo metadata --no-deps --format-version 1` the first time an entry is created,
  or when the saved manifest information no longer matches.
- Keep one entry per crate,
  toolchain and profile under the user cache directory from `directories`.
  The entry holds `call.rs`,
  `lock/Cargo.lock`,
  a copy of the source lock,
  `target/` and `build/`.
- Write `call.rs` with a Cargo frontmatter manifest,
  the package path dependency and the function call.
  Write it only when its bytes change.
- Copy the crate's `Cargo.lock` to `lock/Cargo.lock` on first use or when the crate lock changes.
  Run Cargo without `--locked` only for that first or changed-lock build so
  Cargo adds the generated root package `call`,
  verify that no dependency version differs from the crate lock,
  then run with `--locked` on later calls.
- Invoke Cargo on every call with `-Zscript -Zunstable-options --config resolver.lockfile-path=...`
  and the entry's `target/` and `build/` directories,
  so Cargo decides freshness and runs the compiled binary.
  The measured prototype passed `--offline`;
  the tool should accept Cargo's network options rather than hard-code one.
- Overwrite `call.rs` when the function or arguments' generated code changes;
  Cargo reuses the build artifacts of the called crate and its dependencies.

The owner's answers modified this option in four places:
generated entries live in the called crate's target directory (answer 9),
an async future awaits on the called crate's own locked Tokio when it is a dependency
and on a small standard-library executor otherwise (answer 5),
a bare package name also searches this repository (answer 7),
and the tool adds `cargo_metadata` and `rustdoc-types` to `rust-catalog.toml` (answer 13).

Dependencies:
- Tool:
  Rust toolchain to build the tool,
  `clap` with derive for arguments,
  `serde` and `serde_json` for `cargo metadata` and rustdoc JSON,
  `toml` to compare lockfiles,
  `directories` for the cache path,
  `sha2` for the entry hash,
  `rustix` for the per-entry file lock,
  and `tempfile` for atomic file replacement.
  All are in `rust-catalog.toml`.
- Generated program:
  `std` only for the word converter,
  expression mode and autoref output handling,
  plus the called crate.
  If the owner chooses Tokio async or JSON words,
  the generated program also depends on `tokio` or `serde_json`.
- Tools and toolchains:
  nightly `cargo` and `rustc` with `-Zscript` and `-Zunstable-options`,
  plus a system linker.
  The measured versions were `cargo 1.102.0-nightly (7eba9fe95 2026-12-11)` and
  `rustc 1.102.0-nightly (781473635 2026-12-17)`.

What it stores or changes permanently:
- One cache entry per crate,
  toolchain and profile:
  `call.rs`,
  `lock/Cargo.lock`,
  `source-Cargo.lock`,
  `target/`,
  and `build/`.
- Nothing in the called crate or the checkout.
  The checkout's own `Cargo.lock` is not modified.
- Removing the cache entry or calling `--clear-cache` removes all of its artifacts.

Input and output:
```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```
The generated program prints:
```text
# measured result shape from resolve_fs_id on /
Ok(FsIdResolution { value: FsId("<identity>"), source: ZfsFsid, reason: None })
```
For a missing path it prints an error on stderr and exits 1 under the recommended error setting.
The measured run's identity value is omitted from this record.

Pros:
- One of the two ways the owner named.
- One generated source file per entry and one Cargo command on a hit.
- Measured hit path 22.2 ms median,
  against 21.1 ms for the bare Cargo control and a 1.06 median ratio to that control.
- Cargo handles path dependencies,
  `include_str!` targets,
  build-script inputs and lockfile changes.
- Copies the crate's lock and verifies dependency versions.

Cons:
- Needs nightly Cargo and two unstable options,
  `-Zscript` and `-Zunstable-options` for the explicit lockfile path.
  The stabilization pull request for Cargo script is open and unmerged.
- Single-file manifests disallow `[workspace]`,
  `[lib]` and `[[bin]]`.
- Without the owner's choice of expression input,
  it covers only 39 of 88 measured public free functions.

What would rule it out:
A requirement to use stable Cargo only,
or a decision to avoid the extra `-Zunstable-options` lockfile-path setting.

### Option 2: Generated ordinary Cargo package

This option is not one of the two ways the owner named.
It is offered because it avoids Cargo script's unstable flags and has an ordinary `Cargo.lock` path.

How it works:
- Keep one entry per crate,
  toolchain and profile with `Cargo.toml`,
  `src/main.rs`,
  `Cargo.lock`,
  `source-Cargo.lock`,
  `target/` and `build/`.
- Generate `Cargo.toml` with `publish = false`,
  an empty `[workspace]` and a path dependency on the called crate.
- Write `src/main.rs` when the generated call changes,
  copy and verify `Cargo.lock` as in Option 1,
  and always invoke `cargo build --locked` before running the binary in `target/debug/cli_fy_call`.
  The measured prototype passed `--offline`.
- Use the library target name from `cargo metadata`.

The owner's answers overruled parts of this option too:
answer 5 awaits async futures on the called crate's own locked Tokio when it is a dependency
and on a small standard-library executor otherwise,
answer 9 puts entries in the called crate's target directory,
and answer 13 adds `cargo_metadata` and `rustdoc-types` to `rust-catalog.toml`.
Answer 1 chose Option 1 over this option.

Dependencies:
- Tool:
  the same crate set as Option 1.
- Generated program:
  the same `std`-only converter,
  expression mode and output handling plus the called crate,
  with optional `tokio` or `serde_json` only if the owner chooses those modes.
- Tools and toolchains:
  stable or nightly `cargo`,
  `rustc` and a system linker.
  The measured stable versions were `cargo 1.100.1` and `rustc 1.100.1`;
  nightly measured the same run as Option 1.

What it stores or changes permanently:
- One entry per crate,
  toolchain and profile with `Cargo.toml`,
  `src/main.rs`,
  `Cargo.lock`,
  `source-Cargo.lock`,
  `target/` and `build/`.
- Nothing in the called crate or the checkout.

Input and output:
```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```
It prints the same `Ok(FsIdResolution { ... })` shape as Option 1.

Pros:
- Works with stable and nightly Cargo.
- The lockfile is an ordinary `Cargo.lock` beside `Cargo.toml`,
  so copying the crate lock needs no extra unstable Cargo setting.
- Measured hit path 32.6 ms median,
  with a 0.996 median ratio to its bare Cargo plus binary control.
- Reuses one target directory across functions of the same crate;
  changing only `src/main.rs` took 92.5 ms median.

Cons:
- Two generated files per entry instead of one.
- Measured hit path is about 10 ms slower than Option 1 because Cargo build
  and the binary are separate process starts.
- It departs from the two ways the owner named.
- Same coverage limit without expression input:
  39 of 88 public free functions.

What would rule it out:
A decision to keep only the two ways the owner named,
or a requirement to prefer the faster measured repeated-call path.

### Option 3: rust-script wrapper

How it works:
- Write a rust-script source file whose embedded Cargo manifest has the path dependency,
  then invoke the external `rust-script` binary on that file.
- `rust-script` generates a Cargo package in its own cache,
  compiles and runs the binary.
- A tool that wants correctness on edits must either touch or rewrite the script whenever any crate source,
  path dependency,
  `include_str!` target or build-script input changes,
  or pass `--force` on every call.
  Touching on changes requires a fingerprint of the same inputs Cargo already tracks.

Dependencies:
- Tool:
  the same wrapper crates as Option 1,
  plus the external `rust-script` 0.36.0 binary,
  which is not in `chromapm.lock.json` and is not installed.
- Generated program:
  `std` plus the called crate and its Cargo graph.
- Toolchains:
  Rust 1.74 or newer for `rust-script` itself,
  and Cargo plus rustc for its builds.

What it stores or changes permanently:
- `rust-script` writes generated packages under its own user cache and compiled binaries under its binary cache
  (`src/platform.rs:47-51`).
- The tool does not own the entry layout or the lock copy.
- Its freshness check compares only script and manifest modification times
  (`src/main.rs:417-433`).

Input and output:
```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```
Through the same generated program it prints the same result shape.
No timing was taken because the binary is absent.

Pros:
- One of the two ways the owner named.
- Handles embedded manifests and path dependencies in those manifests.
- With expression input it could cover 88 of 88 public free functions in the measured crates,
  because the expression is compiled by Cargo.

Cons:
- Freshness for path dependencies,
  `include_str!` targets and build-script inputs is not checked by `rust-script`.
  The tool must add the missing fingerprint work or force every call.
- Its cache and binary paths are outside the tool's lock-copy and verification.
- External binary `0.36.0` is not in the repository lock.
- Same word-adapter coverage limit,
  39 of 88,
  unless expression mode is added.

What would rule it out:
A requirement that every edit to a path dependency or non-Rust input takes
effect on the next call without forcing a rebuild or hashing the crate tree.

### Option 4: Per-crate dispatcher binary

How it works:
- Use rustdoc JSON to list the crate's public functions and generate one Rust
  source file with a dispatcher that accepts a function name and arguments.
- Compile the dispatcher once into one binary per crate,
  toolchain and profile;
  on a later call,
  select the function by name and call its generated adapter.
- The dispatcher avoids per-function generated source changes,
  but must re-read rustdoc JSON and recompile the whole dispatcher when the crate's API or source changes.

Dependencies:
- Tool:
  the same tool crates as Option 1,
  nightly `cargo rustdoc` with `-Z unstable-options --output-format json`,
  and a rustdoc JSON parser (`serde_json` and local structs,
  or a new `rustdoc-types` crate).
  The owner's answer 13 settled the parser choice by adding `rustdoc-types` and `cargo_metadata` to `rust-catalog.toml`,
  and answer 1 chose Option 1 over this option.
- Generated dispatcher:
  `std` plus the called crate and all conversion code generated for selected functions.
- Toolchains:
  nightly rustdoc plus Cargo and rustc.

What it stores or changes permanently:
- One dispatcher source and binary per crate,
  toolchain and profile,
  plus cached rustdoc JSON (measured 0.28 to 2.02 MB for the four crates).
- No change to the called crate.

Input and output:
```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```
It prints the same result shape when the selected function has a generated adapter;
with the same simple word adapter it still covers only 39 of 88 public free functions in the measured crates,
and it cannot accept a new Rust expression at run time.

Pros:
- One compile covers all functions that were generated into the dispatcher.
- Reuses the Cargo target directory and the copied lock.
- Could generate type-specific argument code from rustdoc signatures for
  concrete types where it knows how to build them.

Cons:
- Adds rustdoc JSON cost and instability before the first call.
- Dispatcher compile time grows with the number of functions selected;
  large crates such as the measured 2 MB JSON case are not measured for compile time.
- With the simple word adapter its coverage is 39 of 88,
  lower than hybrid expression input.
- A source edit recompiles the whole dispatcher rather than a small call file.

What would rule it out:
A workload where one call is made at a time to different crates,
or a refusal to depend on rustdoc's unstable JSON format.

### Option 5: evcxr used as a library

How it works:
- Add `evcxr` as a dependency of the tool,
  create an `EvalContext`,
  add the called crate with a local path dependency through `ContextState::add_dep`,
  and call `EvalContext::eval` with a Rust expression or call string.
- The expression is the call,
  so it can name structs,
  generics,
  closures and methods without a generated call file.
- No REPL prompts are involved when the library is called directly.

Dependencies:
- Tool:
  the `evcxr` crate `0.23.0` and its dependency graph,
  which includes `libloading`,
  `serde_json`,
  `toml`,
  `dirs` and the `ra_ap_*` rust-analyzer crates.
  These are not in `rust-catalog.toml`.
- Toolchain:
  Rust and Cargo that evcxr uses;
  the `rust-src` component is needed for the REPL distribution and for the full evaluator workflow.
- Generated code is the evaluated expression string.

What it stores or changes permanently:
- Evcxr's own compile directory and optional cache under its configuration or cache directories.
- Tool process memory holds the evaluation context;
  a one-shot invocation loses it at exit.
- No generated package in the tool's own cache unless the tool adds one.

Input and output:
The input is a Rust expression:
```text
// input expression to evcxr
monochromatic_fs_id::resolve_fs_id(std::path::Path::new("/"))
```
The library returns `EvalOutputs` containing display text and HTML;
the caller prints the text MIME entry.
No timing was taken because `evcxr` and `rust-src` are not installed.

Pros:
- Covers all 88 of 88 public free functions in the measured crates as expressions,
  in principle.
- Already handles expression compilation and display.
- Has an automatic Tokio runtime for `await` in its REPL and Jupyter use.

Cons:
- Adds a large dependency graph to the tool build.
- Does not copy and verify the called crate's Cargo.lock in the tool's entry;
  its own compilation and cache path owns resolution.
- Its README is aimed at its own Jupyter and REPL packages and asks to be contacted before other uses.
- No measurements of first-call or repeated-call cost were taken.

What would rule it out:
A requirement for a small tool dependency set,
or a requirement that the generated build use the repository's copied lock
and cache layout.

### Option 6: long-running evaluation helper

How it works:
- A long-lived helper process per crate keeps an `EvalContext` or loaded
  compiler state ready and receives calls over a pipe or Unix socket.
- The first call starts the helper;
  later calls reuse the loaded crate and evaluation context.

Dependencies:
- The `evcxr` library and `rust-src` as in Option 5,
  or a custom helper built on Cargo and rustc,
  plus an IPC protocol and process management.
- The tool's normal CLI and cache dependencies.

What it stores or changes permanently:
- A running process per crate or user,
  with compiled code and variables in memory,
  a socket path in the user's runtime directory,
  and evcxr's own cache.
- Crash or restart loses state and leaves a stale socket to detect.

Input and output:
The client sends the same call expression as Option 5;
the helper returns its text output.
Like Option 5 it has the crude expression bound of 88 of 88 public free functions;
no such helper exists in the repository and none was measured.

Pros:
- Amortizes loading a crate across many calls.
- Can keep variables and types between calls if that is ever wanted.

Cons:
- Adds a daemon lifecycle,
  protocol,
  concurrency and cleanup failures that one-shot Cargo does not have.
- Retains memory and state across calls.
- No measured workload requires it;
  the one-shot Cargo hit path measured 22 to 33 ms.

What would rule it out:
A requirement for stateless calls or no background process.

### Argument input modes

- Plain words through the compiler-inferred converter:
  covers 39 of 88 public free functions in the measured crates.
  Pros:
  shell-friendly,
  no Rust source typing,
  type inferred by the compiler.
  Cons:
  no structs,
  generics,
  methods or closures,
  and `resolve_fs_id_with` fails with E0308 on its `ResolveOptions` argument.
- Rust expression input:
  a `--expr` expression names any public function and constructs its arguments in Rust,
  so it covers 88 of 88 public free functions in the measured crates as a crude upper bound.
  Pros:
  covers structs,
  `Option`,
  generics with turbofish,
  closures and methods.
  Cons:
  every call is Rust source,
  shell quoting is awkward for plain paths,
  and the expression is trusted code.
  The compiler error for a wrong expression is normal Rust diagnostics.
- Both,
  with plain words as the default and an expression escape hatch:
  plain calls stay simple,
  and anything the word converter cannot express uses an expression.
  Pros:
  covers the measured 39 word-callable functions in the simple form and up to 88 functions through expressions.
  Cons:
  two input paths to document and test.
- JSON words parsed into target types with `serde_json`:
  only types that implement `Deserialize` or generated parsers can be built;
  it adds `serde` and `serde_json` to every generated program and requires
  handling numeric-looking paths and strings by target type.
  No coverage measurement of this mode was taken.

### Alternatives ruled out

- cdylib plus C FFI:
  Rust has no stable ABI for arbitrary functions,
  so every callable function needs a hand-written `extern "C"` wrapper.
  `package/fs-id/c-library` already exposes four hand-written C functions for `fs-id` (`src/lib.rs:129-238`),
  covering only one crate's chosen interface,
  not every function of every crate.
  It would also require editing the called crate to add wrappers.
- Dynamic library loading (`dylib`):
  the caller still has to compile against the function signature and a stable ABI is not available,
  so the compile remains and the generic coverage problem remains.
  Not probed.
- Proc-macro or `build.rs` in the called crate:
  a proc-macro would edit the called crate,
  breaking the untouched-crate requirement;
  a `build.rs` in the generated package still needs rustdoc JSON or source parsing to know types,
  which is the dispatcher or rustdoc work moved into the build.
  Not probed.
- Miri:
  `rustup component list --installed` has no `miri`,
  and `cargo miri --version` answered `'cargo-miri' is not installed for the toolchain`.
  Miri's README says isolation blocks host system APIs and shows `can't call foreign function`
  ([Miri README](https://github.com/rust-lang/miri/blob/master/README.md));
  `fs-id` calls `statfs` and spawns `df` and `findmnt`.
  Miri also still requires compiling the call.
- `cargo-eval`:
  another external script evaluator mentioned by evcxr's README;
  it has the same external-tool and cache-invalidation questions as Option 3.
- Per-crate `clap` commands:
  the status quo the owner rejected in favor of a general tool.

## Ranking

Ranking of compile mechanisms:
Cargo script (Option 1) > generated Cargo package (Option 2) >
rust-script (Option 3) > per-crate dispatcher (Option 4) > evcxr library (Option 5) > long-running helper (Option 6).

Reasons for each adjacent pair:

- Cargo script above generated package:
  both use Cargo freshness and copied locks,
  and their first-call medians differ by less than their spread;
  the Cargo script hit path measured 22.2 ms median against 32.6 ms for the generated package,
  and it is one of the two ways the owner named.
  The generated package is second because it works on stable Cargo and has an
  ordinary lockfile path without `-Zunstable-options`,
  at about 10 ms more per repeated call.
- Generated package above rust-script:
  both compile with Cargo,
  but the package always invokes Cargo with a copied and verified crate lock,
  while `rust-script`'s freshness check misses path-dependency and non-Rust
  inputs unless the tool adds its own fingerprint or forces rebuilds.
- rust-script above per-crate dispatcher:
  with expression input `rust-script` can cover 88 of 88 measured public free functions,
  while the dispatcher's simple adapter covers 39 of 88 and cannot accept a new Rust expression at run time;
  the dispatcher also pays rustdoc JSON before first use.
- Per-crate dispatcher above evcxr library:
  the dispatcher keeps the tool's Cargo target,
  copied lock and freshness model,
  while evcxr adds a large separate evaluator and its own dependency and cache path that does not copy the crate lock.
- evcxr library above long-running helper:
  both can evaluate expressions,
  but the library is one-shot and needs no daemon lifecycle;
  the helper adds process state and cleanup for an unmeasured gain.

Ranking of argument modes:
plain words plus expression escape hatch > expression only > plain words only > JSON words.

Reasons for each adjacent pair:

- Both forms above expression only:
  both cover the simple shell calls with plain words and still cover the
  measured 88 public free functions through expressions,
  while expression-only makes every path and string a quoted Rust expression.
- Expression only above plain words:
  expression input covers structs,
  generics,
  closures and methods and the measured 88 public free functions,
  while plain words cover only 39 of 88;
  the cost is quoting Rust for every call.
- Plain words above JSON words:
  plain words handle the 39 simple functions with no generated-program dependency,
  while JSON words add `serde_json` to every generated program and still need
  type-specific handling for paths and numbers.

## Measurements on this machine

### Conditions

- Repository root:
  this repository on `main`.
- Toolchain:
  `cargo 1.102.0-nightly (7eba9fe95 2026-12-11)`,
  `rustc 1.102.0-nightly (781473635 2026-12-17)`,
  stable `cargo 1.100.1 (3acc79c0c 2026-11-05)` and `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Function under test:
  `monochromatic_fs_id::resolve_fs_id`
  (`package/fs-id/core-rust/src/resolving_an_identity.rs:167`).
- Argument:
  `/`.
- Harness:
  [the measurement harness][measurement-harness].
- Raw output:
  [the measurement output][measurement-output].
- Every command in the harness ran inside one
  `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` scope with
  `-p MemoryMax=6G -p TasksMax=2048 -p CPUQuota=400%`.
  All Cargo commands ran sequentially inside that scope.
- Cargo ran `--offline`;
  all dependency sources were already in the local Cargo cache.
- The identity value printed by `resolve_fs_id` is replaced with `<identity>` in the committed raw output;
  nothing else is rewritten.

### Coverage of public free functions

Rustdoc JSON format version 61 was generated for four crates from the current tree.
Public free functions were counted from the `paths` map,
excluding items owned by impls or traits and keeping public functions only.

- `fs-id`:
  2 public free functions,
  1 callable by the simple word adapter.
- `jsonc-edit`:
  21 public free functions,
  5 callable.
- `forbidden-strings` core:
  1 public free function,
  1 callable.
- `file-enforcer` core:
  64 public free functions,
  32 callable.

Across the four crates the simple word adapter called 39 of 88 public free functions (44%).
Expression input has a crude upper bound of 88 of 88,
because any public free function can be named in a Rust expression;
methods are not counted.

### First call of the two Cargo mechanisms

Five fresh-entry trials per mechanism were interleaved;
each trial used a new cache directory and fresh target and build directories.

Cargo script (Option 1):
median 2332.6 ms,
minimum 2080.4 ms,
maximum 2606.8 ms,
sample standard deviation 197.7 ms,
mean 2342.5 ms.

Generated package (Option 2):
median 2548.8 ms,
minimum 2143.3 ms,
maximum 2570.1 ms,
sample standard deviation 192.5 ms,
mean 2426.8 ms.

The ranges overlap widely.
The median difference is 216.2 ms,
the mean difference is 84.3 ms,
and the sample standard deviations are about 193 to 198 ms;
a Welch t value computed from the means is about 0.68 with five trials each.
No first-call speed winner is claimed from this spread.

### Hit path measured as a whole against controls

Twenty interleaved rounds ran each arm inside the same scope.
The generated-package tool arm includes tool process start,
its file check and Cargo build plus binary start.
Its control is the same Cargo build and binary started directly by the harness.
The Cargo script tool arm includes tool process start,
its file check and the same Cargo script command;
its control is the Cargo script command alone.

Cargo script tool:
median 22.2 ms,
minimum 20.0 ms,
maximum 41.7 ms,
sample standard deviation 4.9 ms.

Cargo script control:
median 21.1 ms,
minimum 17.9 ms,
maximum 27.0 ms,
sample standard deviation 2.1 ms.

Tool over control ratio for Cargo script:
median 1.06,
range 0.90 to 1.83,
sample standard deviation 0.19.

Generated-package tool:
median 32.6 ms,
minimum 29.9 ms,
maximum 114.2 ms,
sample standard deviation 19.1 ms.

Generated-package control Cargo build:
median 29.9 ms,
minimum 27.6 ms,
maximum 33.7 ms,
sample standard deviation 1.5 ms.

Generated-package control binary alone:
median 3.1 ms,
minimum 2.5 ms,
maximum 3.4 ms,
sample standard deviation 0.2 ms.

Tool over control ratio for generated package:
median 1.00,
range 0.89 to 3.32,
sample standard deviation 0.54.
The 114.2 ms tool maximum is one round's outlier;
the median and the median ratio show the tool adds no measured cost beyond its Cargo control.

The final binary alone is 2.9 to 3.1 ms median,
but running it directly would skip Cargo's freshness check for path dependencies,
`include_str!`,
build scripts and lock changes.
That is why the recommended hit path invokes Cargo on every call.

A full `cargo metadata` call would add 228.4 ms median,
and a source hash would add 2.3 ms for `fs-id` up to 1199.2 ms for `git-policy/cli`.
The recommended hit path avoids both on a cache hit.
It reads the saved metadata file and compares the crate lock bytes.

### Other checks

Changing only `src/main.rs` in an already built generated entry and running
`cargo build --offline --locked` took a median of 92.5 ms over three runs
(minimum 91.8 ms,
maximum 133.8 ms).

Warm rustdoc JSON for `fs-id` into the call entry's target directory took
1153.2 ms the first time and 479.5 ms the second time,
and wrote 280,562 bytes.
Cold rustdoc times for the four coverage crates were:
`fs-id` 3144.5 ms,
`jsonc-edit` 749.0 ms,
`forbidden-strings` core 3541.1 ms,
`file-enforcer` core 4848.2 ms.

Lock copying:
- Generated package lock differed from the crate lock only by the generated
  root package `cli_fy_call` at version `0.0.0`.
  Every dependency version matched.
- Cargo script lock differed only by root package `call` at version `0.0.0`.
  Every dependency version matched.
- A later `cargo build --locked` succeeded for the generated package.

Cargo freshness after edits:
- `include_str!` target edit:
  `data-one` to `data-two`,
  136.2 ms.
- Build-script input edit:
  `build-one` to `build-two`,
  102.2 ms.
- Path dependency source edit:
  output `source-two`,
  106.7 ms.

Autoref probe on stable and nightly:
- `Result::Ok(42)`:
  exit 0,
  stdout `[result ok] 42`.
- `Result::Err("refused")`:
  exit 1,
  stderr `[result err] "refused"`.
- String:
  exit 0,
  stdout `[display] str:42`.
- `Debug`-only type:
  exit 0,
  stdout `[debug] DebugOnly`.
- Future returning `Result`:
  exit 0,
  stdout `[future] Ok(5)`.

Miri is absent:
`cargo miri --version` answered that `cargo-miri` is not installed for the nightly toolchain.

## Questions for the owner

All thirteen questions were answered by the owner on 2026-12-19 in the question tool;
the answers are recorded in
[the decision record][decision] under "The owner's answers on the Rust cli-fy design" and "Building it".
The owner also chose "Build now" after those answers.
Each question settles one choice.
Options are ranked best first for the job,
with the reason for each adjacent pair.
Answers 5,
7,
9 and 13 chose an option other than the marked recommendation,
and each of those sections names the answer where it stands.

### Question 1: How should a call be compiled

Options:

1. A Cargo script (Recommended):
   compiles one `.rs` file with a Cargo frontmatter manifest,
   needs nightly Cargo and `-Zscript`,
   and needs `-Zunstable-options` for an explicit lockfile path where the crate lock is copied.
   Pros:
   one of the two ways you named,
   one generated file,
   measured hit path 22.2 ms median,
   Cargo checks all source and build inputs.
   Cons:
   two unstable Cargo options,
   and the stabilization pull request is open and unmerged.
   It ranks above the generated package because its measured repeated-call
   path is about 10 ms faster and writes one generated file instead of two.
2. A generated ordinary Cargo package:
   writes `Cargo.toml` and `src/main.rs` and runs `cargo build` then the binary.
   Pros:
   works with stable Cargo and has an ordinary `Cargo.lock` beside the manifest,
   measured hit path 32.6 ms median,
   Cargo checks all source and build inputs.
   Cons:
   it is not one of your two named ways,
   two generated files,
   and about 10 ms more per repeated call than the Cargo script.
   It ranks below the Cargo script on measured hit time and above
   `rust-script` because it always copies and verifies the crate lock.
3. `rust-script`:
   calls the external `rust-script` 0.36.0 binary on a script file.
   Pros:
   one of the two ways you named,
   existing runner for embedded manifests and path dependencies,
   and expression mode can cover 88 of 88 functions.
   Cons:
   its freshness check ignores path dependencies,
   `include_str!` targets and build-script inputs,
   so the tool must add a fingerprint or force every call;
   cache and lock ownership sit outside the tool;
   the binary is not in the repository lock.
   It ranks below the generated package because its normal cache hit can run a stale binary after local edits.
4. A per-crate dispatcher binary:
   builds one binary per crate from rustdoc JSON with a branch per function.
   Pros:
   one compile covers several functions and reuses the target directory.
   Cons:
   needs rustdoc JSON,
   covers only 39 of 88 functions with the simple word converter,
   cannot accept a new Rust expression at run time,
   and recompiles the whole dispatcher on a source change.
   It ranks below `rust-script` because its measured coverage is lower and it adds rustdoc work before use.
5. `evcxr` as a library:
   embeds the `evcxr` 0.23.0 evaluation library and calls `EvalContext::eval`.
   Pros:
   expression input covers 88 of 88 functions in principle,
   and no REPL is needed.
   Cons:
   brings in the `evcxr` graph including rust-analyzer crates and `libloading`,
   and uses its own compilation and cache path outside the copied lock.
   It ranks below the dispatcher because it adds more dependency and cache ownership for a result it does not measure.
6. A long-running helper process:
   keeps an evaluator alive and sends calls over a socket or pipe.
   Pros:
   amortizes loading the crate across many calls.
   Cons:
   adds process lifecycle,
   state and cleanup with no measured need;
   one-shot calls already measure 22 to 33 ms.
   It ranks last because it adds failure modes without a measured workload
   that needs them.

### Question 2: How should arguments be given

Options:

1. Plain words plus a Rust expression escape hatch (Recommended):
   simple calls use words;
   a `--expr` expression handles structs,
   generics,
   methods and closures.
   Pros:
   covers the measured 39 word-callable functions simply and up to 88 through expressions,
   keeps shell calls short.
   Cons:
   two input paths to document and test,
   and an expression is trusted Rust source.
   It ranks above expression only because it keeps common calls simple.
2. Rust expression only:
   every call is one Rust expression compiled and run.
   Pros:
   covers 88 of 88 public free functions in the measured crates,
   no word converter needed.
   Cons:
   every path and string must be written as Rust and quoted in the shell.
   It ranks below the two-form choice because it makes simple calls noisy,
   and above plain words because it covers structs and generics.
3. Plain words only:
   every argument is a word converted by the compiler-inferred converter.
   Pros:
   simple shell interface,
   no generated Rust source from the caller.
   Cons:
   covers only 39 of 88 measured functions;
   `resolve_fs_id_with` cannot be called because its `ResolveOptions` argument fails with E0308.
   It ranks below expression input because coverage is less than half.
4. JSON words parsed into target types:
   arguments are JSON values or raw strings parsed into the parameter type.
   Pros:
   structured values could be passed from JSON.
   Cons:
   every generated program needs `serde_json`,
   target types need `Deserialize` or generated parsing,
   and numeric-looking paths need type-specific exceptions;
   no coverage was measured.
   It ranks last because it adds a dependency to every generated program without improving on expressions.

### Question 3: What should a call print

Options:

1. `Display` when the type implements it,
   otherwise `Debug` (Recommended):
   strings print as their text,
   domain types print their human text,
   and structs with no `Display` print `Debug`.
   Pros:
   matches `cli-fy`'s raw string printing,
   measured with stable autoref specialization,
   readable for types such as `FsId`.
   Cons:
   output differs by type and a `Display` implementation may omit fields.
   It ranks above the string-only rule because domain types with `Display` also print their text.
2. Raw strings and characters,
   `Debug` for other values:
   strings print without quotes and other values print `Debug`.
   Pros:
   close to `cli-fy`'s `console.log` for strings and objects.
   Cons:
   a type with a human `Display` still prints its `Debug` form.
   It ranks below the `Display` rule for domain types and above `Debug` always
   because strings match `cli-fy`.
3. `Debug` always:
   all values print with `{:?}`.
   Pros:
   one consistent format,
   shows fields and variants,
   good for scripts wanting Rust structure.
   Cons:
   strings carry quotes,
   unlike `cli-fy`.
   It ranks last for a human-facing counterpart because strings and domain types lose their plain text.

### Question 4: What should happen when the function returns an error

Options:

1. Print the error on stderr and exit nonzero (Recommended):
   `Result::Err` is a failed call;
   `Result::Ok` prints its value and exits zero.
   Pros:
   works in `cmd && next`,
   measured on stable Rust with autoref specialization,
   needs no type reading.
   Cons:
   a caller who wants to inspect `Err` as data must catch it in their own shell or expression.
   It ranks above exit zero because shell pipelines expect failure status.
2. Print the `Err` value like any result and exit zero:
   the call always succeeded at printing a value.
   Pros:
   easy to inspect errors as output.
   Cons:
   `cmd && next` runs after an error,
   which breaks normal command chains.
   It ranks second because it preserves the old behavior for inspection.
3. Exit nonzero only when `--fail-on-error` is passed:
   default is zero,
   an option makes errors fail.
   Pros:
   explicit choice at each call.
   Cons:
   scripts must remember the flag and the default still breaks `&&`.
   It ranks last because it makes the common safe behavior opt-in.

### Question 5: How should async functions be handled

Answered by answer 5,
which chose "Tokio if crate uses it (Recommended)" and overruled this proposal's recommendation of option 1:
a future is awaited on a Tokio runtime from the called crate's own locked Tokio
when Tokio is among its dependencies,
and on a small standard-library executor otherwise;
a function that is not async is called outside any runtime.
That design is not prototyped yet.

Options:

1. Await futures with a standard-library executor (Recommended):
   the generated program polls a returned future with a small `std`-only `block_on`.
   Pros:
   measured with a future returning `Result`,
   covers futures that need no runtime,
   no extra dependency.
   Cons:
   a Tokio future fails without a Tokio runtime;
   the four measured crates had zero async public free functions.
   It ranks above no async support because it costs no dependency and covers simple futures.
2. Add an optional Tokio runtime flag:
   a flag makes the generated program depend on `tokio` and run the call in a Tokio runtime.
   Pros:
   covers Tokio-based async functions.
   Cons:
   adds a Tokio dependency to the generated program and an unmeasured larger compile.
   It ranks below standard-library await because Tokio support is opt-in and costs compile time.
3. Do not support async:
   an async function must be wrapped by the caller into a synchronous function.
   Pros:
   simplest generated program,
   no runtime surprises.
   Cons:
   async functions cannot be called directly.
   It ranks last because it leaves async functions uncovered.

### Question 6: How should a wrong function name be reported

Options:

1. Show the compiler error,
   and offer `--list` through rustdoc JSON on demand (Recommended):
   normal calls pay no rustdoc cost;
   `--list` or a requested listing builds rustdoc JSON and lists public functions.
   Pros:
   compiler already reports E0425 with the missing name,
   listing is compiler-accurate and includes re-exports,
   measured warm cost 1153.2 ms first and 479.5 ms second.
   Cons:
   listing needs nightly rustdoc and unstable JSON format 61.
   It ranks above compiler-only because it offers an accurate list when needed.
2. Show only the compiler error:
   no rustdoc JSON and no parser dependency.
   Pros:
   no extra cost or unstable JSON.
   Cons:
   no way to list available functions from the tool.
   It ranks below on-demand listing because a wrong name gives no short list.
3. Parse source with a parser crate such as `syn` for a list:
   read the crate's source files and collect function names.
   Pros:
   no nightly rustdoc build.
   Cons:
   adds a crate not in `rust-catalog.toml`;
   misses macro-generated items and `cfg`,
   and must reconstruct visibility and re-exports.
   It ranks last because its list can disagree with the compiler.

### Question 7: How should a call find its crate

Answered by answer 7,
which chose "Also search repo by name" and overruled this proposal's recommendation of option 1:
a bare package name is found across this repository,
a search the proposal measured at about 160.8 ms a call without an index.

Options:

1. A manifest path or crate directory,
   plus package names inside the current Cargo workspace (Recommended):
   the positional crate word is a path;
   a bare package name works only where Cargo metadata finds it in the current workspace.
   Pros:
   works from any directory and any repository,
   no scanning,
   library target name comes from `cargo metadata`.
   Cons:
   from the repository root the caller writes `package/fs-id/core-rust/Cargo.toml` instead of the package name.
   It ranks above repository-wide search because it works everywhere without a per-call scan.
2. Option 1 plus a package-name search in the nearest repository's `package/*/*/Cargo.toml`:
   a bare package name is found across the monorepo.
   Pros:
   `rust-cli-fy monochromatic-fs-id resolve_fs_id /` can work from the repository root.
   Cons:
   adds a repository-specific index or a scan measured at about 160.8 ms per call without a cache.
   It ranks below path lookup because of that cost and repository coupling,
   and above registry lookup because it needs no network.
3. Also resolve crates.io or git crates by Cargo package spec:
   any crate Cargo can download.
   Pros:
   reaches crates outside the checkout.
   Cons:
   needs network,
   version choice and release policy;
   goes beyond every Rust library here.
   It ranks last for the repository job.

### Question 8: Which build profile should calls use

Options:

1. Debug by default with `--release` as an opt-in flag (Recommended):
   a call builds the debug profile unless asked otherwise.
   Pros:
   measured first call 2.3 to 2.5 s and changed-call rebuild 92.5 ms median;
   optimized called code is still available.
   Cons:
   two target profiles to cache and test;
   release compile time was not measured.
   It ranks above debug-only because optimization remains possible.
2. Debug only:
   all calls build debug artifacts.
   Pros:
   one profile and the fastest compile measured.
   Cons:
   no optimized called code.
   It ranks below the flag choice because optimization has a use.
3. Release by default:
   all calls build optimized artifacts.
   Pros:
   fastest called code.
   Cons:
   larger first-call compile,
   not measured here;
   repeated freshness checks still run Cargo.
   It ranks last because the measured CLI call latency favors debug and the release cost was not measured.

### Question 9: Where should generated entries and builds be cached

Answered by answer 9,
which chose "Called crate's target" and overruled this proposal's recommendation of option 1:
the folder is the one `cargo metadata` names,
a crate already built there lends its compiled dependencies to the first call,
and `cargo clean` removes the tool's entries with it.

Options:

1. Per-user cache directory from the `directories` crate (Recommended):
   one entry per crate,
   toolchain and profile under the platform cache folder,
   with shared `target/` and `build/` directories,
   manual deletion or `--clear-cache`,
   and no age-based deletion.
   Pros:
   shared across checkouts,
   one folder to remove,
   no repository or checkout pollution.
   Cons:
   persistent disk use and a hashed folder name.
   It ranks above per-checkout storage because it avoids duplicate target trees.
2. Per-checkout `.cache/rust-cli-fy`:
   entries live in the checkout.
   Pros:
   isolated per checkout and easy to see beside the repository.
   Cons:
   duplicate target directories and disk use per checkout;
   ignored files inside the repository.
   It ranks below the per-user cache for that duplication.
3. Inside the called crate's `target/rust-cli-fy`:
   entries sit beside the crate's build output.
   Pros:
   next to the crate.
   Cons:
   writes inside the called crate's folder,
   and cleaning the crate target deletes the tool cache too.
   It ranks last because it couples the cache to the called crate's own build output.

### Question 10: Where should the package live and what should its Cargo names be

Options:

1. `package/fy/cli-rust`,
   Cargo package `monochromatic-rust-cli-fy`,
   binary `rust-cli-fy` (Recommended):
   the folder sits beside `package/fy/cli`,
   the path mirrors `package/fs-id/core-rust`,
   the crate name follows the repository's common `monochromatic-*` CLI crate pattern seen in 28 of 50 package names,
   and the binary says Rust `cli-fy`.
   Pros:
   easy to find beside the Node command,
   no binary name collision,
   clear language in the folder name.
   Cons:
   a longer crate name and two packages in the `fy` family.
   It ranks above the plain-name option because the folder and binary tell a
   reader what it is and which language it uses.
2. `package/fy/rust-cli`,
   Cargo package and binary `rust-cli-fy`:
   plain crate name like `before-enter` or `terminal`.
   Pros:
   short crate name and clear binary.
   Cons:
   folder order differs from `package/fs-id/core-rust`.
   It ranks second because it is clear but less consistent with the Rust sibling convention.
3. Add a Rust binary inside the existing `package/fy/cli`:
   one folder beside the Node command.
   Pros:
   one `fy` folder.
   Cons:
   mixes TypeScript and Rust build systems in one package and the folder no longer names one language.
   It ranks last because it complicates the package's tasks and name.

### Question 11: What should the command be called

Options:

1. `rust-cli-fy` (Recommended):
   names the language and the `cli-fy` counterpart,
   and does not collide with the Node `cli-fy`.
   Pros:
   clear on `PATH`,
   direct invocation.
   Cons:
   longer than `cli-fy`.
   It ranks above the other names because it is unambiguous when both commands are installed.
2. `cli-fy-rs`:
   shorter Rust suffix form.
   Pros:
   keeps `cli-fy` visible and is short.
   Cons:
   `-rs` is less plain than `rust-`.
   It ranks second because it is clear but needs the suffix explained.
3. `cargo fy` (binary `cargo-fy`):
   a Cargo subcommand.
   Pros:
   Cargo users expect `cargo <verb>`.
   Cons:
   hides that it calls any local crate function and can collide with Cargo vocabulary.
   It ranks last because it obscures the direct command shape.

### Question 12: What should the command line look like

Options:

1. `rust-cli-fy <crate> <function> [argument]...`,
   with `rust-cli-fy --expr '<Rust expression>'` as the expression form
   (Recommended):
   the word form mirrors `cli-fy <specifier> <export> [args...]`.
   Pros:
   familiar shape,
   short calls,
   one flag selects the expression form.
   Cons:
   arguments that begin with `-` need a `--` separator.
   It ranks above subcommands because common calls stay as short as `cli-fy`.
2. Subcommands `rust-cli-fy call <crate> <function> [argument]...` and `rust-cli-fy eval '<expression>'`:
   each input form has its own verb.
   Pros:
   clearer help and error text per form.
   Cons:
   extra word on every call.
   It ranks below the flag form because of the extra word.
3. Flag-only grammar using `--manifest-path`,
   `--function` and repeated `--arg`:
   every input is named by a flag.
   Pros:
   explicit options and easy shell quoting of odd words.
   Cons:
   verbose for the common call.
   It ranks last for a command modeled on `cli-fy`.

### Question 13: Which dependencies may the tool use

Answered by answer 13,
which chose "Add cargo_metadata + rustdoc-types" and overruled this proposal's recommendation of option 1:
both crates enter `rust-catalog.toml` through the repository's dependency vetting,
and `rustdoc-types` has to match the format version of the nightly rustdoc it reads.

Options:

1. Only crates already in `rust-catalog.toml` (Recommended):
   `clap` derive,
   `serde` and `serde_json` for Cargo metadata and rustdoc JSON,
   `toml` for lockfile comparison,
   `directories` for platform cache paths,
   `sha2` for entry names,
   `rustix` for the per-entry file lock,
   and `tempfile` for atomic writes.
   Generated programs use only `std` plus the called crate,
   unless the owner chooses Tokio or JSON words.
   Pros:
   no new catalog entries,
   follows repository dependency policy.
   Cons:
   some metadata and rustdoc fields are parsed by local types.
   It ranks above adding typed crates because it adds no unused third-party code.
2. Add `cargo_metadata` and `rustdoc-types` to `rust-catalog.toml`:
   use typed metadata and rustdoc structures.
   Pros:
   typed parsing and less local structure code.
   Cons:
   two new catalog dependencies;
   `rustdoc-types` must track unstable format version 61.
   It ranks second because it adds dependencies for parsing convenience.
3. Standard library with as few crates as possible:
   hand-write argument parsing,
   platform cache path,
   lock parsing and file locking,
   with `serde_json` only for metadata.
   Pros:
   smallest dependency list.
   Cons:
   platform cache rules and file locking are easy to get wrong;
   duplicates existing repository utilities.
   It ranks last because the repository already has vetted crates for those jobs.

## Internal implementation choices

These are not owner questions;
they are details the tool owns unless the owner vetoes them.

- The entry folder name is a SHA-256 digest of the canonical crate manifest path,
  the toolchain version string and the profile name.
- The per-entry lock uses `rustix` file locking around writing generated source,
  copying a changed crate lock and building.
  It does not lock while running the compiled binary.
- The tool validates a function path as Rust identifier segments separated by `::`.
  Arguments and expressions never enter the shell;
  expressions are passed as generated Rust source by explicit caller choice.
- Generated files are written through a temporary file and rename so a partial file is not compiled.
- No cache entry is deleted by age.
  `--clear-cache` removes the cache root,
  and a user may delete it directly.
- The tool prints errors from Cargo and rustc on stderr and does not hide compiler diagnostics.

## What remains open and what was not measured

- Implementation of the accepted answers,
  built in pieces starting with the plain-word call end to end as the decision record's "Building it" records.
- No implementation exists;
  generated sources,
  cache keys and diagnostics are proposed or prototyped,
  not shipped behavior.
- Release-profile compile time was not measured.
- Compile time of large crates such as `git-policy/cli` was not measured.
- `rust-script`,
  `evcxr` library and the long-running helper were read from source or documentation,
  not installed or timed.
- The per-crate dispatcher and typed conversion from rustdoc JSON were not built or timed;
  coverage counts describe the measured simple word converter and the crude expression bound.
- Cross-compilation,
  registry crates,
  methods as top-level calls,
  generic functions without explicit type annotations and
  passing struct arguments through plain words remain outside the first proposal.

[decision]: ../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md
[measurement-harness]: rust-cli-fy-measurement-2026-12-19/measure-rust-cli-fy.ts
[measurement-output]: rust-cli-fy-measurement-2026-12-19/measurement-output.json
