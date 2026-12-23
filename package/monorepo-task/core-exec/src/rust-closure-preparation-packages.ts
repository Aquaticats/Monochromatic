/**
 The two package preparations that run external tools: the terminal's Ghostty offline inputs with the locked Zig on
 PATH, and a Windows-only package's Rust target.

 @module
 */

import { join, } from 'node:path';

import { COMMAND_NOT_FOUND_STATUS, } from './github-actions-step-support-program.ts';
import {
  PreparationCommandError,
  requirePreparationCommand,
  type PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';
import {
  readRepositoryPins,
  requireRustTargetInLock,
} from './rust-closure-preparation-repository.ts';

//region Where a missing Zig is installed from

/**
 How to put the locked Zig on `PATH`, for a runner or a developer machine.
 */
const INSTALL_ZIG_HINT = 'On a GitHub runner run ./.github/actions/repo-tools-setup with zig in its tools input; on a developer machine run `pants --no-pantsd run //:chromapm.install`, which installs the Zig chromapm.lock.json pins.';

//endregion Where a missing Zig is installed from

//region Preparing the terminal and Windows packages

/**
 Checks the locked Zig is on `PATH` and fetches the terminal's offline Ghostty inputs.

 The package's fetch task reads `cargo metadata --locked --offline`, which fails with status 101 on an empty Cargo
 cache, so `cargo fetch --locked` runs first.

 @param folder - Package folder relative to the repository root

 @param packageFolder - Absolute terminal package folder

 @param repoRoot - Repository root

 @param pathValue - Current `PATH` value passed to the commands that run Zig

 @param run - Command runner

 @returns A sentence naming the Zig version and the fetched inputs

 @throws When Zig is missing or has another version, or cargo fetch or the package's fetch script fails

 @example
 ```ts
 await prepareGhosttyOfflineInputs({ folder: 'package/terminal/app', packageFolder, repoRoot, pathValue, run, });
 ```
 */
export async function prepareGhosttyOfflineInputs({
  folder,
  packageFolder,
  repoRoot,
  pathValue,
  run,
}: {
  readonly folder: string;
  readonly packageFolder: string;
  readonly repoRoot: string;
  readonly pathValue: string;
  readonly run: PreparationCommandRunner;
},): Promise<string> {
  /**
   The lock's Zig version and Rust row.
   */
  const pins = await readRepositoryPins({ repoRoot, },);
  /**
   The locked Zig version.
   */
  const { zigVersion, } = pins;
  /**
   Environment the commands taking Zig read, when a `PATH` was given.
   */
  const pathEnvironment = pathValue === '' ? {} : { env: { PATH: pathValue, }, };
  /**
   The command that checks `zig` on `PATH` and prints its version.
   */
  const zigCommand = {
    file: 'zig',
    args: ['version',],
    cwd: repoRoot,
    ...pathEnvironment,
  };
  /**
   What `zig version` answered.
   */
  const zigAnswer = await run(zigCommand,);
  if (zigAnswer.status !== 0) {
    if (zigAnswer.status === COMMAND_NOT_FOUND_STATUS) {
      throw new Error(`Preparing ${folder}: zig is not on PATH, so the Ghostty offline inputs cannot be prepared. ${INSTALL_ZIG_HINT}`,);
    }
    throw new PreparationCommandError({
      folder,
      command: zigCommand,
      answer: zigAnswer,
    },);
  }
  /**
   The Zig version `zig` on `PATH` printed.
   */
  const printedVersion = zigAnswer.stdout
    .trim();
  if (printedVersion !== zigVersion) {
    throw new Error(`Preparing ${folder}: zig on PATH reports ${printedVersion === '' ? '(nothing)' : printedVersion}, but chromapm.lock.json pins ${zigVersion}. ${INSTALL_ZIG_HINT}`,);
  }
  await requirePreparationCommand({
    folder,
    run,
    command: {
      file: 'cargo',
      args: [
        'fetch',
        '--locked',
        '--manifest-path',
        join(
          folder,
          'Cargo.toml',
        ),
      ],
      cwd: repoRoot,
    },
  },);
  await requirePreparationCommand({
    folder,
    run,
    command: {
      file: 'node',
      args: ['bin/fetch-ghostty-offline-inputs.ts',],
      cwd: packageFolder,
      ...pathEnvironment,
    },
  },);
  return `found Zig ${zigVersion} on PATH and fetched the Ghostty offline inputs`;
}

/**
 Adds one Rust target from a package's prerequisite manifest to the lock's toolchain.

 @param folder - Package folder relative to the repository root

 @param target - Rust target triple from the package manifest

 @param repoRoot - Repository root

 @param run - Command runner

 @returns A sentence naming the installed target and toolchain

 @throws When the lock does not list the target or `rustup target add` fails

 @example
 ```ts
 await prepareRustTarget({ folder: 'package/windows-firewall/cli', target, repoRoot, run, });
 ```
 */
export async function prepareRustTarget({
  folder,
  target,
  repoRoot,
  run,
}: {
  readonly folder: string;
  readonly target: string;
  readonly repoRoot: string;
  readonly run: PreparationCommandRunner;
},): Promise<string> {
  /**
   The lock's Zig version and Rust row.
   */
  const pins = await readRepositoryPins({ repoRoot, },);
  requireRustTargetInLock({
    pins,
    folder,
    target,
  },);
  await requirePreparationCommand({
    folder,
    run,
    command: {
      file: 'rustup',
      args: [
        'target',
        'add',
        target,
        '--toolchain',
        pins.rustToolchain,
      ],
      cwd: repoRoot,
    },
  },);
  return `installed Rust target ${target} for toolchain ${pins.rustToolchain}`;
}

//endregion Preparing the terminal and Windows packages
