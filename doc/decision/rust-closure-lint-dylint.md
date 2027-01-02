# Rust closure rule as a Dylint lint

## Accepted decision

On 2026-10-18 the user chose,
from three options,
a rustc-driver lint through Dylint plus comment directives.
The alternatives were a callee allow-list in `monochromatic-lint` and a type criterion inside `monochromatic-lint`
with a build-generated load.
The evidence is in [the proposal][proposal],
sections "Spike results",
"Research results" and "Round two results".

The Rust closure rule becomes a Dylint library lint.
It reports a closure unless two things hold:
the closure captures state,
and it is a direct argument whose callee parameter requires `'static`
(so the callee keeps the state past the call and no named function,
loop,
or `match` can replace the closure).
rustc answers both questions:
captures from `tcx.upvars_mentioned`,
the bound from the callee's `TypeOutlives` clauses.

## Suppression

The Dylint lint is suppressed with rustc's own attributes:
`#[cfg_attr(dylint_lib = "<library>", expect(<lint>, reason = "..."))]` on the closure argument or an enclosing item.
rustc then reports an expectation that suppresses nothing (`unfulfilled_lint_expectations`).
The comment directives of `doc/planning/rust-linter-oxlint-parity.md` (decision D2) remain decided for
`monochromatic-lint`'s own rules;
they are a separate piece of work and the Dylint lint does not use them.
If the owner meant the comment form for the Dylint lint too,
that reading was not asked and is open to veto.

## What the user approved with the choice

- Using the Dylint crates (`dylint_linting`,
  `dylint_testing`,
  `cargo-dylint`,
  `dylint-link`).
- The `rustc-dev` toolchain component for the package that builds the lint.

## Root toolchain change approved on 2026-10-18

Stage 1 kept the lint's toolchain package-local (a dated nightly in the package) because the root toolchain was not
approved to change.
On 2026-10-18 the owner answered three questions through the question tool,
and stage 2a carries them out:

- Add `rustc-dev` to the shared floating nightly.
  `mise.no-env.toml` lists the component and the tools `cargo-dylint` and `dylint-link`,
  `mise.toml` is regenerated from it with file-enforcer,
  and `mise.lock` records the tools and the new component list.
  Changing the component list changes the locked options of the `rust` entry,
  so refreshing the lock also moved the floating nightly from `nightly-2026-10-17` to `nightly-2026-10-18`.
  Note 2026-12-15T17:48:19-05:00:
  `mise.no-env.toml` is gone since the Rust file-enforcer cutover of 2026-10-31 (`7bbe5719d5`),
  the root `mise.toml` is hand-written,
  and `mise.lock` was deleted on 2026-10-26 (`4cb480344f`).
  The `rustc-dev` component and the `cargo-dylint` and `dylint-link` tools are declared in
  `chromapm.plan.jsonc` and resolved in `chromapm.lock.json`;
  the Dylint library's `rust-toolchain.toml` is generated from the lock's `rust` row
  by `mise run chromapm:rust-toolchain-file`.
- Exempt `**/tests/ui/**` from `rust/no-anonymous-functions` in `monochromatic-lint.config.jsonc`,
  because the lint's fixtures contain closures on purpose
  (the exemption was removed together with the rule,
  see the section "Removal of `rust/no-anonymous-functions`").
- The two stray mise symlinks under `~/.local/share/mise/installs` were repaired by the coordinator.

The package therefore has no `rust-toolchain.toml` and no `RUSTUP_TOOLCHAIN` override;
it uses the root toolchain and its aggregate tasks are named `build` and `lint` again,
so the root fan-out reaches them.
Still not approved:
any other change to the root toolchain declaration,
a pin of the nightly,
an edit to the IDE package,
a push,
or a publish.
A floating-nightly upgrade can break the lint source,
because rustc's internal API moves;
the package README says so.

## Staging

1. A new package for the lint with tests that include positive controls and adversarial cases,
   a README,
   and tasks in its `mise.toml`.
   No change to the IDE package.
2. Run it over the IDE,
   record the verdicts for the 67 closures,
   and propose the attribute placement and the
   `check-cfg` entry the IDE needs (package `Cargo.toml` files are managed by file-enforcer).
3. After review:
   the IDE integration,
   the five known reports,
   and the fate of the syntax-only `rust/no-anonymous-functions` rule in `monochromatic-lint`.

## Removal of `rust/no-anonymous-functions`

On 2026-10-18,
after the IDE gate landed (stage 2b),
the owner decided through the question tool to remove the syntax-only `rust/no-anonymous-functions` rule
of `package/linter/monochromatic-lint` altogether,
repo-wide.
This closes the third staging step.
No other rule is loosened:
`rust/max-lines`,
`rust/require-rustdoc`,
`rust/tests-in-sidecars`,
`rust/require-explicit-types`,
and the Markdown rules are unchanged.

What was removed:

- The rule module and its tests,
  its settings key,
  its dispatch arms (host files and virtual Rust in fences and doc tests),
  its entry in `--rules` and in the starter configuration,
  and its rule identifier.
- The rule's setting and the `ui-fixture-exemptions` block in `monochromatic-lint.config.jsonc`
  (the block existed only to exempt the lint's UI fixtures from this rule).
- The fuzz and mutation plumbing that named the rule.

What a configuration that still names the rule gets:
an unknown built-in rule,
the same setup error as any other unregistered rule id
(`Unknown built-in rule rust/no-anonymous-functions.`,
exit status 2,
nothing linted).
The linter has no aliases or deprecation list for removed ids,
so no special case was added.

What replaced it:
the Dylint lint `avoidable_closure` of `package/linter/monochromatic-lint-closure`,
run by a package's own `lint:closures` task.
Only `package/ide/app` has that task today.
Note of 2026-10-19:
`monochromatic-lint` now runs the lint for every Rust package as the rule `rust/avoidable-closure`,
and the IDE task was removed;
see the section "Implementation of 2026-10-19" at the end of this record.

Consequences:

- Rust packages other than the IDE no longer have any closure check
  until each gets its own `lint:closures` Dylint gate.
  Before the removal,
  the syntax-only rule reported at warning severity in every package.
- The lint's known limits (section "Known limits to carry into the lint's README") apply to the only gate that remains.
  Wrappers such as `Arc::new(closure)` are not recognised,
  and only code that compiles is linted,
  so features,
  `cfg`,
  and the selected targets decide coverage.
- Closures inside macro arguments that the syntax-only rule never saw are reported by the Dylint lint
  where the closure span is in the author's own code.

## Owner requirement of 2026-10-19

Asked whether to add a `lint:closures` gate to the other Rust packages,
the owner answered through the question tool that `avoidable_closure` should be enabled by default everywhere in
the linter,
and that there should be no separate `lint:closures` task.
The owner had taken the closure check for a built-in rule of `monochromatic-lint` enabled everywhere;
it was until the removal of 2026-10-18,
and the consequence above (only the IDE keeps a check) was not known to them.
The mechanism is not decided:
the lint needs rustc type information,
so `monochromatic-lint` would have to run the Dylint library over each Rust package itself,
or carry the criterion in its own type analysis (the rejected option of the original choice).
The feasibility and the options are in `doc/planning/closure-lint-everywhere.md`.
### Answers of 2026-10-19 to the proposal

The owner answered four questions about `doc/planning/closure-lint-everywhere.md` through the question tool:

- Mechanism A:
  `monochromatic-lint` runs `cargo dylint` for each Rust package itself,
  with the library path named in the rule options and a per-package manifest of build prerequisites.
- Severity:
  warnings first.
- Exemptions:
  tests,
  fuzz crates and bench crates are exempt.
- A package whose prerequisites are missing on the machine is skipped,
  and the linter says so.

Adopted as defaults without asking,
open to veto:
the floating nightly stays (no pin),
only rustc's `expect` suppresses the Dylint lint (no comment directives),
generated code is skipped by the lint itself (spans outside the package's own source),
and the IDE keeps error severity because it has no findings.
## Known limits to carry into the lint's README

- Wrappers are not recognised (`Arc::new(closure)`,
  `Some(closure)`,
  struct fields,
  `Option<F>`,
  a callee that is a value of fn-trait type);
  the spike counted none in the final IDE,
  and 8 `Arc::new(closure)` plus 37 `Box::new(closure)` elsewhere in the repository.
- Only code that compiles is linted:
  features,
  `cfg`,
  and `--all-targets` decide coverage.
- Dylint builds the target with the toolchain that built the library.
- The generated Slint window type is unverified under rustc;
  the IDE build needs its runtime prepared first
  (`mise run //package/ide/app:runtime`).

## Implementation of 2026-10-19

Mechanism A of `doc/planning/closure-lint-everywhere.md` is built on the branch `feat/linter-closure-everywhere`.
`monochromatic-lint` runs `cargo dylint --path <library>` for each Rust package that selects the rule
`rust/avoidable-closure`,
at warning severity by default,
with the library named in the rule's `library` option.
It compiles the library and binaries only,
skips directories ending in `.fuzz` or `.bench`,
and reads the per-package prerequisites from `monochromatic-lint.prerequisites.jsonc`.
A package with a missing prerequisite or a cold cargo cache is skipped with a message;
the linter does not fetch.
The lint itself skips closures in generated code,
so the Slint window code needs no per-package attribute,
and only rustc's `expect` suppresses.
The IDE keeps error severity through a per-path block of `monochromatic-lint.config.jsonc`.
The behaviour is documented in `package/linter/monochromatic-lint/README.md`,
section "Closure check".
Activation in a checkout needs a released `monochromatic-lint` that knows the rule:
the 0.2.0 release rejects the configuration with status 2.

## Amendment of 2026-11-07T22:19:43-05:00: a skip is a warning

The answer of 2026-10-19 that a package whose prerequisites are missing "is skipped,
and the linter says so" left the form of the saying open,
and the first implementation said it with a line on standard error and exit status 0.
On 2026-11-07 a cold cargo cache skipped five packages and hid their findings behind a green run.
Asked what a skip should do in the repository's own lint,
the owner answered through the question tool,
in their own words and not as one of the offered options:
"Fetch then warn."

This reads as two rules:

- The repository's own lint tasks fetch the Rust dependencies first (`mise run fetch:rust-dependencies`),
  so the cold cache that caused the skip is filled before the closure check reads it.
- A skip that remains is reported as a warning-level finding of `rust/avoidable-closure`,
  at the package's `Cargo.toml`,
  naming the package and the command that fixes it.
  It is not a silent message with exit status 0,
  and it is not an error:
  it counts against `--max-warnings` like any warning,
  and `--quiet` and `--silent` hide it with the other warnings.

A machine-wide gap (no `cargo-dylint`,
no `rustc-dev`) and a missing driver produce one such finding per package,
so the report shows how many packages went unchecked.
Failures that are not a missing prerequisite keep exiting with status 2.
The implementation is recorded in `package/linter/monochromatic-lint/README.md`,
section "Machine requirements and skips".

[proposal]: ../planning/linter-selective-anonymous-functions.md

## Amendment of 2026-12-31T17:02:27-05:00: only avoidable closures and fast help

Status:
unapproved until the owner accepts it.
Written by Claude:
the rule change,
the callee list,
the help words and the prose of this section.

After agents replaced a binary search over packets with a loop over all packets because this rule reported the closure,
the owner wrote:

- "our lint rules wouldn't prevent fast or faster methods.
  If it does,
  we're not understanding Rust enough."
- "The rule should only flag closures that are avoidable."
- "If the fast algorithm is truly impossible to write w/o closures
  (which I don't believe?
  show me evidence and talk to me like you're talk to a Rusted monkey),
  fix the rule."

### What was tried

A small program compared closure forms and closure-free forms of each shape the rule reported:

- A search in a sorted list:
  `binary_search_by_key(&target, Packet::end)` for `partition_point(|p| p.end() <= target)`.
  595085 searches agreed.
  Packets looked at per search for 50,
  255 and 100000 packets:
  closure 7,
  9,
  18;
  named function 7,
  9,
  18;
  loop 25.3,
  127.2,
  49099.2.
  Time against the closure stayed at about 1.0 for the named search and rose to 2.28,
  7.71 and 598.07 for the loop.
- Thinning a map:
  `std::mem::take(&mut map).into_iter().step_by(2).collect()` for `retain`
  with a counter kept the same entries and took 1.05 times the closure time.
- An order by a captured table:
  a key-and-item list followed by `sort`;
  and `retain` on a list:
  one pass with `swap` and `truncate`.
- `LocalKey::with`:
  `take` and `set`.

All of those compile and do the same or less work,
so the rule is right to report those closures.
The impossible ones all fail to compile when a named function tries to read the captured local:

- `std::thread::scope`,
  its `Scope::spawn` and `Builder::spawn_scoped`,
  and `std::panic::catch_unwind` with a named function that reads a local:
  `error[E0434]: can't capture dynamic environment in a fn item`.
- A hand-written `FnOnce` value in place of the closure:
  `E0658` for `extern "rust-call"`,
  `fn_traits` and manual `FnOnce` implementations.
- A `thread::scope` closure that captures nothing,
  even one containing `spawn` calls,
  compiles as a named function
  `fn work<'scope, 'env>(s: &'scope thread::Scope<'scope, 'env>)`,
  so that closure stays reported.
- Tokio's `AsyncFdReadyGuard::try_io` and `AsyncFd::try_io` take only the descriptor
  (`tokio-1.55.1/src/io/async_fd.rs`,
  lines 879 and 1186),
  so a closure that carries caller state has the same E0434 refusal;
  it was the only other callee of this kind among the rule's reports on `package/git-policy/cli`.

The Git wrapper's `closure-lint-suppressions.md` lists `tokio::task::LocalKey::sync_scope`
and `LocalKey::try_with` as impossible.
The rule still reports those closures:
they are ordinary inherent methods of Tokio's `LocalKey`,
and neither takes a state parameter,
so the generic help applies.
The owner's trial replaced `LocalKey::with` with `take` and `set`;
no replacement was tried for the Tokio task-local methods here.

### Converting a block of samples (measured 2026-12-31)

Measured in `pcm.rs` because the closure rule had turned `iter().map(closure).collect()`
into `Vec::with_capacity` with a `push` in a loop:
for 16-bit samples the push loop took 14.5 to 15.2 times the collect time,
for a table 3.7 to 3.9 times,
and for 24-bit samples 1.25 to 1.66 times.
The closure-free fast forms:

- A named function by its path,
  with what the closure captured carried alongside:
  `values.iter().zip(std::iter::repeat(setting)).map(convert).collect()` took 1.01 times the closure time
  (range 0.75 to 1.35) for 16-bit samples.
  The same form took 1.46 to 1.71 times for 24-bit and table inputs in the same run,
  and a 32-bit intermediate took 0.78 to 0.80 times for 24-bit samples.
- A table that never changes as a `const` inside the named function took 1.00 times the closure time.
- Into a buffer that already exists,
  `for (out, value) in buffer.iter_mut().zip(values)` was fine;
  an index with a bounds check in the loop was not.

No such loop was added on this branch.

### What holds now

A closure is left alone when it captures something and either its declared callee parameter requires `'static`,
or its callee is one that accepts only a closure:
`std::panic::catch_unwind`,
`std::thread::scope`,
`std::thread::Scope::spawn`,
`std::thread::Builder::spawn_scoped`,
and Tokio's `try_io` methods.
The callee is matched by the compiler's resolved definition path (crate name plus module and item segments),
not by a name spelled in source;
`AssertUnwindSafe` is looked through because that is how `catch_unwind` receives most of its closures.
A capture-free closure to these callees is still reported because a named function works there.

The help no longer says "or with a loop" for every callee.
It names the fast form for the callee it stands at:
the search by key,
`step_by`,
the list of keys,
the one pass,
`let ... else` for `ok_or_else`,
`match` for `map` on an `Option`,
a `for` loop for a walk over all items,
and at `map`,
`filter_map` or `flat_map` feeding `collect`,
`sum` or `extend`,
a named function by path with the captured value zipped in by `std::iter::repeat`
(a loop with `push` was measured at 15 times the time).
For an unknown callee it says the replacement must do no more work than the closure did.
The fixtures `impossible_to_replace.rs` and `fast_form_help.rs` hold the criterion and the help.

## Shared build folders of 2027-01-02T02:28:54-05:00

Written by Claude:
`rust/avoidable-closure` stays on for every Rust package,
and its builds are shared so a worktree does not compile the same crates again.

The linter keeps one numbered Cargo target and build folder per run for each compiler
below `<cache>/monochromatic-lint/closure/<toolchain>/`,
where `<cache>` is `XDG_CACHE_HOME` or `~/.cache`.
A run takes the lowest number whose exclusive non-waiting lock it gets,
holds the lock until the run ends,
and the kernel frees it when the process dies.
Runs one after another reuse a warm folder,
and runs at once take different folders and never wait for one another.
The rule's library is built once per compiler and source state in
`<cache>/monochromatic-lint/closure/<toolchain>/library-<hash>/`,
where the hash covers the files of its package that go into the build,
and `cargo dylint --lib-path <file>` loads that library instead of `--path`.
Cargo's own lock in the library folder makes a second builder wait for the first.
The Dylint driver of a compiler is built once under a per-compiler lock.
Cleanup removes another compiler's folder only when no run used it for more than a day and nobody holds it;
nothing else is removed.
When the shared place cannot be made or written,
the run adds one `--debug` note and works as before.
The rule's messages,
results and exit status stay unchanged.

Measured before this change on 2027-01-02,
with `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` in one shared folder for two worktrees:
`package/file-enforcer/cli` compiled 206 crates in the first worktree,
9 in the second,
and 1 when repeated;
`package/pnpm-shadow/cli` compiled 110 crates in a folder of its own and 4 in the shared one.
That measurement also showed why the design is not one folder or fine-grained locks:
beside `package/git-policy/cli` a crate with 0.2 seconds of work waited 57 to 88 seconds for Cargo's lock,
and with `-Z fine-grain-locking` three runs in a fresh folder waited for each other for five minutes
with no processor time until they were stopped.

`.github/workflows/push-checks.yml` job `closure-rust` stores the driver and the library folder in its
`closure-rule-tools-v2-...` cache,
so the cached paths follow the ones above.
