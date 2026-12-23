/**
 The two package preparations that run external tools: the terminal's locked Zig and Ghostty offline inputs, and a
 Windows-only package's Rust target.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  requirePreparationCommand,
  type PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';
import {
  readRepositoryPins,
  requireRustTargetInLock,
} from './rust-closure-preparation-repository.ts';
import {
  ensureLockedZig,
  pathWithDirectory,
} from './rust-closure-preparation-zig.ts';

//region The environment the package preparations read

/**
 Environment variables these package preparations read.
 */
export type PackagePreparationEnvironment = {
  /**
   Runner file that later workflow steps read `PATH` additions from.
   */
  readonly GITHUB_PATH?: string;
};

//endregion The environment the package preparations read

//region Preparing the terminal and Windows packages

/**
 Installs the locked Zig and fetches the terminal's offline Ghostty inputs.

 The package's fetch task reads `cargo metadata --locked --offline`, which fails with status 101 on an empty Cargo
 cache, so `cargo fetch --locked` runs first.

 @param folder - Package folder relative to the repository root

 @param packageFolder - Absolute terminal package folder

 @param repoRoot - Repository root

 @param home - User's home directory

 @param pathValue - Current `PATH` value

 @param platformId - Lock platform id, overridden only by a test

 @param run - Command runner

 @param download - Downloads the archive address to bytes

 @param environment - Environment read for the runner path file

 @returns A sentence naming the Zig version and the fetched inputs

 @throws When Zig install, cargo fetch or the package's fetch script fails

 @example
 ```ts
 await prepareGhosttyOfflineInputs({ folder: 'package/terminal/app', packageFolder, repoRoot, home, pathValue, run, download, environment, });
 ```
 */
export async function prepareGhosttyOfflineInputs({
  folder,
  packageFolder,
  repoRoot,
  home,
  pathValue,
  platformId,
  run,
  download,
  environment,
}: {
  readonly folder: string;
  readonly packageFolder: string;
  readonly repoRoot: string;
  readonly home: string;
  readonly pathValue: string;
  readonly platformId?: string;
  readonly run: PreparationCommandRunner;
  readonly download: (url: string,) => Promise<Uint8Array>;
  readonly environment: PackagePreparationEnvironment;
},): Promise<string> {
  /**
   The lock's Zig pin and Rust row.
   */
  const pins = await readRepositoryPins({
    repoRoot,
    ...(platformId === undefined ? {} : { platformId, }),
  },);
  /**
   The locked Zig version.
   */
  const { version: zigVersion, } = pins.zig;
  /**
   Where Zig was installed and linked.
   */
  const zig = await ensureLockedZig({
    folder,
    pin: pins.zig,
    home,
    pathValue,
    run,
    download,
  },);
  /**
   The `PATH` value carrying the installed Zig directory first.
   */
  const pathWithZig = pathWithDirectory({
    pathValue,
    directory: zig.linkDirectory,
  },);
  /**
   Every directory currently named on `PATH`.
   */
  const pathDirectories = pathValue.split(delimiter,);
  if (!pathDirectories.includes(zig.linkDirectory,)) {
    /**
     Runner path file that adds the link directory for later steps, when the runner provides one.
     */
    const runnerPath = environment.GITHUB_PATH;
    if ((runnerPath !== undefined) && (runnerPath !== '')) {
      await appendFile(
        runnerPath,
        `${zig.linkDirectory}\n`,
        'utf8',
      );
    }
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
      env: { PATH: pathWithZig, },
    },
  },);
  return `installed Zig ${zigVersion} at ${zig.linkPath} and fetched the Ghostty offline inputs`;
}

/**
 Adds one Rust target from a package's prerequisite manifest to the lock's toolchain.

 @param folder - Package folder relative to the repository root

 @param target - Rust target triple from the package manifest

 @param repoRoot - Repository root

 @param platformId - Lock platform id, overridden only by a test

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
  platformId,
  run,
}: {
  readonly folder: string;
  readonly target: string;
  readonly repoRoot: string;
  readonly platformId?: string;
  readonly run: PreparationCommandRunner;
},): Promise<string> {
  /**
   The lock's Zig pin and Rust row.
   */
  const pins = await readRepositoryPins({
    repoRoot,
    ...(platformId === undefined ? {} : { platformId, }),
  },);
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
