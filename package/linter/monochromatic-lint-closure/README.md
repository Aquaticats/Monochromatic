# monochromatic-lint-closure

A Dylint library with one late lint,
`avoidable_closure`,
that reports a Rust closure expression unless a named function,
a loop,
or a `match` cannot replace it.
The decision and its evidence are in `doc/decision/rust-closure-lint-dylint.md` and `doc/planning/linter-selective-anonymous-functions.md`.
`monochromatic-lint` runs it for every Rust package as the rule `rust/avoidable-closure`
([the linter's Closure check](../monochromatic-lint/README.md#closure-check)),
so no package has a task of its own for it.
The library path is the rule's `library` option in `monochromatic-lint.config.jsonc`.
It replaced the syntax-only `rust/no-anonymous-functions` rule of `monochromatic-lint`;
that rule's removal and what a configuration that names it gets are in that section.

## Package name

The directory and crate are `package/linter/monochromatic-lint-closure`,
and the Dylint library is `monochromatic_lint_closure`.
The `monochromatic-lint-` prefix puts the package beside `monochromatic-lint` and its `.fuzz` sidecar and names the family it belongs to.
It is not a `.fuzz`,
`.bench` or `.conformance` sidecar,
so the sidecar suffix convention does not apply;
the directory segment is singular.
The crate name is also the string users write in `dylint_lib = "monochromatic_lint_closure"`,
and the lint name `avoidable_closure` is what follows `expect(` in a suppression.
The package is `publish = false`:
Dylint loads a library from a path or a Git URL,
not from crates.io.

## Criterion

The lint reports a closure unless both conditions hold:

- rustc's capture analysis says the closure captures something.
  The lint reads the minimal captures (`TypeckResults::closure_min_captures_flattened`),
  not `tcx.upvars_mentioned`,
  because edition 2021 precise capture makes `let _ = n` capture nothing while `upvars_mentioned` still lists `n`.
  Before edition 2021 the same source captures `n`;
  the fixture `edition_2018.rs` shows the difference.
- The callee is one that accepts only a closure carrying that captured state,
  or the closure is a direct call or method-call argument whose declared parameter requires `'static`.
  Parentheses are already absent from the compiler's IR.
  `Box::new(closure)` is looked through once,
  because that is how a closure reaches a `Box<dyn FnMut() + 'static>` parameter,
  and `AssertUnwindSafe(closure)` is looked through because that is how it reaches `catch_unwind`.

A callee that accepts only a closure is recognized by the compiler's resolved definition path
(its crate and module segments),
never by a name spelled in the source:

- `std::thread::scope`,
  `std::thread::Scope::spawn` and `std::thread::Builder::spawn_scoped`
  bound the callable by the scope and pass it no state parameter.
  A named function that reads a local fails with E0434,
  and a hand-written `FnOnce` type needs unstable features.
  A scope closure that captures nothing is still reported,
  because a named function with the scope reference as its parameter can replace it;
  the fixture `impossible_to_replace.rs` holds that control beside the allowed cases.
- `std::panic::catch_unwind` passes no argument,
  so the caught job must carry its state;
  a named function that reads a local fails with E0434.
- Tokio's `AsyncFdReadyGuard::try_io` and `AsyncFd::try_io` pass only the descriptor,
  so a closure carrying caller state has no named replacement either;
  the source signature was read in the locked Tokio,
  and the same named-function shape fails with E0434.

A closure with captures handed to one of these callees is left alone;
capture-free closures to the same callees stay reported because a named function can replace them.
Local functions that share those names do not match,
because the match uses the resolved definition path.

A callee parameter requires `'static` in two ways:

- Its type is a generic parameter,
  including an `impl Trait` argument,
  with a `TypeOutlives(parameter, 'static)` clause in the callee's `param_env`.
  `param_env` already includes the parent impl and trait clauses
  and the clauses that a supertrait such as `trait Task: 'static` implies
  (a measured fact:
  an explicit elaboration pass changed no fixture result,
  so the package does not have one).
- Its type is `Box<dyn Trait + 'static>`,
  written or implied by the default object bound.

Such a callee keeps or runs the callable after the call,
so a `for` loop or a `match` cannot replace the closure,
and when the closure owns state no named function can either.
Async closures are handled;
`async` blocks and `async fn` bodies are not closure expressions and are skipped.
Callees checked:
functions,
inherent and trait methods (concrete receiver,
generic receiver,
universal call syntax,
`dyn` receiver).

## Generated and foreign files

A closure is also skipped when its span lies in a file that the package's author did not write:
a file below `OUT_DIR` (build-script output such as Slint's `include_modules!` window code,
which is overwritten on every build),
and any file with an absolute path outside `CARGO_MANIFEST_DIR`.
Cargo exports both variables to the compiler process.
A package source reaches the compiler as a path relative to the package root,
so a relative path is always the package's own.
`..` components are resolved before the comparison,
and `OUT_DIR` wins over the manifest directory because a build script's output can sit inside the package's `target`
directory.
When the compiler was not started by cargo,
the manifest variable is absent and only `OUT_DIR` can exclude.
`src/own_source.rs` holds the decision with unit tests;
the fixture `generated_code.rs` includes one file from each case and one closure of the package's own as the
positive control.
The UI test exports `CARGO_MANIFEST_DIR` and `OUT_DIR` for the compiler processes it starts,
and `tests/outside/` holds the file that lies beside the package directory.
Measured effect:
before the change `package/music-player/desktop-app` reported 5252 closures and
`package-paused/terminal/app` 118 inside the generated `app.rs`;
see the measurement in `doc/planning/closure-lint-everywhere.md` and the end-to-end run recorded in
`doc/decision/rust-closure-lint-dylint.md`.

## Closures from macros

The decision:
a closure is reported only where its span is in the author's own code.
A closure that comes from an external macro expansion (a dependency's `macro_rules!`,
a derive,
a procedural macro such as the one behind Slint's `slint!`) is skipped,
because the author cannot rewrite it.
A closure the author writes as an argument of an external macro is checked normally,
and so is a closure written in the crate's own `macro_rules!` body.
rustc already refuses to report a lint inside external macros unless the lint declares `report_in_external_macro` (`rustc_middle/src/lint.rs`,
`lint_level`,
line 473 in the pinned nightly),
so the explicit span test in `src/lib.rs` is a second guard of the same policy;
removing it changed no fixture result (see the guard controls below),
while inverting it fails six fixtures.
The fixture `external_macro.rs` uses an auxiliary crate that stands in for a dependency.
No fixture covers a procedural macro;
the IDE run below is the only evidence that closures generated by one are skipped.

## Message and help

The message names the failed condition in neutral terms and lists the captured variables when there are any.
The help gives the remedy for that condition,
and for a captured closure it names the fast form for the callee it stands at:

- No captures:
  move the body into a named function and pass its path.
- A sort whose key comes from captured state (`sort_by`,
  `sort_by_key`,
  `sort_unstable_by`,
  `sort_unstable_by_key`):
  build a list of keys (or key and item pairs),
  sort that list,
  and use the order.
- A search over sorted items (`slice::partition_point`,
  `slice::binary_search_by`):
  use a search by key such as `binary_search_by_key` with the key as a function.
- Thinning an ordered map (`BTreeMap::retain`):
  iterate the entries with `step_by` and collect what is kept.
- Filtering a list or map in one pass (`Vec::retain`,
  `VecDeque::retain`,
  `HashMap::retain`,
  `HashSet::retain`):
  swap kept items to the front and shorten the list,
  or build the kept items into a new collection.
- `Option::ok_or_else`:
  use `let ... else` (or a `match`).
- `Option::map`:
  use a `match` on `Some` and `None`.
- A walk over all items (`Iterator::for_each`,
  `Iterator::try_for_each`):
  use a `for` loop over all items.
- `Iterator::map`,
  `Iterator::filter_map` or `Iterator::flat_map` feeding `collect`,
  `sum` or `extend`:
  pass a named function by path and carry what it captured alongside with `zip(std::iter::repeat(setting))`,
  as in `values.iter().zip(std::iter::repeat(setting)).map(convert).collect()`;
  a table that never changes belongs in a `const` inside that function.
  A loop with `push` was measured at 15 times the closure time for 16-bit samples,
  3.9 times for a table and 1.3 to 1.5 times for 24-bit samples.
- Any other callee,
  or a callee that is not a declared function:
  replace the closure with a named function that takes the state as parameters,
  or with the same operation written without a closure;
  the replacement must do no more work than the closure did.

Every captured-closure help also says to attach the suppression attribute when the callee keeps the state past the call.
- A let-bound closure:
  pass the closure directly to the call,
  restructure with a named function,
  doing no more work than the closure did,
  or attach the attribute to the `let` statement (see the next section).

## Suppression

Suppression is rustc's own:
put

```text
#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "the callee keeps the state"))]
```

on the closure argument or on an enclosing item.
`expect` makes rustc report an expectation that suppresses nothing (`unfulfilled_lint_expectations`),
so stale suppressions surface by themselves;
`allow` works too but does not.
The `cfg_attr(dylint_lib = ..)` wrapper keeps the attribute inert when the library is not loaded,
so plain `cargo check` and rust-analyzer do not see an unknown lint.

Verified placements (fixture `suppression.rs`):

- On a call argument:
  `std::thread::spawn(#[cfg_attr(..)] move || ..)` works on stable-compatible syntax.
- On an enclosing item,
  and on a `let` statement.
- Not on a `let` initializer:
  `let f = #[cfg_attr(..)] move || n;` is rejected by rustc with E0658 (fixture `suppression_let_initializer.rs`).
  The lint's help for a let-bound closure says so.
- A misspelled lint name inside `expect` draws rustc's `unknown_lints` warning and suppresses nothing.
- An attribute for another library name suppresses nothing.

### Required check-cfg entry

Every package that uses the attribute needs this in its `Cargo.toml`,
or rustc warns about an unexpected `cfg` name `dylint_lib`:

```toml
[lints.rust.unexpected_cfgs]
level = "warn"
check-cfg = ["cfg(dylint_lib, values(any()))"]
```

Package `Cargo.toml` files are managed by file-enforcer,
so the entry belongs in the file-enforcer configuration,
not in a hand edit.

## Usage

### Toolchain

A `rust-toolchain.toml` in this directory names the compiler.
The channel is the dated nightly that `chromapm.lock.json`'s `rust` row records,
with the components `llvm-tools-preview` and `rustc-dev`.
A Dylint library links rustc's own crates,
and that pair is the one `cargo dylint` writes into the crate it builds its driver from.
The file decides two things at once,
which is why it sits here and not in a task.
`cargo dylint` reads the driver's toolchain name from `rustup show active-toolchain` in this directory,
and it builds the library with the `cargo` the directory resolves.
`cargo-dylint` and `dylint-link` come from the lock's own rows.

The file is generated and owned.
`pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file` writes it from the lock.
`chromapm:update:daily` runs that in the same commit as a nightly move.
`package/monorepo-task/core-exec/src/rust-toolchain-file.unit.test.ts` fails when the file and the lock disagree,
including when the file names an older nightly,
and when the rust row stops installing `rustc-dev`.
Do not edit it.
Edit the plan or the lock.

A person has to do nothing to get the rule.
`pants --no-pantsd run //:lint.monochromatic-lint` runs the linter with the rustup proxies first in `PATH`,
and with `RUSTUP_TOOLCHAIN` naming the lock's toolchain.
It warms the driver first with the linter's own warm command,
so neither the toolchain variable nor the driver is a step someone remembers.
That body is `package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`.
`cargo dylint` caches its driver in `~/.dylint_drivers`,
and the optional `DYLINT_DRIVER_PATH` moves it.
The warm runs on every lint run.
It costs 0.2 to 0.4 seconds when the driver is current,
and the build when it is not.

A nightly that moves rustc's internal API can break the lint source,
and this one does.
On 2026-11-29 the lock named `nightly-2026-11-29`,
and `dylint_linting` 6.4.0 does not compile on that compiler.
The compiler refuses it over a private `ErrorOutputType`.
So the driver cannot be built,
and the rule reports a `core/processing-failure` at each package's `Cargo.toml` with exit status `2`,
instead of checking anything.
The measurements,
and what unblocks it,
are in `package/linter/monochromatic-lint/doc/dylint-on-this-machine-2026-11-29/README.md`.
Until a `cargo-dylint` release carries upstream's fix,
build the library and run the tests after a lock move,
and fix the source if the compiler's API changed.
The `dylint_linting` and `dylint_testing` crates and the two tools must stay on the same Dylint release.

#### What a nightly bump has needed so far

Measured on `nightly-2026-11-16`:

- No Dylint release had to change.
  Dylint publishes when a nightly breaks its crates;
  the newest `dylint_linting`,
  6.4.0 (published 2026-11-10),
  compiles against this nightly,
  its own lint template pins `nightly-2026-08-20`,
  and the crates and tools were already on 6.4.0.
  A compile failure after a bump is therefore first a question about this crate's own source,
  not about the version floor.
- `src/lib.rs` enables `#![feature(default_field_values)]`.
  The `declare_lint!` macro builds its `Lint` record with a struct update that leaves defaulted fields out,
  and that macro does not carry a permission of its own for the feature,
  so the crate that expands it must enable the feature.
- `src/static_bound.rs` reads the callee's environment through `non_trait_clauses().iter()`.
  `ParamEnv::caller_bounds()` returns a caller-bounds accessor over clause filters rather than a list,
  and the outlives clauses this lint reads are non-trait clauses.

Added on 2026-12-15 for `nightly-2026-12-15`:

- `dylint_linting` 6.6.0's combined `declare_late_lint!` passes the lint description to
  rustc's `declare_lint!` without the comma after it that the compiler's macro requires
  (`dylint_linting-6.6.0/src/lib.rs:322`).
  `src/declaration.rs` calls `dylint_library!`,
  `declare_lint!`,
  and `declare_lint_pass!` separately and writes the comma,
  then registers the pass through `register_lints`.
- `Ty::kind()` returns the `DefId` by value,
  so `src/placement.rs` passes it to `def_kind`
  and returns it without dereferencing.
- The compiler's E0658 diagnostic for an expression attribute gained the note
  `attributes can be applied to statements`;
  the golden output of `suppression_let_initializer.rs` carries that note.

The driver the tests and the linter build can fail before either reaches this package's code;
`doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md` (repository root) records that failure and its workaround.

Pants runs every Cargo target of this package through `bin/cargo-with-lock-toolchain.ts`,
which each target starts through the repository's `node`.
The wrapper reads the channel from the nearest `rust-toolchain.toml` or,
when a package has none,
from `chromapm.lock.json`,
puts the directory holding `rustup` first on `PATH`,
and starts Cargo through that proxy.
The proxy sets `RUSTUP_TOOLCHAIN` for `dylint-link` and for the driver build Dylint sanitizes,
as Mise's environment did before the Pants targets became the task source.
The package's `bless` and `run` targets spawn the same wrapper.

### Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/linter/monochromatic-lint-closure:<task>`.
The `run` task lints another package with every target compiled;
`monochromatic-lint` itself checks only the library and the binaries,
so `run` shows what that exemption of tests,
examples and benchmarks leaves out.

The aggregate tasks carry the names `build` and `lint`,
as in the sibling packages,
so the root `build` and `lint` tasks fan out to them in every session.
A session whose tools are not installed yet runs `pants --no-pantsd run //:chromapm.install` first.

### Building the target with the library's toolchain

Dylint builds the linted package with the toolchain that built the library,
so the target must compile on that nightly.
The IDE package (`package/ide/app`) has no `rust-toolchain` file and builds in a container image on the floating stable channel;
it compiled on `nightly-2026-10-17` in the stage-1 run,
so no incompatibility showed.
Only code that compiles under the chosen features,
`cfg` and targets is linted,
so pass `--all-targets` (the `run` task does) to reach test sidecars and examples.
Neither the `run` task nor the linter stages a copy of the library:
`cargo dylint --path <this package>` builds the library itself and finds it under the name Dylint expects (measured on 2026-10-19 under the shared cargo build directory;
the IDE task removed on the same day staged one because it set its own `CARGO_BUILD_BUILD_DIR`).
[The Dylint note][dylint-build-directory] explains where the shared `build.build-dir` in `~/.cargo/config.toml` puts `dylint-link`'s `lib<name>@<toolchain>.so` copy,
and why `cargo dylint --lib-path target/debug/lib<name>.so` fails with a filename that does not have the required form.

## Limits

- Wrappers between the closure and the bound are not recognised,
  so the closure stays reported:
  `Arc::new(closure)`,
  `Some(closure)`,
  tuple-struct constructors,
  struct fields,
  `Option<F>`,
  `Rc::new(closure)`,
  and `Box::leak(Box::new(closure))` into a `&'static dyn` parameter.
  `Box::new` is the only wrapper looked through.
  Fixture `known_gaps.rs` holds one case per gap,
  each marked `GAP`,
  so a future fix flips the marker.
- A callee that is a value of fn-trait type (a generic `G: Fn(..)`,
  a `Box<dyn Fn(..)>`,
  a function pointer) has no declared parameter list to read and stays reported.
- Only code that compiles is linted:
  features,
  `cfg` and the selected targets decide coverage.
- The library is coupled to one nightly.
  The compiler's internal API moves between nightlies;
  a new nightly in `chromapm.lock.json` means rebuilding and rerunning the tests,
  and fixing the source when the API moved.
- Linux x86_64 only was exercised.
- The Slint-generated window type was unverified before stage 1;
  the IDE run below shows its `on_*` setters resolve under rustc.

## Tests

- `tests/ui/*.rs` are UI fixtures run by `dylint_testing` (a `compiletest_rs` harness) against the golden `.stderr` files.
  Each closure line is preceded by a hand-written marker such as `// verdict: allowed`,
  `reported`,
  `reported 2`,
  `suppressed`,
  `unfulfilled`,
  `unknown-lint` or `error E0658`.
- `src/verdict_tests.rs` compares each golden file with the markers,
  independently of the lint,
  so a wrongly blessed verdict fails.
  Its own controls prove it flags an unmarked report,
  a missing report,
  and an unknown diagnostic.
- `src/message_tests.rs` unit-tests the wording branches and that no message uses a judging word.
- `src/own_source_tests.rs` unit-tests the generated and foreign file decision:
  relative and absolute paths inside the package,
  paths outside the package,
  a sibling sharing the package's name prefix,
  build-script output,
  `..` components,
  an absent manifest directory and a relative output directory.
- `src/test_scratch_tests.rs` checks that the scratch root `src/test_scratch.rs` returns
  is not under the system temporary directory.
- Fixtures:
  `kept_by_callee.rs` (each allowed case with a twin that drops `'static` and must be reported;
  the two std callees `thread::spawn` and `Builder::spawn` have no twin because their bound lives in std),
  `impossible_to_replace.rs` (closures only a closure can fill,
  capture-free controls,
  and local functions whose names match a standard callee),
  `fast_form_help.rs` (one closure per known fast replacement and one unknown callee),
  `not_kept_by_callee.rs`,
  `known_gaps.rs`,
  `adversarial.rs`,
  `edition_2018.rs`,
  `external_macro.rs` with `auxiliary/external_macro.rs`,
  `suppression.rs`,
  `suppression_let_initializer.rs`.
- The staging step in `src/ui_tests.rs` pads golden files that end in a warning summary with the blank line rustc prints,
  because the repository's commit policy trims every text file to one final newline.
- `compiletest_rs` replaces the fixture directory name inside the output with `$DIR`,
  so the fixtures live in `tests/ui` and not `ui`,
  where the text `ui` inside words such as `required` would be corrupted.
- `bless` is needed after an intended change:
  review the `.stderr` diff against the markers,
  then commit.

### Guard controls seen failing

Each guard was disabled in turn,
the tests were run,
and the source was restored;
the first column is the change,
the rest is what failed.
The driver and results are not part of the package.

- Parameter-type branch always false:
  every fixture file with an allowed case failed.
- `dyn` object branch always false:
  `kept_by_callee.rs`;
  always true:
  `kept_by_callee.rs` and `not_kept_by_callee.rs`.
- `Box::new` look-through disabled:
  `known_gaps.rs` and `kept_by_callee.rs`;
  applied to any single-argument call:
  all fixtures.
- Box not unwrapped in the parameter type:
  `kept_by_callee.rs`.
- Captures from `upvars_mentioned` instead of minimal captures:
  six fixtures,
  including the `let _ = n` case in `adversarial.rs` that stops being reported.
- Captures forced empty:
  six fixtures.
- External-macro test inverted:
  six fixtures;
  removed:
  nothing failed (redundant with rustc,
  see above).
- Closure-kind filter removed:
  `kept_by_callee.rs` and `not_kept_by_callee.rs` (the inner coroutine of an async closure,
  and the `async` block).
- Argument index forced to zero:
  `kept_by_callee.rs`;
  method receiver not counted as parameter zero:
  `kept_by_callee.rs`.
- Constructors accepted as declared functions:
  `known_gaps.rs`.
- Capture names not deduplicated:
  `adversarial.rs`.
- Let initializer classified as another position:
  three fixtures.
- Captures condition dropped:
  `adversarial.rs` and `not_kept_by_callee.rs`;
  callee condition dropped:
  six fixtures.
- Explicit supertrait elaboration removed:
  nothing failed,
  so the elaboration was deleted.

## Clippy suppression

`src/declaration.rs` carries `#![allow(clippy::disallowed_methods)]`.
`src/test_scratch_tests.rs` carries an `#[expect(clippy::disallowed_methods)]`
on the test that compares the scratch root against the system temporary directory without writing there.
The repository root `clippy.toml` bans `std::result::Result::unwrap` through `disallowed-methods`.
`dylint_linting::dylint_library!` calls `CString::new(..).unwrap()`
(`dylint_linting` 6.2.0,
`src/lib.rs`,
line 262).
Clippy's configuration has no per-path exemption,
and a package-level `clippy.toml` would replace the fleet-wide ban for this whole package.
An allow attribute on a macro call is itself rejected by rustc (`unused_attributes`),
so the calls live in one module and that module carries the allow.

## Stage-1 measurements on the IDE

Lint run over a disposable copy of the 67-closure IDE snapshot with `cargo dylint --all-targets`,
offline,
on the dated nightly.
62 of the 67 listed closure sites pass.
The five reported:
`src/native/language/actions.rs:134` (let-bound),
`src/native/minimap_build.rs:399` (now `src/native/minimap_worker.rs`,
renamed on 2026-10-21;
the `catch_unwind` sits near line 268 there) and `src/native/tile_build.rs:140` (`catch_unwind(AssertUnwindSafe(..))`,
whose callee is a tuple-struct constructor and which has no `'static` bound anyway),
and `src/syntax_loader.rs:188` and `:311` (`tree_house` callbacks taking `impl FnMut` without `'static`).
All 37 Slint `on_*` setter sites resolve and pass.
The lint also reports 78 closures outside the 67:
46 under `tests/`,
27 in `*_tests.rs` files,
and 5 in `src/bin` (all inside macro arguments such as `json_value!`,
which the syntax-only rule cannot see).
Wall time of `cargo check --all-targets` after touching the crate:
median 2.72 s (n = 10,
standard deviation 0.16 s);
with `cargo dylint` and the release library:
median 3.12 s (n = 10,
standard deviation 0.22 s);
load average stayed below 8.

## Stage-2a re-run on the shared nightly

On 2026-10-18 the tests,
Clippy,
`cargo fmt --check` and the IDE run were repeated on `nightly-2026-10-18`,
the nightly that `mise.lock` resolved after `rustc-dev` joined the shared toolchain,
with no source change.
All 13 tests passed.
The IDE run reported the same 84 warnings at the same locations as stage 1:
62 of the 67 listed sites pass and the same five are reported.
Dylint's driver cache in `~/.dylint_drivers` held 42 MB after the first run.
The notes on offline fetching and on the IDE build directory are in `doc/troubleshooting/dylint-library-tests-and-shared-build-dir.md`.

[dylint-build-directory]: ../../../doc/troubleshooting/dylint-library-tests-and-shared-build-dir.md#a-separate-cargo-build-directory-moves-the-toolchain-named-library-copy
