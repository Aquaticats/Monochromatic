# The gate image and every release build with the lock's nightly: what stood, what changed, what is open (2026-12-02)

Round record for issue 6435,
written as the round ended.
Unapproved and non-final:
the owner declares completion.
The round's full report,
its logs and its measurements are kept for a day by the launching session;
everything a later reader needs is in this page,
the commits it names,
and the package's own docs.

The work rests on `main` at `22fbd921e8` (2026-12-02T08:03:56-05:00),
with `origin/main` merged in three times after it;
the last merge is `8c615e875a`.

## What stood on `main` at `22fbd921e8`

- `native-test-base.Containerfile:41` installed pacman's `rust` in the gate base's package list,
  and `:27` said why:
  "`rust` carries cargo and Clippy."
  The wrapper's test image builds on that base and compiles the crate there
  (`bin/native-test-containerfile.ts`,
  `runArguments`),
  so the gate compiled with whatever the distribution shipped.
- `.github/workflows/cargo-publish.yml` installed the floating `nightly` channel in 17 jobs,
  two lines each,
  at `:157`,
  `:513`,
  `:895`,
  `:1021`,
  `:1157`,
  `:1516`,
  `:1871`,
  `:2236`,
  `:2574`,
  `:2917`,
  `:3047`,
  `:3174`,
  `:3302`,
  `:3430`,
  `:3558`,
  `:3921` and `:4274`,
  and `.github/workflows/crate-release.yml:107-108` held the same pair.
- `.github/actions/` held no Rust toolchain action,
  and `doc/planning/rust-nightly-always-latest.md:116` still said:
  "The container gates do not use the lock's nightly."
- The wrapper's release archive (`gpc-build-binary`) and its npm package were built by whatever compiler
  the runner image carried,
  and the archive's own comment at `:2458` said so:
  "The matrix compiles with each runner's preinstalled rustup toolchain".

Measured rather than inferred,
on the base `main` builds (`localhost/git-policy-native-test-base:b46f4fc3ea37-824cc0542b92`):

```text
$ podman run --rm --network=none <that base> rustc --version
rustc 1.100.1 (20ddd0171 2026-11-25) (Arch Linux rust 1:1.100.1-1)
```

## What the change is

- `.github/actions/rust-toolchain-setup` installs `.tools.rust.version` of `toolchain.lock.json`,
  appends `RUSTUP_TOOLCHAIN` to `GITHUB_ENV`,
  and prints `rustc --version --verbose` through `rustup run`.
  Its step is one Node program,
  `package/monorepo-task/core-exec/src/rust-toolchain-setup.ts`,
  with four checks in `rust-toolchain-setup.unit.test.ts`:
  they run it through a stand-in `rustup`,
  and they install nothing.
  (Amended 2026-12-06:
  the action gained a `components` input for the names a job reads,
  added with `rustup component add` and checked against `.tools.rust.options.rustComponents`,
  and its test file grew the checks that add them and refuse an undeclared name;
  `doc/troubleshooting/a-ci-jobs-rust-toolchain-has-no-rust-src-for-the-linters-semantic-tests.md`.)
- The 18 typed install steps become one `uses:` line each.
  The wrapper's release archive and the npm release job gain the step,
  because both compile the crate a release ships.
  The other crates' binary matrices keep the runner's preinstalled toolchain,
  which their own comments record as their choice.
- The gate's base takes the toolchain as the build argument `RUST_TOOLCHAIN`,
  installed with pacman's `rustup`,
  kept in an absolute `RUSTUP_HOME`,
  its directory named by `rustc --print sysroot`,
  first on `PATH`,
  and named in `RUSTUP_TOOLCHAIN`.
  `bin/native-test-base.ts` reads it with the lock's own reader and passes it;
  the base's tag already covers every build argument,
  so a lock that moves the date rebuilds.
- `bin/build-git-test-image.ts` reports the compiler's own version line,
  in place of the pacman package it used to report,
  and refuses a line that is no nightly's.
- `toolchain-lock-node-workflows.unit.test.ts` becomes `toolchain-lock-workflow-toolchains.unit.test.ts`
  and holds three more checks:
  no workflow types a Rust toolchain,
  the action and its program read the lock,
  and every workflow whose jobs compile Rust names the action or the lock's row.

Measured after the change,
on the base this branch builds (`b46f4fc3ea37-f3e4511027e0`):

```text
$ mise run //package/git-policy/cli:test:git-image
Built the gate base ...; rustc 1.102.0-nightly (2be539647 2026-11-29); git version 2.56.1; ...

$ podman run --rm --network=none --user 1000 --env HOME=/opt/tester-home <base> \
    sh -c 'echo PATH=$PATH; echo RUSTUP_TOOLCHAIN=$RUSTUP_TOOLCHAIN; rustc --version; /usr/bin/cargo --version'
PATH=/opt/rustup/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
RUSTUP_TOOLCHAIN=nightly-2026-11-30
rustc 1.102.0-nightly (2be539647 2026-11-29)
cargo 1.102.0-nightly (39eba940b 2026-11-27)
```

`nightly-2026-11-30` is what `toolchain.lock.json` records,
and this workstation's `rustup run nightly-2026-11-30 rustc --version` answers the same line,
so the image's compiler is the lock's.

## The branch the issue names

`fix/git-policy-cli-every-build-uses-the-dated-nightly-the-lock-names`,
tip `0cc8c3ea99` (2026-11-16T01:02:06-05:00),
four commits,
20 files,
14,579 commits behind `main`.
It was read whole and neither merged nor deleted.

Taken:
the action-plus-program shape,
the image's `ARG RUST_TOOLCHAIN` with pacman's `rustup`,
the absolute `RUSTUP_HOME` and the toolchain first on `PATH`,
the guard test's idea,
and the two jobs it added the action to.

Left:
its two lock readers (331 and 254 lines),
because `main` already owns that reading in
`@monochromatic-dev/test-harness-core-matrix/ts/locked-rust-toolchain.ts` and in the step-support helpers;
its version of `bin/native-test-base.ts`,
because `main` has since generalised the image tag over every build argument;
and its two text changes,
one to a handover (which a round does not edit)
and one to a troubleshooting file that no longer exists under that name.

## Controls, and where they live

- **No workflow types a Rust toolchain**,
  in `toolchain-lock-workflow-toolchains.unit.test.ts`:
  red on 36 lines in two workflows before the change,
  passing after.
- **The action exists and its program reads the lock row**,
  in the same file:
  red because the action was absent,
  passing after.
- **Every Rust-compiling workflow names the action or the row**,
  in the same file:
  red on three workflows,
  passing after.
- **The reader of those lines can fail**,
  in the same file:
  two planted workflow texts,
  one typed and one through a variable,
  pass on both arms,
  so the first control is more than a claim about an empty list.
- **The base installs no distribution Rust and takes the argument**,
  in `native-test-base.unit.test.ts`:
  red naming four problems,
  passing after.
- **The package list still installs the tools the tests start**,
  in the same file:
  passing on both arms.
- **The step program installs and exports the lock's name**,
  in `rust-toolchain-setup.unit.test.ts`:
  red because the program was absent,
  passing after.
- **The image's compiler is the lock's**,
  through `mise run //package/git-policy/cli:test:git-image`:
  red answering `rustc 1.100.1` from Arch's `rust`,
  green answering `rustc 1.102.0-nightly (2be539647 2026-11-29)`.

Four of those were also shown failing with the guarded line taken out and restored
(`AGENTS.md` GFP):
the guard on a planted typed step,
the Containerfile on a planted `rust` package,
and the step program on its `GITHUB_ENV` line removed.

## What is open

- No whole container gate ran (`native:test:container`).
  The package's guide says a round runs no whole gate and one gate runs on `main` for each batch of merges.
  What that leaves unproven is that the test image built on the new base compiles the crate and that the
  suite passes there;
  the base itself proves the compiler,
  cargo,
  `cargo clippy` and `cargo nextest` all run.
- No workflow was dispatched,
  so "a release is built by that compiler" rests on two things:
  the step program's four checks,
  and GitHub's `GITHUB_ENV` behaviour.
  Issue 1829's closing wants such a run,
  and this round wrote no closing line for it.
- No cross-vendor review:
  the round is the branch's author,
  and a review by another vendor's agent is the coordinator's to arrange.
- `music-player-release.yml`'s five hand-written lock readings were left alone;
  they already name the lock's row.
- The other crates' binary matrices still build with the runner's preinstalled toolchain,
  as their comments record.
  The owner's answer named the container gate and the release workflow of the wrapper.
- `//package/monorepo-task/core-exec:lint:types` is red for nine `TS2322` errors in
  `src/rust-toolchain-file.unit.test.ts`,
  and that package's whole-package `lint:oxlint` reports 269 warnings and 77 errors,
  in files this round did not touch:
  both stand on `main` and were left as they were found.
- `doc/troubleshooting/cachyos-image-package-and-tool-differences.md` gained the section on what pacman has
  for Rust and on its shims,
  which records the one quirk this change met late:
  `RUSTUP_TOOLCHAIN` beside `PATH`.
- The package README's container section gained the measurement of section "What the change is".

## Files

The package's harness:
`native-test-base.Containerfile`,
`bin/native-test-base.ts`,
`bin/build-git-test-image.ts`,
`bin/native-test-base.unit.test.ts`,
`mise.toml`,
`README.md`,
`SPEC.md`.

The workflow toolchain:
`package/monorepo-task/core-exec/src/rust-toolchain-setup.ts` and its test,
`toolchain-lock-workflow-toolchains.unit.test.ts` (renamed from `toolchain-lock-node-workflows.unit.test.ts`),
`.github/actions/rust-toolchain-setup/action.yml`,
`.github/workflows/cargo-publish.yml`,
`.github/workflows/crate-release.yml`,
`.github/workflows/npm-release.yml`.

The records:
`doc/planning/rust-nightly-always-latest.md`,
`doc/troubleshooting/cachyos-image-package-and-tool-differences.md`,
and this page.

Outside test files,
901 lines added and 156 removed,
of which 285 added and 24 removed are TypeScript,
Containerfile and YAML that is code or configuration,
534 added and 13 removed are prose,
and 82 added and 119 removed are the workflow steps the action replaces.
Test files hold 841 lines added;
the 104 lines of the file the guard test replaces are a rename `git diff` shows as 0 removed.
The crate's Rust is untouched,
so the package's 500,000-line ceiling stands where the merges left it
(335,154 lines of code in 2,643 files by `tokei`).
