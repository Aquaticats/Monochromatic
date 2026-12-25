#!/usr/bin/env node

/**
 The "Fetch the locked crates the tests of the wrapper's tools compile against" step of `.github/workflows/push-checks.yml`:
 writes Cargo's build and development-profile settings into the runner's Cargo configuration folder and fetches the locked
 crates of the three wrapper sidecar manifests before their tests run offline.

 Those tests run offline and locked, so every crate their manifests lock must be in the registry cache first. Three
 crates and their tests build at once, and with debugging data and incremental caches that filled a disk of 50 GB on a
 rented machine, so Cargo's settings turn both off. The settings also give the three crates one build folder and one
 optimization level of build scripts: each crate is a workspace of its own, so without them the wrapper and nearly every
 crate below it were compiled three times over, side by side. The settings go into the runner's `config.toml`, because
 Pants hands a task only the environment variables its target names.

 Imports only `node:` modules and sibling files that do, because the workflow runs it with the runner's Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-fetch-locked-crates.ts
 ```
 */

import {
  appendFile,
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  runProgramOrEnd,
  runStep,
} from './github-actions-step-support.ts';

//region Constants

/**
 The three wrapper sidecar manifests whose locked crates the tests of this job compile against.
 */
export const SIDECAR_MANIFESTS: readonly string[] = [
  'package/git-policy/cli.container-tests/Cargo.toml',
  'package/git-policy/cli.e2e/Cargo.toml',
  'package/git-policy/cli.mutation/Cargo.toml',
];

/**
 The header of the table that holds the build settings.
 */
const BUILD_TABLE = '[build]';

/**
 The Cargo settings appended to the runner's `config.toml`: no incremental cache, and no debugging data.
 */
const CARGO_CONFIG_LINES = [
  BUILD_TABLE,
  'incremental = false',
  '[profile.dev]',
  'debug = 0',
];

/**
 The line of the `[build]` table that gives the three sidecar crates one build folder, outside the checkout, so that what
 they share is compiled once. A Cargo that finds the folder locked waits, and finds the shared crates built when it gets
 the lock.
 */
const SHARED_BUILD_FOLDER_LINE = 'build-dir = "{cargo-cache-home}/build/git-wrapper-tools"';

/**
 The table that optimizes build scripts and procedural macros, which the manifests of two of the sidecar crates set for
 the wrapper's scanner and the third's does not. A unit built one way is not the unit built the other way, and neither is
 anything that depends on it, so the shared folder holds one copy only when all three build scripts alike.
 */
const SHARED_BUILD_SCRIPT_LINES: readonly string[] = [
  '[profile.dev.build-override]',
  'opt-level = 3',
];

/**
 Folder under the home folder that Cargo reads its configuration from when `CARGO_HOME` names none.
 */
const DEFAULT_CARGO_HOME = '.cargo';

//endregion Constants

//region The step

/**
 Appends the Cargo settings to `config.toml` of the Cargo home folder: no incremental cache and no debugging data, which a
 runner's compile needs neither of. A file carries them because Pants hands a task only the environment variables its
 target names.

 @param cargoHome - The Cargo home folder whose `config.toml` the settings go into

 @param buildLines - further lines of the `[build]` table

 @param furtherLines - further tables, written after the settings

 @example
 ```ts
 await appendCargoSettings({ cargoHome: '/home/runner/.cargo', },);
 ```
 */
export async function appendCargoSettings({
  cargoHome,
  buildLines = [],
  furtherLines = [],
}: {
  readonly cargoHome: string;
  readonly buildLines?: readonly string[];
  readonly furtherLines?: readonly string[];
},): Promise<void> {
  await mkdir(
    cargoHome,
    { recursive: true, },
  );
  await appendFile(
    join(
      cargoHome,
      'config.toml',
    ),
    `${[
      ...CARGO_CONFIG_LINES.flatMap(function withBuildLines(line: string,): readonly string[] {
        if (line !== BUILD_TABLE) return [line,];
        return [
          line,
          ...buildLines,
        ];
      },),
      ...furtherLines,
    ].join('\n',)}\n`,
    'utf8',
  );
}

/**
 Writes the Cargo settings, the shared build folder's among them, and fetches the locked crates of the three sidecar
 manifests.

 @param cargoHome - The Cargo home folder whose `config.toml` the settings go into
 
 @param cwd - The checkout folder the commands run in

 @throws {@link StepExitError} With `cargo`'s own status when a fetch fails

 @example
 ```ts
 await fetchLockedCrates({ cargoHome: '/home/runner/.cargo', cwd: process.cwd(), },);
 ```
 */
async function fetchLockedCrates(
  {
    cargoHome,
    cwd,
  }: {
    readonly cargoHome: string;
    readonly cwd: string;
  },
): Promise<void> {
  await appendCargoSettings({
    cargoHome,
    buildLines: [SHARED_BUILD_FOLDER_LINE,],
    furtherLines: SHARED_BUILD_SCRIPT_LINES,
  },);
  // The three fetches run one after another, as the shell step ran them: the first that fails ends the step.
  for (const manifest of SIDECAR_MANIFESTS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a failed fetch must end the step before the next starts.
    await runProgramOrEnd({
      file: 'cargo',
      args: [
        'fetch',
        '--locked',
        '--manifest-path',
        manifest,
      ],
      cwd,
    },);
  }
}

/**
 Reads one environment variable, answering the empty string when it is absent as the shell does for an unset variable
 after a default.

 @param name - Variable name

 @returns Its value, or the empty string when unset

 @example
 ```ts
 const home = environmentValueOf('HOME',);
 ```
 */
function environmentValueOf(name: string,): string {
  return process.env[name] ?? '';
}

/**
 Resolves the Cargo home folder the way `${CARGO_HOME:-$HOME/.cargo}` does: `CARGO_HOME` when it is set and nonempty,
 otherwise `.cargo` under the home folder.

 @param cargoHome - The `CARGO_HOME` value, empty when unset

 @param home - The `HOME` value, empty when unset

 @returns The folder Cargo reads its configuration from

 @example
 ```ts
 const cargoHome = cargoHomeOf({ cargoHome: '/home/runner/.cargo', home: '/home/runner', },);
 ```
 */
export function cargoHomeOf(
  {
    cargoHome,
    home,
  }: {
    readonly cargoHome: string;
    readonly home: string;
  },
): string {
  if (cargoHome !== '')
    return cargoHome;
  return join(
    home,
    DEFAULT_CARGO_HOME,
  );
}

//endregion The step

if (import.meta.main) {
  await runStep(async function runFetchLockedCrates(): Promise<void> {
    await fetchLockedCrates({
      cargoHome: cargoHomeOf({
        cargoHome: environmentValueOf('CARGO_HOME',),
        home: environmentValueOf('HOME',),
      },),
      cwd: process.cwd(),
    },);
  },);
}
