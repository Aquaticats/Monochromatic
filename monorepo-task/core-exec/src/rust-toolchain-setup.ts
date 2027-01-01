#!/usr/bin/env node

/**
 The step of `.github/actions/rust-toolchain-setup`: installs the Rust toolchain `chromapm.lock.json` records, and makes
 it the toolchain every later step of the job compiles with.

 The lock holds one Rust toolchain for every build of this repository: `.tools.rust.version`, a dated nightly the daily
 update moves (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`: "Everything nightly. This
 doesn't break "pacman for everything it has" if you're implying pacman doesn't have nightly. And the lock's nightly is
 always the latest nightly anyway."). A workflow that typed the date itself drifted from the lock silently, and one that
 installed the floating `nightly` channel built a release with a compiler the container gate never ran.

 Reads `chromapm.lock.json` from the current directory and appends `RUSTUP_TOOLCHAIN` to the file `GITHUB_ENV` names,
 which is how the later steps of the job come to use this toolchain without naming it: rustup answers the `cargo`,
 `rustc`, `rustdoc` and `rustup` shims on the runner's `PATH` with it, `rustup target add` included.

 The action's `components` input reaches this step as `RUST_COMPONENTS`, one component name per word. The `minimal`
 profile installs no component at all, and a job that runs the linter's semantic rule needs `rust-src` (the rule reads
 `<sysroot>/lib/rustlib/src/rust/library` and refuses to install it); so every name asked for is added with
 `rustup component add`, and every name must be one `.tools.rust.options.rustComponents` of the lock declares, because
 a component no row of the lock names would leave the job asking for one the lock records nothing about. Imports only
 `node:` modules and sibling files that do, because the action runs on a runner that has no dependencies installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/rust-toolchain-setup.ts
 ```
 */

import {
  appendToRunnerFile,
  failWith,
  jsonAt,
  readJsonFile,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import { makeToolchainTheDefaultOfARunner, } from './rustup-default-toolchain-of-a-runner.ts';

//region The lock's row and the step's name for it

/**
 File the lock's toolchain is read from, at the repository root, where every workflow checks the repository out.
 */
const LOCK_PATH = 'chromapm.lock.json';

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
 The row of the lock that lists the components its Rust toolchain row is installed with, as the same kind of `jq` path,
 so the message that refuses a name the lock does not declare points at the place a person adds it.
 */
const RUST_COMPONENTS_ROW = '.tools.rust.options.rustComponents';

/**
 Keys of {@link RUST_COMPONENTS_ROW} in {@link LOCK_PATH}.
 */
const RUST_COMPONENTS_KEYS = [
  'tools',
  'rust',
  'options',
  'rustComponents',
] as const;

/**
 Environment variable rustup reads to decide which of its toolchains a shim stands for.
 */
const TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN';

/**
 Environment variable the action's `components` input reaches this step through, holding one component name per word.
 */
const COMPONENTS_VARIABLE = 'RUST_COMPONENTS';

/**
 What a person does when the lock records no toolchain, which is the same remedy the other readers of the lock give.
 */
const REMEDY = 'Re-resolve the lock with `pants --no-pantsd run //:chromapm.update`, then run this step again';

//endregion The lock's row and the step's name for it

//region The components a calling job asks for

/**
 Splits the `components` input into names, the way the shell step this program replaced split its own input: any run of
 spaces, tabs or line breaks separates two names, and leading or trailing whitespace names nothing.

 @param text - The input's value

 @returns One component name per word, in the order the input gave them

 @example
 ```ts
 wordsOfInput('  rust-src\nclippy ',); // ['rust-src', 'clippy']
 ```
 */
function wordsOfInput(text: string,): readonly string[] {
  // The shell step this program replaced split the input on blanks and line breaks.
  return text
    .replaceAll(
    '\t',
    ' ',
    )
    .replaceAll(
    '\n',
    ' ',
    )
    .split(' ',)
    .filter(function isName(word: string,) {
      return word !== '';
    },);
}

/**
 Adds every component the calling job asks for to the toolchain the lock records, after checking that the lock's Rust
 row declares each name.

 A name the row does not declare ends the step instead of reaching `rustup`: the row is what a lock records about its
 toolchain, and a job that installed a component no row names would leave the next run of
 `pants --no-pantsd run //:chromapm.update` describing a toolchain that is not the one the job builds with.

 @param lock - The parsed lock

 @param toolchain - The dated nightly the components are added to

 @throws {@link StepExitError} With status 1 when the row does not declare a requested name, and with `rustup`'s own
 status when the add fails

 @example
 ```ts
 await addRequestedComponents({ lock, toolchain: recorded, },);
 ```
 */
async function addRequestedComponents(
  {
    lock,
    toolchain,
  }: {
    readonly lock: unknown;
    readonly toolchain: string;
  },
): Promise<void> {
  /**
   The names the calling job asked for; an action no job passes the input to asks for none.
   */
  const requested = wordsOfInput(process.env[COMPONENTS_VARIABLE] ?? '',);
  if (requested.length === 0)
    return;
  /**
   What the lock's Rust row declares, of any JSON type.
   */
  const recorded = jsonAt({
    value: lock,
    keys: RUST_COMPONENTS_KEYS,
  },);
  /**
   The names the row declares, or nothing when the row is absent or is not a list, so a malformed row refuses the name
   a job asks for instead of matching it by accident.
   */
  const declared: readonly unknown[] = Array.isArray(recorded) ? recorded : [];
  for (const component of requested) {
    if (!declared.includes(component,))
      failWith({
        message: `::error::This job asks for the Rust component ${component}, and ${RUST_COMPONENTS_ROW} of ${LOCK_PATH} declares ${JSON.stringify(recorded,) ?? 'nothing'}. A component the lock does not declare would be installed by a job the lock describes without it, so the step installs nothing until the row names it; add it with 'pants --no-pantsd run //:chromapm.update', or ask for one of the components the row names.`,
        status: 1,
      },);
  }
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'component',
      'add',
      ...requested,
      '--toolchain',
      toolchain,
    ],
    cwd: process.cwd(),
  },);
  say(`rust-toolchain-setup: added the components ${requested.join(' ',)} to ${toolchain}, as ${RUST_COMPONENTS_ROW} declares them`,);
}

//endregion The components a calling job asks for

//region The whole step

/**
 Installs the toolchain the lock names, hands it to the job through `GITHUB_ENV` and to Pants tasks as rustup's default,
 and prints the compiler it got.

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
    throw new Error(`chromapm.lock.json records ${JSON.stringify(recorded,) ?? 'nothing'} at ${RUST_TOOLCHAIN_ROW}, which names no toolchain to install. ${REMEDY}.`,);
  say(`rust-toolchain-setup: ${RUST_TOOLCHAIN_ROW} names ${recorded}`,);
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'toolchain',
      'install',
      recorded,
      // The minimal profile carries cargo, rustc, rustdoc and the standard library; a component a job needs is named in
      // the action's `components` input and added below, because the minimal profile installs none.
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
  await makeToolchainTheDefaultOfARunner({
    toolchain: recorded,
    cwd: process.cwd(),
  },);
  await addRequestedComponents({
    lock,
    toolchain: recorded,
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
