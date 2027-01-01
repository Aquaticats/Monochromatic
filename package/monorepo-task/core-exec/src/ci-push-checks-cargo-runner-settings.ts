/**
 The Cargo settings the Rust jobs of `.github/workflows/push-checks.yml` write into the runner's Cargo configuration
 folder before their tasks run, and the Cargo home folder those settings go into.

 The jobs run on a runner whose compile needs neither an incremental cache nor debugging data, and a file carries the
 settings because Pants hands a task only the environment variables its target names.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { readTextIfPresent, } from './github-actions-step-support.ts';

//region Constants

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
 Folder under the home folder that Cargo reads its configuration from when `CARGO_HOME` names none.
 */
const DEFAULT_CARGO_HOME = '.cargo';

/**
 The most parallel front-end threads one compiler may use: the Cargo book recommends at most eight
 (<https://doc.rust-lang.org/cargo/guide/build-performance.html#enable-the-experimental-parallel-frontend>), and 16
 threads were slower than eight in one round of the 2027-01-01 measurement of `package/git-policy/cli`
 (`package/git-policy/cli/doc/development-profile-measurements.md`).
 */
const MOST_PARALLEL_FRONTEND_THREADS = 8;

//endregion Constants

//region The settings

/**
 The `[build]` line that lets each compiler use parallel front-end threads: the machine's processors, at most
 {@link MOST_PARALLEL_FRONTEND_THREADS}, and no line on a personal computer. `--jobs-frontend` replaces `-Zthreads`
 and needs `-Zunstable-options`. `GITHUB_ACTIONS` is true on every build machine: GitHub's runners, Namespace
 machines and the rented machine leg (`ci-rented-machine-leg.ts`).

 @param githubActions - the `GITHUB_ACTIONS` value

 @param processors - whole processors the machine has, read at run time

 @returns the build line, or none

 @example
 ```ts
 parallelFrontendBuildLinesOf({ githubActions: 'true', processors: 4 });
 // ['rustflags = ["-Zunstable-options", "--jobs-frontend=4"]']
 ```
 */
export function parallelFrontendBuildLinesOf({
  githubActions,
  processors,
}: {
  readonly githubActions: string;
  readonly processors: number;
},): readonly string[] {
  if (githubActions !== 'true') return [];
  /**
   The most front-end threads this machine may use.
   */
  const threads = Math.min(
    processors,
    MOST_PARALLEL_FRONTEND_THREADS,
  );
  return [`rustflags = ["-Zunstable-options", "--jobs-frontend=${String(threads,)}"]`,];
}

/**
 Adds lines to the `[build]` table of the Cargo configuration file in the runner workspace folder, one folder above the
 checkout: the jobs' tasks read it, while a test's own Cargo command below the build folder does not.

 @param runnerWorkspace - the runner workspace folder, empty outside a GitHub runner

 @param buildLines - the lines to put in the `[build]` table, none to write nothing

 @example
 ```ts
 await appendRunnerWorkspaceCargoSettings({ runnerWorkspace: '/home/runner/work/Monochromatic', buildLines: ['rustflags = "…"'] });
 ```
 */
export async function appendRunnerWorkspaceCargoSettings({
  runnerWorkspace,
  buildLines,
}: {
  readonly runnerWorkspace: string;
  readonly buildLines: readonly string[];
},): Promise<void> {
  if ((runnerWorkspace === '') || (buildLines.length === 0)) return;
  /**
   The `.cargo` folder of the runner workspace.
   */
  const folder = join(
    runnerWorkspace,
    '.cargo',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The Cargo configuration file the runner workspace holds.
   */
  const path = join(
    folder,
    'config.toml',
  );
  /**
   What the file holds before this call.
   */
  const current = await readTextIfPresent(path,);
  /**
   The build table these lines stand in.
   */
  const table = [
    BUILD_TABLE,
    ...buildLines,
  ].join('\n',);
  if (current.includes(`${table}\n`,)) return;
  /**
   What the file should hold after this call.
   */
  const text = current.includes(`${BUILD_TABLE}\n`,)
    ? current.replace(
      `${BUILD_TABLE}\n`,
      `${table}\n`,
    )
    : `${current}${(current === '') || current.endsWith('\n',) ? '' : '\n'}${table}\n`;
  await writeFile(
    path,
    text,
    'utf8',
  );
}

/**
 Appends the Cargo settings to `config.toml` of the Cargo home folder: no incremental cache and no debugging data, which a
 runner's compile needs neither of. A file carries them because Pants hands a task only the environment variables its
 target names.

 A file that holds these settings already stays as it is: a job can run twice on one rented machine, and Cargo refuses a
 file that names a table twice.

 @param cargoHome - The Cargo home folder whose `config.toml` the settings go into

 @param buildLines - further lines of the `[build]` table

 @param furtherLines - further tables, written after the settings

 @example
 ```ts
 await appendCargoSettings({ cargoHome: '/home/runner/.cargo' });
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
  /**
   The file Cargo reads.
   */
  const path = join(
    cargoHome,
    'config.toml',
  );
  /**
   What this call adds to it.
   */
  const settings = `${[
    ...CARGO_CONFIG_LINES.flatMap(function withBuildLines(line: string,): readonly string[] {
      if (line !== BUILD_TABLE) return [line,];
      return [
        line,
        ...buildLines,
      ];
    },),
    ...furtherLines,
  ].join('\n',)}\n`;
  // Makes the file when there is none, so the read after it always finds one.
  await appendFile(
    path,
    '',
    'utf8',
  );
  /**
   What the file holds before this call.
   */
  const before = await readFile(
    path,
    'utf8',
  );
  if (before.includes(settings,)) return;
  await appendFile(
    path,
    settings,
    'utf8',
  );
}

//endregion The settings

//region Where Cargo reads it

/**
 Resolves the Cargo home folder the way `${CARGO_HOME:-$HOME/.cargo}` does: `CARGO_HOME` when it is set and nonempty,
 otherwise `.cargo` under the home folder.

 @param cargoHome - The `CARGO_HOME` value, empty when unset

 @param home - The `HOME` value, empty when unset

 @returns The folder Cargo reads its configuration from

 @example
 ```ts
 const cargoHome = cargoHomeOf({ cargoHome: '/home/runner/.cargo', home: '/home/runner' });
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

//endregion Where Cargo reads it
