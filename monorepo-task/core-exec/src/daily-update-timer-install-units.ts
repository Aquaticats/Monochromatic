/**
 The two unit templates of the daily update, the values they are rendered with and the paths the install reads, until the manager is
 asked to enable the timer. The commands that ask the manager live in `daily-update-timer-install-commands.ts`, and the reload-free
 enable in `daily-update-timer-install-enable.ts`.

 @module
 */

import spawn from 'nano-spawn';
import {
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

/**
 Directory of the unit sources, relative to the repository.
 */
export const UNIT_SOURCE_DIRECTORY = 'package/monorepo-task/core-exec/systemd';

/**
 Name of the service unit, shared by the source folder and the installed folder.
 */
export const SERVICE_UNIT_NAME = 'toolchain-daily-update.service';

/**
 Name of the timer unit.
 */
export const TIMER_UNIT_NAME = 'toolchain-daily-update.timer';

/**
 The one command that enables the installed timer without reloading the manager, which both the failure report and the --no-enable line
 name.
 */
export const TIMER_ENABLE_COMMAND: string
  = `systemctl --user enable --no-reload --now ${TIMER_UNIT_NAME}`;

/**
 Resource caps and time bound of the service, sized from the measured runs in `doc/planning/toolchain-always-latest.md`
 ("Measured run" and "Checking every package after the update") and issue 7117.
 `CPU_QUOTA` is rendered at install time by `cpuQuota` from the installing machine's threads less
 `CPU_QUOTA_SPARE_THREADS` (`src/daily-update-cpu-quota.ts`).
 The start timeout was sized while the run also checked packages here, at four hours; the run builds and tests no package
 now, and the bound stays as the stop for a hung run.
 */
export const SERVICE_LIMITS: Readonly<Record<string, string>> = {
  MEMORY_MAX: '8G',
  TASKS_MAX: '2048',
  TIMEOUT_START: '4h',
};

/**
 Replaces every `@NAME@` placeholder of a unit template.

 @param template - unit text with placeholders

 @param values - placeholder name (without the at signs) to its value

 @returns the rendered text

 @throws Error when the at signs do not pair up or a placeholder has no value, so a unit is never installed half rendered

 @example
 ```ts
 renderUnit({ template: 'WorkingDirectory=@REPOSITORY@', values: { REPOSITORY: '/r', }, },); // 'WorkingDirectory=/r'
 ```
 */
export function renderUnit({
  template,
  values,
}: {
  readonly template: string;
  readonly values: Readonly<Record<string, string>>;
},): string {
  /**
   Text between at signs: even positions are plain text, odd positions are placeholder names.
   */
  const pieces = template.split('@',);
  if ((pieces.length % 2) === 0) {
    throw new Error('the unit template has an at sign that does not pair with another',);
  }
  /**
   Pieces with each placeholder replaced by its value.
   */
  const substituted = pieces.map(function substitute(
    piece,
    index,
  ) {
    if ((index % 2) === 0) {
      return piece;
    }
    /**
     Value for this placeholder name.
     */
    const value = values[piece];
    if (value === undefined) {
      throw new Error(`the unit template has a placeholder @${piece}@ with no value`,);
    }
    return value;
  },);
  return substituted.join('',);
}

/**
 Finds a program on `PATH`.

 @param program - program name

 @returns its absolute path

 @throws Error when `PATH` has no executable of that name

 @example
 ```ts
 await findOnPath('node',); // '~/.local/bin/node'
 ```
 */
export async function findOnPath(program: string,): Promise<string> {
  try {
    return (await spawn(
      'which',
      [program,],
    )).stdout
      .trim();
  }
  catch (error) {
    throw new Error(
      `${program} is not on PATH: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Runs a command and returns its trimmed standard output.

 @param program - program name

 @param args - arguments

 @returns trimmed standard output

 @example
 ```ts
 await outputOf({ program: 'git', args: ['--version',], },);
 ```
 */
export async function outputOf({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<string> {
  return (await spawn(
    program,
    args,
  )).stdout
    .trim();
}

/**
 Checks that a directory is the main checkout, not a linked worktree.

 @param repository - absolute repository path

 @throws Error when the directory is a linked worktree, whose path would not outlive the worktree

 @example
 ```ts
 await requireMainCheckout('~/Monochromatic',);
 ```
 */
export async function requireMainCheckout(repository: string,): Promise<void> {
  /**
   Git directory of the checkout the command runs in.
   */
  const gitDirectory = await outputOf({
    program: 'git',
    args: [
      '-C',
      repository,
      'rev-parse',
      '--absolute-git-dir',
    ],
  },);
  /**
   Git directory shared by every worktree of the repository. Git prints it relative to a main checkout and absolute in a
   linked worktree, so it is resolved against the checkout rather than joined onto it.
   */
  const commonDirectory = resolve(
    repository,
    await outputOf({
      program: 'git',
      args: [
        '-C',
        repository,
        'rev-parse',
        '--git-common-dir',
      ],
    },),
  );
  if (await realpath(gitDirectory,) !== await realpath(commonDirectory,)) {
    throw new Error(`${repository} is a linked worktree; run this from the main checkout, which the units will name`,);
  }
}

/**
 Writes the two rendered unit files into the folder the install writes, side by side.

 @param unitDirectory - folder the rendered units are written into

 @param repository - main checkout holding the unit sources

 @param placeholders - what each placeholder of the templates stands for

 @example
 ```ts
 await writeRenderedUnits({ unitDirectory: '/u', repository: '/r', placeholders, },);
 ```
 */
export async function writeRenderedUnits({
  unitDirectory,
  repository,
  placeholders,
}: {
  readonly unitDirectory: string;
  readonly repository: string;
  readonly placeholders: Readonly<Record<string, string>>;
},): Promise<void> {
  // The two units are separate files, so they are rendered side by side.
  await Promise.all([
    SERVICE_UNIT_NAME,
    TIMER_UNIT_NAME,
  ].map(async function writeUnit(unitName,) {
    /**
     Text of the unit source.
     */
    const template = await readFile(
      join(
        repository,
        UNIT_SOURCE_DIRECTORY,
        unitName,
      ),
      'utf8',
    );
    await writeFile(
      join(
        unitDirectory,
        unitName,
      ),
      renderUnit({
        template,
        values: placeholders,
      },),
    );
  },),);
}
