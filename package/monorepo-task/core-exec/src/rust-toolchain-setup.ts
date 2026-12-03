#!/usr/bin/env node

/**
 The step of `.github/actions/rust-toolchain-setup`: installs the Rust toolchain `toolchain.lock.json` records, and makes
 it the toolchain every later step of the job compiles with.

 The lock holds one Rust toolchain for every build of this repository: `.tools.rust.version`, a dated nightly the daily
 update moves (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`: "Everything nightly. This
 doesn't break "pacman for everything it has" if you're implying pacman doesn't have nightly. And the lock's nightly is
 always the latest nightly anyway."). A workflow that typed the date itself drifted from the lock silently, and one that
 installed the floating `nightly` channel built a release with a compiler the container gate never ran.

 Reads `toolchain.lock.json` from the current directory and appends `RUSTUP_TOOLCHAIN` to the file `GITHUB_ENV` names,
 which is how the later steps of the job come to use this toolchain without naming it: rustup answers the `cargo`,
 `rustc`, `rustdoc` and `rustup` shims on the runner's `PATH` with it, `rustup target add` included. Imports only
 `node:` modules and sibling files that do, because the action runs on a runner that has no dependencies installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/rust-toolchain-setup.ts
 ```
 */

import {
  appendToRunnerFile,
  jsonAt,
  readJsonFile,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

//region The lock's row and the step's name for it

/**
 File the lock's toolchain is read from, at the repository root, where every workflow checks the repository out.
 */
const LOCK_PATH = 'toolchain.lock.json';

/**
 The row of the lock that names the Rust toolchain, as a `jq` path, so the line that writes `RUSTUP_TOOLCHAIN` and the
 line that fails name the same place.
 */
const RUST_TOOLCHAIN_ROW = '.tools.rust.version';

/**
 Keys of {@link RUST_TOOLCHAIN_ROW} in {@link LOCK_PATH}.
 */
const RUST_TOOLCHAIN_KEYS = [
  'tools',
  'rust',
  'version',
] as const;

/**
 Environment variable rustup reads to decide which of its toolchains a shim stands for.
 */
const TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN';

/**
 What a person does when the lock records no toolchain, which is the same remedy the other readers of the lock give.
 */
const REMEDY = 'Re-resolve the lock with `mise run toolchain:update`, then run this step again';

//endregion The lock's row and the step's name for it

//region The whole step

/**
 Installs the toolchain the lock names, hands it to the job through `GITHUB_ENV`, and prints the compiler it got.

 The print is `rustc --version --verbose` read through `rustup run`, because this step's own environment predates the line
 it appended: the release, the commit and the host of the compiler are then in the log of every job that builds with it,
 which is what a release's evidence was missing while the jobs installed the floating channel.

 @throws {@link StepExitError} With `rustup`'s own status when the install or the version question fails

 @example
 ```ts
 await installLockedRustToolchain();
 ```
 */
async function installLockedRustToolchain(): Promise<void> {
  /**
   The parsed lock, read from the checkout the step runs in.
   */
  const lock = await readJsonFile(LOCK_PATH,);
  /**
   The Rust toolchain the lock records, of any JSON type.
   */
  const recorded: unknown = jsonAt({
    value: lock,
    keys: RUST_TOOLCHAIN_KEYS,
  },);
  if (((typeof recorded) !== 'string') || (recorded === ''))
    throw new Error(`toolchain.lock.json records ${JSON.stringify(recorded,) ?? 'nothing'} at ${RUST_TOOLCHAIN_ROW}, which names no toolchain to install. ${REMEDY}.`,);
  say(`rust-toolchain-setup: ${RUST_TOOLCHAIN_ROW} names ${recorded}`,);
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'toolchain',
      'install',
      recorded,
      // The minimal profile carries cargo, rustc, rustdoc and the standard library; a job adds a component or a target
      // for itself, in a step of its own, after this one.
      '--profile',
      'minimal',
      '--no-self-update',
    ],
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `${TOOLCHAIN_VARIABLE}=${recorded}\n`,
  },);
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'run',
      recorded,
      'rustc',
      '--version',
      '--verbose',
    ],
    cwd: process.cwd(),
  },);
}

//endregion The whole step

await runStep(installLockedRustToolchain,);
