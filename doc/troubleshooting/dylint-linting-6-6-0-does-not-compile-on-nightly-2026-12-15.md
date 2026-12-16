# Dylint 6.6.0 does not compile on nightly-2026-12-15: `declare_late_lint!` omits the comma after the lint description

Evidence read and runs made on 2026-12-15 between 19:35 and 19:57 -05:00,
on the worktree at `faa4b2e97d` before the local fix and at `2bedd4e77b` after it,
on a Beam spot machine created for the Rust builds and deleted after them,
and on this workstation for the linter run.
The page is unapproved and non-final;
the owner declares completion.

## Symptom

Building `package/linter/monochromatic-lint-closure` with the registry's
`dylint_linting` 6.6.0 on `nightly-2026-12-15` stops inside that crate,
before any source of the closure rule is checked:

```text
error: unexpected end of macro invocation
   --> /home/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.6.0/src/lib.rs:322:69
    |
322 |         $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);
    |                                                                     ^ missing tokens in macro arguments
    |
note: while trying to match `,`
   --> /home/user/.rustup/toolchains/nightly-2026-12-15-x86_64-unknown-linux-gnu/lib/rustlib/rustc-src/rust/compiler/rustc_lint_defs/src/lib.rs:822:74
    |
822 |     ($(#[$attr:meta])* $vis: vis $NAME: ident, $Level: ident, $desc: expr,
    |                                                                          ^

error: could not compile `monochromatic-lint-closure` (lib) due to 1 previous error
```

The same command fails on `nightly-2026-12-11` with the same error and `rustc_lint_defs/src/lib.rs:722:74`,
although the line number in the macro is the older one.
That measurement matters:
the missing comma is an old Dylint omission,
not a new requirement introduced by the macro change of 2026-12-12.
A driver binary built on `nightly-2026-12-11` does not show this error because
the driver crate does not call this `dylint_linting` macro;
the closure library does.
The driver crate 6.6.0 also built on `nightly-2026-12-15` during the UI test in section `Symptom`,
so the driver is not the blocker.

The surfaces that reach the refusal:

- `cargo build`,
  `mise run //package/linter/monochromatic-lint-closure:build`,
  and any test that compiles the closure library with Dylint 6.6.0 from crates.io.
- `cargo dylint` and the linter's driver warm step,
  which build the library before the driver
  (`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`).
- `mise run lint:monochromatic-lint -- package/wg/cli-quicker-exempt/src/main.rs`
  on the unmodified tree at `faa4b2e97d`,
  whose measured output is below.

### What the project's linter shows meanwhile

Measured 2026-12-15T19:53:37-05:00 with the lock's `nightly-2026-12-15`,
`monochromatic-lint` 0.5.2-alpha.32,
`cargo-dylint` 6.6.0,
and no driver in `~/.dylint_drivers/nightly-2026-12-15-x86_64-unknown-linux-gnu`:

```text
error: unexpected end of macro invocation
   --> /home/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.6.0/src/lib.rs:322:69
note: while trying to match `,`
   --> /home/user/.rustup/toolchains/nightly-2026-12-15-x86_64-unknown-linux-gnu/lib/rustlib/rustc-src/rust/compiler/rustc_lint_defs/src/lib.rs:822:74
error: could not compile `monochromatic-lint-closure` (lib) due to 1 previous error
lint:monochromatic-lint: the Dylint driver warm step exited 1; the lint run continues, and the closure rule reports the gap it meets beside its findings
{"message":"rust/avoidable-closure skipped package/wg/cli-quicker-exempt: the Dylint driver for toolchain `nightly-2026-12-15-x86_64-unknown-linux-gnu` at /home/user/.dylint_drivers/nightly-2026-12-15-x86_64-unknown-linux-gnu/dylint-driver is absent (cargo-dylint is 6.6.0), and `dylint_driver` 6.6.0 with its dependencies is not in the cargo cache, so `cargo dylint` would have to download it, which this linter does not do; run `env --unset=CARGO_NET_OFFLINE cargo dylint --path package/linter/monochromatic-lint-closure --manifest-path package/wg/cli-quicker-exempt/Cargo.toml -- --locked` once with network access (it writes the cargo registry and the Dylint driver directory, and is needed again after each cargo-dylint upgrade). Cargo's error: failed to download `dylint_driver v6.6.0`. Nothing in this package was checked by this rule, so a run without findings says nothing about its closures.","code":"rust/avoidable-closure","severity":"warn","causes":[],"filename":"package/wg/cli-quicker-exempt/Cargo.toml","labels":[{"span":{"offset":0,"length":0,"line":1,"column":1}}],"related":[]}
```

The linter binary itself exits `3` for the missing driver,
and `mise run` prints `[//:lint:monochromatic-lint] ERROR task failed` and exits `1`.
Run directly without the warm step,
the binary prints the same warning finding and exits `3`.
This is the state issue 6643 names:
the skipped rule is a `warn` finding at the package's `Cargo.toml`,
not an error finding on a source line,
and the message ends by saying that nothing in the package was checked.
The status `3` from the linter distinguishes it from a pass,
but the finding is still a warning,
so a reader who looks only at errors or at a clean-looking summary can still miss it.
A run without findings still prints this line and still fails the task.

## Root cause

### Step 1: the compiler's `declare_lint!` macro changed on the way to nightly 2026-12-12

The change is in `rust-lang/rust` PR 163555,
"Refactor how lints define future incompatibility",
merged 2026-12-11T05:01:14Z as merge commit [`e813793368193f28bc646237c79ee047316054e6`][rust-merge].
The substantive commit is [`d948ef8005304767de768d088ee19b2561aa189a`][rust-d948],
"use less macros for future incompatible lints",
with committer date 2026-12-10T14:55:55Z.
At `nightly-2026-12-11` (compiler `e25a27c333ec51e8c440bb867f8f2995dcca69c3`) the old macro still reads,
at [`compiler/rustc_lint_defs/src/lib.rs:720-750`][rust-nightly-12-11]:

```rust
// compiler/rustc_lint_defs/src/lib.rs (compiler e25a27c3, nightly 2026-12-11)
#[macro_export]
macro_rules! declare_lint {
    ($(#[$attr:meta])* $vis: vis $NAME: ident, $Level: ident, $desc: expr,
     $(@eval_always = $eval_always:literal,)?
     $(@feature_gate = $gate:ident,)?
     $(@future_incompatible = FutureIncompatibleInfo {
        reason: $reason:expr,
        $($field:ident : $val:expr),* $(,)*
     },)?
     $(@edition $lint_edition:ident => $edition_level:ident,)?
     $(@msrv = $msrv:literal,)?
     $($v:ident,)*) => (
        $(#[$attr])*
        $vis static $NAME: &$crate::Lint = &$crate::Lint {
            name: stringify!($NAME),
            default_level: $crate::$Level,
            desc: $desc,
            $($v: true,)*
            $(feature_gate: Some(rustc_span::sym::$gate),)?
            $(future_incompatible: Some($crate::FutureIncompatibleInfo {
                reason: $reason,
                $($field: $val,)*
                ..
            }),)?
            $(edition_lint_opts: Some((::rustc_span::edition::Edition::$lint_edition, $crate::$edition_level)),)?
            $(eval_always: $eval_always,)?
            $(rust_version: Some($crate::Lint::parse_rust_version($msrv)),)?
            ..
        };
    );
}
```

At merge commit `e8137933` the same macro reads,
at [`compiler/rustc_lint_defs/src/lib.rs:820-851`][rust-merge-macro]:

```rust
// compiler/rustc_lint_defs/src/lib.rs (merge e8137933, nightly 2026-12-12 onward)
#[macro_export]
macro_rules! declare_lint {
    ($(#[$attr:meta])* $vis: vis $NAME: ident, $Level: ident, $desc: expr,
     $(@eval_always = $eval_always:literal,)?
     $(@feature_gate = $gate:ident,)?
     $(@future_incompatible = $future_incompatible:expr,)?
     $(@edition $lint_edition:ident => $edition_level:ident,)?
     $(@msrv = $msrv:literal,)?
     $($v:ident,)*) => (
        $(#[$attr])*
        $vis static $NAME: &$crate::Lint = {
            #[allow(unused_imports)]
            use {
                $crate::{future_release_error, future_release_semantics_change, edition_error, edition_semantics_change, custom_future_incompatible},
                ::rustc_span::edition::Edition::*,
            };

            &$crate::Lint {
                name: stringify!($NAME),
                default_level: $crate::$Level,
                desc: $desc,
                $($v: true,)*
                $(feature_gate: Some(rustc_span::sym::$gate),)?
                $(future_incompatible: Some($future_incompatible),)?
                $(edition_lint_opts: Some((::rustc_span::edition::Edition::$lint_edition, $crate::$edition_level)),)?
                $(eval_always: $eval_always,)?
                $(rust_version: Some($crate::Lint::parse_rust_version($msrv)),)?
                ..
            }
        };
    );
}
```

The merge commit is an ancestor of `nightly-2026-12-12` (compiler `cb1dc3302d6e598161c726988f4a6257fe5f2a74`),
while `nightly-2026-12-11` is 23 commits behind it.
The nightly chain measured here is:
`nightly-2026-12-09` to `nightly-2026-12-11` carry the old pattern,
and `nightly-2026-12-12` through `nightly-2026-12-15` carry the new one.

Two things a caller of `rustc_lint_defs::declare_lint!` has to write on the newer macro:

1.  A comma after the description expression.
    The pattern is `$desc: expr,` on both sides of the change,
    so `declare_lint!(pub NAME, Warn, "desc");` fails on both nightlies,
    and `declare_lint!(pub NAME, Warn, "desc",);` is the form that matches.
2.  An expression for `@future_incompatible`,
    not the old `FutureIncompatibleInfo { reason: ..., ... }` struct literal.
    Dylint does not pass that argument,
    so this change is not the cause of the Dylint failure,
    but a caller using the argument must update it.

The expansion also now imports `::rustc_span::edition::Edition::*` and uses `::rustc_span::edition::Edition`,
so a caller using `declare_lint!` directly needs `extern crate rustc_span;` in the crate that expands it.
A probe with the comma but without that `extern crate` fails with
`error[E0433]: cannot find rustc_span in the list of imported crates` on `nightly-2026-12-15`.

### Step 2: Dylint 6.6.0's combined macro omits that comma

`dylint_linting` 6.6.0,
tag `v6.6.0` at commit [`181d810680137a1831802e78f7c89adde408de36`][dylint-v660],
expands `declare_late_lint!` through `__declare_and_register_lint!`.
That macro's last line,
at [`utils/linting/src/lib.rs:304-323`][dylint-v660-line],
calls `declare_lint!` without a trailing comma after `$desc`:

```rust
// utils/linting/src/lib.rs (tag v6.6.0, commit 181d8106)
macro_rules! __declare_and_register_lint {
    ($(#[$attr:meta])* $vis:vis $NAME:ident, $Level:ident, $desc:expr, $register_pass:ident, $pass:expr) => {
        // ... dylint_library!(), register_lints! ...
        $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);
    };
}
```

The same call is at `utils/linting/src/lib.rs:324` in the installed
`dylint_linting` 6.4.0 and at line 322 in 6.5.0 and 6.6.0,
so the release line has carried the omission through three versions.
The call has to end `$desc,);` on both the old and the new compiler.

### Step 3: upstream master and open pull requests do not carry the fix on 2026-12-15

Read on 2026-12-15:

- The newest release is `v6.6.0`,
  published 2026-12-11T20:12:20Z.
- `master` is `827930e692624183bace9d8ecab2e71a1f0f17d1`
  (`Work around ring #2454`,
  2026-12-15T20:01:18Z).
  Its [`utils/linting/src/lib.rs:304-323`][dylint-master-line] still ends the call at line 322 with `$desc);`.
- The twelve open pull requests on 2026-12-15 were inspected by file list:
  none touches `utils/linting/src/lib.rs` or the registration macro at line 322.
  Their subjects are macro-argument linting in examples,
  `dylint-link` help,
  a Nix flake,
  example upgrades,
  metadata flags,
  a poisoned mutex in testing,
  a skill,
  Clippy repository access,
  an extra lint,
  revs indexing,
  and a UI-test migration.
- Commits touching `utils/linting/src/lib.rs` on `master`:
  newest is `676c9f97d33a` (`Replace paste with pastey in dylint_linting`,
  committer date 2026-12-14T18:12:43Z),
  then `a7c307ff5d0e` (the 2026-11-24 `ErrorOutputType` fix),
  then older commits.
- Upstream branches listed twelve names;
  none names this call or the comma issue and none has a newer commit than `master` touching the file.
- Issue and pull-request searches for `declare_lint`,
  `trailing comma`,
  `unexpected end of macro invocation`,
  and `future_incompatible` found no matching report or fix on 2026-12-15.

### Step 4: the rule's own source has a second, independent incompatibility

Once the Dylint macro line is patched in a disposable clone,
the compiler reaches the rule's own source and reports two E0614 errors on `nightly-2026-12-15`:

```text
error[E0614]: type `rustc_span::def_id::DefId` cannot be dereferenced
   --> src/placement.rs:193:41
    |
193 |     let kind: DefKind = cx.tcx.def_kind(*definition);
    |                                         ^^^^^^^^^^^ can't be dereferenced

error[E0614]: type `rustc_span::def_id::DefId` cannot be dereferenced
   --> src/placement.rs:195:21
    |
195 |         return Some(*definition);
    |                     ^^^^^^^^^^^ can't be dereferenced
```

At `package/linter/monochromatic-lint-closure/src/placement.rs:190-195`,
`TyKind::FnDef(definition, _)` already yields the `DefId` by value;
the two `*` dereferences are stale.
Dropping them makes the crate compile.
The same failure was recorded on `nightly-2026-12-11` in the earlier
`doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md` record.

### Step 5: one UI golden output also changed with the compiler

With the library compiled,
the rule's UI test reports eight fixtures passing
and `inside/suppression_let_initializer.rs` differing by one new compiler note:

```diff
    = note: this compiler was built on YYYY-MM-DD; consider upgrading it if it is out of date
+   = note: attributes can be applied to statements
```

That is a compiler diagnostic wording change,
not a lint result change;
the fixture's verdict marker is still `error E0658`.
The golden file `tests/ui/suppression_let_initializer.stderr` gains that
one line so the suite can be green on the locked nightly.

## Verification

### Versions under test

- `nightly-2026-12-11`:
  `rustc 1.102.0-nightly (e25a27c33 2026-12-10)`,
  compiler commit `e25a27c333ec51e8c440bb867f8f2995dcca69c3`.
- `nightly-2026-12-15`:
  `rustc 1.102.0-nightly (995a63205 2026-12-14)`,
  compiler commit `995a63205eff9820d50bcdd66137a222c8f67cc2`.
- `dylint_linting` 6.6.0 from crates.io,
  checksum `f3c817ce1d630511f40ed52982013fd28feb9b5ec20700a5d1e10dbeb4225172`.
- `dylint_testing` 6.6.0,
  checksum `f9657342500dc7fd4e2f0166427c633aa7053a41d45290aa07978ec0895757b6`.
- `dylint_linting` and `dylint_testing` are declared `>=6.6.0` in
  `package/linter/monochromatic-lint-closure/Cargo.toml` and resolved to 6.6.0 in its `Cargo.lock`.
- `cargo-dylint` and `dylint-link` 6.6.0 were installed from crates.io for the linter and the library build;
  `dylint_driver` 6.6.0 was built by `dylint_testing` for `nightly-2026-12-15` during the UI test.
- The compiler commit that changed the macro is [`d948ef8005304767de768d088ee19b2561aa189a`][rust-d948],
  landed in merge commit [`e813793368193f28bc646237c79ee047316054e6`][rust-merge].
- Dylint tag `v6.6.0` is commit [`181d810680137a1831802e78f7c89adde408de36`][dylint-v660].

### The harness

The Rust builds ran on a Beam spot VM (8 vCPU,
16 GiB,
60 GiB disk,
Ubuntu userland) that was deleted after the runs,
with only public sources:
a shallow sparse checkout of the public repository's
`package/linter/monochromatic-lint-closure` and a clone of `trailofbits/dylint` at tag `v6.6.0`.
The toolchain was installed with `rustup toolchain install nightly-2026-12-15 -c rustc-dev -c llvm-tools-preview`
(and the same for `nightly-2026-12-11`),
with `RUSTC` named explicitly
because this workstation's first `rustc` on `PATH` is a shadow binary:

```sh
# in package/linter/monochromatic-lint-closure; repeat with the 12-11 toolchain
T=nightly-2026-12-15
RUSTUP_TOOLCHAIN="$T" \
RUSTC="$HOME/.rustup/toolchains/$T-x86_64-unknown-linux-gnu/bin/rustc" \
CARGO_TARGET_DIR="$PWD/target-probe" \
cargo build
```

The package's `.cargo/config.toml` sets `linker=dylint-link`,
so `dylint-link` 6.6.0 has to be installed first.
The UI test was run with `cargo test --all-targets` under the same `RUSTUP_TOOLCHAIN` and `RUSTC`;
`dylint_testing` builds the driver crate from crates.io when its cache is absent.

### Catalog: the registry release fails on both nightlies

- `dylint_linting` 6.6.0 on `nightly-2026-12-11`:
  `error: unexpected end of macro invocation` at `dylint_linting-6.6.0/src/lib.rs:322:69`,
  with the note pointing at `rustc_lint_defs/src/lib.rs:722:74`,
  exit `101`.
- `dylint_linting` 6.6.0 on `nightly-2026-12-15`:
  the same error at `dylint_linting-6.6.0/src/lib.rs:322:69`,
  with the note pointing at `rustc_lint_defs/src/lib.rs:822:74`,
  exit `101`.

### Catalog: direct `declare_lint!` calls

Probe files had `#![feature(rustc_private, default_field_values)]`,
`extern crate rustc_lint_defs;`,
and a library `declare_lint!` call;
the version with the comma also had `extern crate rustc_span;`.

- No trailing comma on `nightly-2026-12-11` and `nightly-2026-12-15`:
  `error: unexpected end of macro invocation` and `note: while trying to match ','` at line 722 or 822,
  exit `1`.
- Trailing comma without `extern crate rustc_span;` on `nightly-2026-12-15`:
  `error[E0433]: cannot find rustc_span in the list of imported crates`,
  exit `1`.
- Trailing comma with `extern crate rustc_span;` on both nightlies:
  exit `0`.
  This separates the macro pattern change from the comma requirement.

### Catalog: minimal patch to `dylint_linting` in a disposable clone

A disposable clone of `trailofbits/dylint` at tag `v6.6.0`
(origin `https://github.com/trailofbits/dylint.git`,
commit `181d810680137a1831802e78f7c89adde408de36`) was edited at `utils/linting/src/lib.rs:322` with one comma:

```diff
--- a/utils/linting/src/lib.rs
+++ b/utils/linting/src/lib.rs
@@ -319,7 +319,7 @@ macro_rules! __declare_and_register_lint {
             }
         }
 
-        $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);
+        $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc,);
     };
 }
```

On `nightly-2026-12-15`,
with the clone exposed as a Cargo path patch:

- `dylint_linting` 6.6.0 from the clone compiled,
  and the rule's still-unmodified `src/placement.rs` then stopped with the two E0614 errors in section `Catalog: minimal patch to dylint_linting in a disposable clone`;
  no tests ran in that arm.
- With the two dereferences dropped and the original combined-macro declaration kept,
  `cargo test --all-targets` ran:
  24 tests,
  23 passed and 1 failed,
  the failure being the single E0658 golden note in Step 5.
- With the golden note added,
  `cargo test --all-targets` passed:
  24 tests passed,
  the UI test reported 9 fixtures passing,
  exit `0`.
  This is the answer to whether the rule's tests pass with the minimal `dylint_linting` patch:
  they pass once the separate E0614 source fix and the compiler's new diagnostic note are included;
  the comma fix alone cannot reach the tests on this nightly.

### Catalog: local change without touching third-party source

In this worktree,
without editing any Dylint source,
the closure rule was changed as in commit `2bedd4e77b`:

- `src/declaration.rs` calls `dylint_library!`,
  `declare_lint!` with the trailing comma,
  `declare_lint_pass!`,
  and a manual `register_lints` function instead of `declare_late_lint!`.
- `src/placement.rs` drops the two dereferences.
- `tests/ui/suppression_let_initializer.stderr` gains the compiler note.
- `README.md` records the change and the suppression wording.

Results on `nightly-2026-12-15`:

- Before the golden note was added,
  `cargo test --all-targets` gave 23 passed and 1 failed,
  the same one E0658 golden difference.
- With the golden note,
  `cargo test --all-targets` gave 24 passed and 0 failed,
  the UI test reporting 9 fixtures passing,
  exit `0`.
- `cargo fmt --check` exited `0`.
- `cargo clippy --all-targets -- --deny warnings` exited `0`.
- `cargo build` with the registry `dylint_linting` 6.6.0 exited `0`.

## Verified workarounds

### Local declaration in the rule, committed on this branch

What it changes:
`package/linter/monochromatic-lint-closure/src/declaration.rs` no longer calls `dylint_linting::declare_late_lint!`.
It calls the documented parts itself at lines 31 to 120:
`extern crate rustc_session;` and `dylint_library!()` at lines 31 to 44,
`declare_lint!` with the description's trailing comma at lines 46 to 78,
`declare_lint_pass!(AvoidableClosure => [AVOIDABLE_CLOSURE])` at line 80,
and a `make_pass` factory plus exported `register_lints` at lines 92 to 120.
`src/placement.rs:193-195` passes the `DefId` by value.
The E0658 golden fixture carries the new compiler note.

What it gives:
The locked `nightly-2026-12-15` and registry `dylint_linting` 6.6.0 are unchanged;
the rule's full 24-test suite,
formatting and Clippy are green,
and the rule's library builds.

What it gives up:
The crate copies the shape of Dylint's combined macro expansion.
A future Dylint release that changes the expansion,
the registration signature,
or the lint attributes may need this module updated by hand,
and the README's nightly-bump section has to stay in step with it.
It does not fix Dylint's crates for other consumers;
it only fixes this repository's rule.

### One comma in a disposable clone or fork of Dylint

What it changes:
`utils/linting/src/lib.rs:322` in Dylint becomes `$crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc,);`.
The rule then still needs the two-dereference `placement.rs` fix and the golden note on this nightly.

What it gives:
All tests pass with the disposable clone exposed as a path patch;
no change is needed to the rule's macro declaration.

What it gives up:
The library's source is no longer the crates.io checksum;
a consumer has to use a git revision,
a fork,
or a local patch and carries it until a release includes it.
The driver and `dylint_testing` are still 6.6.0 from crates.io;
the driver did build on this nightly in the UI test,
so the driver is not a second blocker.

### Wait for an upstream release

What it changes:
Nothing today.

What it gives:
No local source copy and no third-party patch.

What it gives up:
The closure rule stays skipped or failing until a release newer than 6.6.0 carries the comma;
on 2026-12-15 the newest release is 6.6.0 and `master` still has the omission.
The linter output in section `Wait for an upstream release` is what a person sees meanwhile.

## What does not work

- Exporting `RUSTUP_TOOLCHAIN` alone:
  it names the compiler but the failure is a missing token inside the dependency's macro call.
  Naming the channel `nightly` instead of a dated toolchain does not change the macro pattern either.
- Downloading or building only the driver:
  a driver does not fix a library crate that fails to expand;
  the driver 6.6.0 built and the UI test ran the fixtures once the library had the local fix.
- Taking `dylint` `master` instead of 6.6.0:
  `master` at `827930e6` still has the same missing comma at line 322.
- Calling `declare_lint!` with the comma but without `extern crate rustc_span;` in the crate:
  the newer expansion fails with `error[E0433]: cannot find rustc_span in the list of imported crates`.
- Patching `dylint_linting`'s comma without fixing the rule's two dereferences:
  the library then stops at `src/placement.rs:193` and `:195` with E0614,
  so no tests run.
- Treating the golden E0658 difference as a lint regression:
  the rule's verdict is unchanged;
  the compiler added one note to the diagnostic,
  so the golden output has to be updated once.

## Upstream filing decision

Nothing is filed,
commented on,
or opened upstream by this round.
Filing is the poster's decision and carries the risk named in section `Upstream filing decision`.

### `.out-of-scope/` first

Read on 2026-12-15 at the worktree's tree.
The folder holds twelve files:
`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`.
None covers Dylint,
rustc internals,
nightly compiler churn,
or this macro call;
`cargo-workspace.md` is about not adding a root Cargo workspace.
No exemption matches.

### The six constraints

1.  Is it really upstream's fault?
    Yes.
    `dylint_linting` 6.6.0's own line 322 omits the comma that the
    compiler's macro pattern at line 722 or 822 requires.
    The compiler reports a missing token in the macro invocation,
    not a local configuration difference.
2.  Can upstream fix it?
    Yes.
    A one-character comma at `utils/linting/src/lib.rs:322` is the whole Dylint fix;
    it was applied and built in the disposable clone above.
3.  Are they supporting this use case?
    Yes.
    `dylint_linting` ships `declare_late_lint!` for exactly this kind of
    single-lint library and already carries `rustversion` arms for compiler API churn;
    its own templates use the macro.
4.  Would the repository welcome our contribution?
    No ban was found on 2026-12-15 at commit `827930e6`.
    `CONTRIBUTING.md` is headed "WIP" and asks only that non-rustdoc comments carry the author's GitHub username;
    it says nothing about AI-assisted work or who may open issues.
    `.github/` holds only `dependabot.yml` and four workflows
    (`ci.yml`,
    `coverage.yml`,
    `release.yml`,
    `upgrade_examples.yml`);
    none mentions a trust,
    vouch,
    allowlist,
    blocklist,
    or denounce rule.
    There is no issue form and no pull request template.
5.  Will they likely fix it?
    Plausibly.
    `master` still has line 322 on 2026-12-15,
    no issue or pull request in the tracker reports this comma,
    and the newest commit touching the file is an unrelated paste-to-pastey replacement.
    There is no stated policy against fixing it and no recent refusal found;
    absence of signal is not a fail.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Yes.
    The diff is the single hunk above;
    it compiles on `nightly-2026-12-15`
    and the rule's 24-test suite passes once the independent rule-side E0614 fix and golden note are applied.

### Duplicate search, work in progress, and trust search

Run on 2026-12-15 against `trailofbits/dylint`:

- `gh search issues --repo trailofbits/dylint 'declare_lint'`:
  one result,
  closed issue 2010 about incremental-cache ICEs,
  not this failure.
- `gh search prs --repo trailofbits/dylint 'declare_lint'`:
  no results.
- `gh search issues --repo trailofbits/dylint 'trailing comma'`:
  no results.
- `gh search prs --repo trailofbits/dylint 'trailing comma'`:
  three dependency-bump pull requests,
  none about this macro.
- `gh search issues --repo trailofbits/dylint 'unexpected end of macro invocation'`:
  no results.
- `gh search prs --repo trailofbits/dylint 'unexpected end of macro invocation'`:
  no results.
- `gh search issues --repo trailofbits/dylint 'future_incompatible'`:
  no results.
- `gh search issues --repo trailofbits/dylint 'macro'`:
  open issues about `cargo_bin!`,
  format strings,
  a proc-macro request,
  docs.rs examples,
  and unrelated lints,
  none about this call.
- Open pull requests on 2026-12-15:
  twelve,
  listed under Step 3;
  none touches `utils/linting/src/lib.rs` or the registration macro.
- Upstream branches:
  twelve;
  none names this call or the comma issue.
- Maintainer churn:
  the newest commit touching the file is `676c9f97`
  (2026-12-14,
  paste to pastey),
  unrelated to the macro call.
- No matching issue or thread exists,
  so there is no duplicate to link and no thread to comment on.

### Risk to the poster and readiness check

Filing would put a real account in front of Dylint's maintainers.
No trust list or blocklist was found in the repository on 2026-12-15,
and the remaining risk is the ordinary one:
an agent-written report judged low-effort.
The reproduction,
source trace,
and tested one-hunk prototype lower that risk and do not remove it.
The filer should check the live repository again on the day of posting.

Readiness items on 2026-12-15:

1.  Reproduce on the latest release and the other maintained lines:
    ran the latest release,
    6.6.0,
    on `nightly-2026-12-11` and `nightly-2026-12-15`;
    read the installed 6.4.0 and 6.5.0 sources and found the same call at line 324 and line 322;
    did not build 6.4.0 or 6.5.0 on this nightly.
    There is one maintained 6.x line.
2.  Read prior art in the touched code:
    the file history and open pull requests were read;
    the only recent change is paste-to-pastey,
    and the earlier `ErrorOutputType` fix `a7c307ff` is unrelated.
3.  Fit the target's intake:
    no issue form or pull request template exists;
    `CONTRIBUTING.md`'s username-comment rule applies to contributions,
    not an issue body;
    nothing is required that this record cannot supply.
4.  Read what automation does to a new filing:
    the four workflows act on pull requests,
    schedules,
    tags,
    and `workflow_dispatch`;
    none triages or closes an issue,
    and dependabot touches dependencies only.
5.  Re-run duplicate,
    work-in-progress,
    and trust searches on the day:
    done above on 2026-12-15,
    with the queries and results recorded;
    the cited code at `master` and `v6.6.0` was read.
6.  Run the draft's reproduction exactly as written:
    the harness in section `Risk to the poster and readiness check` is the reproduction;
    the registry build failed on both nightlies and the one-comma clone patch built on 2026-12-15.
    It was not run as a separate public repository.
7.  Make the reproduction runnable by others:
    not done;
    no reproduction repository,
    private or public,
    was created,
    because this round posts nothing on GitHub and has no permission to create repositories;
    this is the blocker that keeps the draft marked do not file as-is.
8.  Verdict:
    constraints 1 through 6 hold and the prototype closes item 6;
    items 1 and 7 are incomplete for a filing,
    so the draft in section `Risk to the poster and readiness check` is kept
    as a record and is not recommended for filing until item 7 is made
    and the live searches are repeated.

## Draft: a bug report, do not file as-is

The draft is marked do not file as-is because readiness item 7,
a public reproduction repository runnable by others,
could not be created under this round's no-GitHub-posting rule.
Its heading levels do not skip;
the labels line is outside the body.

Title:
`declare_late_lint! omits the trailing comma that declare_lint! requires`

Labels:
`bug`

~~~md
`dylint_linting` 6.6.0 does not compile on `nightly-2026-12-15` (and it also fails on `nightly-2026-12-11` for the same reason).

```text
error: unexpected end of macro invocation
   --> .../dylint_linting-6.6.0/src/lib.rs:322:69
    |
322 |         $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);
    |                                                                     ^ missing tokens in macro arguments
note: while trying to match `,`
   --> .../rustc_lint_defs/src/lib.rs:822:74
    |
822 |     ($(#[$attr:meta])* $vis: vis $NAME: ident, $Level: ident, $desc: expr,
```

[`utils/linting/src/lib.rs:304-323`](https://github.com/trailofbits/dylint/blob/181d810680137a1831802e78f7c89adde408de36/utils/linting/src/lib.rs#L304-L323) at tag `v6.6.0` (`181d810680137a1831802e78f7c89adde408de36`) calls `declare_lint!` without a comma after `$desc`.

The compiler's `declare_lint!` pattern at merge commit `e8137933` (`rust-lang/rust` PR 163555, which changed the macro on the way to `nightly-2026-12-12`) requires `$desc: expr,`:

[`compiler/rustc_lint_defs/src/lib.rs:820-851`](https://github.com/rust-lang/rust/blob/e813793368193f28bc646237c79ee047316054e6/compiler/rustc_lint_defs/src/lib.rs#L820-L851).

[`master` at line 322](https://github.com/trailofbits/dylint/blob/827930e692624183bace9d8ecab2e71a1f0f17d1/utils/linting/src/lib.rs#L304-L323) still has the same call.

Suggested fix: add the trailing comma at `utils/linting/src/lib.rs:322`:

```diff
-        $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);
+        $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc,);
```

Reproduction:

```sh
# in a crate that depends on dylint_linting = "=6.6.0" with rust-toolchain.toml
# naming nightly-2026-12-15 and rustc-dev installed
RUSTUP_TOOLCHAIN=nightly-2026-12-15 \
RUSTC="$HOME/.rustup/toolchains/nightly-2026-12-15-x86_64-unknown-linux-gnu/bin/rustc" \
cargo build
```

The same crate with the one-comma patch to `utils/linting/src/lib.rs` builds on `nightly-2026-12-15`; a test library using `declare_late_lint!` then builds and its tests run. A library calling `declare_lint!` directly also needs `extern crate rustc_span;`, because the newer expansion uses `::rustc_span::edition::Edition`.
~~~

## Related

- `doc/troubleshooting/dylint-linting-6-4-0-does-not-compile-on-a-nightly-where-erroroutputtype-is-private.md`
  records the earlier private-import failure and the decision to wait for Dylint.
- `doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md`
  records the first sightings of this missing comma on 2026-12-11.
- `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`
  records the driver-build environment failure on the same package.
- `package/linter/monochromatic-lint-closure/README.md` is the package's current record,
  updated by commit `2bedd4e77b`.
- `doc/decision/rust-closure-lint-dylint.md`
  holds the decision that the closure rule is a Dylint lint and what was not approved.

## Status

Unapproved and non-final;
the owner declares completion.
What each claim rests on is written beside it:
the compiler's own output,
the two upstream sources at the pinned commits,
the per-nightly compiler commit record and GitHub ancestry answers,
the Beam builds and test runs recorded in section `Status`,
and the host linter run on the unmodified tree at `faa4b2e97d`.
Not done and named as such:
`dylint_linting` 6.4.0 and 6.5.0 were source-read but not built on this nightly,
and no upstream reproduction repository was created.

[rust-merge]: https://github.com/rust-lang/rust/commit/e813793368193f28bc646237c79ee047316054e6
[rust-d948]: https://github.com/rust-lang/rust/commit/d948ef8005304767de768d088ee19b2561aa189a
[rust-nightly-12-11]: https://github.com/rust-lang/rust/blob/e25a27c333ec51e8c440bb867f8f2995dcca69c3/compiler/rustc_lint_defs/src/lib.rs#L720-L750
[rust-merge-macro]: https://github.com/rust-lang/rust/blob/e813793368193f28bc646237c79ee047316054e6/compiler/rustc_lint_defs/src/lib.rs#L820-L851
[dylint-v660]: https://github.com/trailofbits/dylint/commit/181d810680137a1831802e78f7c89adde408de36
[dylint-v660-line]: https://github.com/trailofbits/dylint/blob/181d810680137a1831802e78f7c89adde408de36/utils/linting/src/lib.rs#L304-L323
[dylint-master-line]: https://github.com/trailofbits/dylint/blob/827930e692624183bace9d8ecab2e71a1f0f17d1/utils/linting/src/lib.rs#L304-L323
