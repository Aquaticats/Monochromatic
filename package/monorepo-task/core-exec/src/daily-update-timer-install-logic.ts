/**
 Logic of `pants --no-pantsd run //:chromapm.timer.install`: renders the versioned systemd unit files of the
 daily update into
 `~/.config/systemd/user` and enables the timer (never the service).

 Run it from the main checkout: the units name that checkout's absolute path. Options: `--no-enable` (write and reload,
 leave the timer disabled), `--unit-directory <path>` (default: `$XDG_CONFIG_HOME/systemd/user`), `--repository <path>`
 (default: the current directory). The entry that calls {@link main} is `daily-update-timer-install.ts`.

 @module
 */

import spawn from 'nano-spawn';
import dedent from 'string-dedent';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  availableParallelism,
  homedir,
} from 'node:os';
import {
  join,
  resolve,
} from 'node:path';
import { parseArgs, } from 'node:util';

import { cpuQuota, } from './daily-update-cpu-quota.ts';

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
 The one command that enables the installed timer, which both the failure report and the --no-enable line name.
 */
export const TIMER_ENABLE_COMMAND: string = `systemctl --user enable --now ${TIMER_UNIT_NAME}`;

/**
 Resource caps and time bound of the service, sized from the measured runs in `doc/planning/toolchain-always-latest.md`
 ("Measured run" and "Checking every package after the update") and issue 7117.
 `CPU_QUOTA` is rendered at install time by `cpuQuota` from the installing machine's threads less
 `CPU_QUOTA_SPARE_THREADS` (`src/daily-update-cpu-quota.ts`).
 The start timeout covers the update (about 21 minutes in the rehearsal), the baseline pass and the second pass, each
 bounded at 90 minutes by `CHECK_PASS_DEADLINE_MS`: 3.4 hours at most, so four hours.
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
      { cause: error },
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

//region Running one install command, and saying what a failure left behind

/**
 Writes one report line to standard error, where a person running the install reads it.

 @param text - the report, without its newline
 */
export type InstallReport = (text: string,) => void;

/**
 The report sink a real install uses: standard error, one newline after the text.

 @param text - the report, without its newline
 */
function writeToStandardError(text: string,): void {
  process.stderr
    .write(`${text}\n`,);
}

/**
 Runs one program with the terminal inherited, and rejects when it fails.

 @param input - the program and its arguments

 @returns nothing; the program's own output reaches the terminal
 */
export type InstallCommandRunner = (input: {
  /**
   Program name, resolved on `PATH`.
   */
  readonly program: string;
  /**
   Its arguments, one per array entry.
   */
  readonly args: readonly string[];
},) => Promise<void>;

/**
 The runner a real install uses: nano-spawn with stdout, stderr and stdin inherited, so systemd's own words reach the
 person running the install.

 @param program - program name, resolved on `PATH`

 @param args - its arguments, one per array entry
 */
async function runInheriting({
  program,
  args,
}: {
  /**
   Program name, resolved on `PATH`.
   */
  readonly program: string;
  /**
   Its arguments, one per array entry.
   */
  readonly args: readonly string[];
},): Promise<void> {
  await spawn(
    program,
    [...args,],
    { stdio: 'inherit', },
  );
}

/**
 Says what a failed install left behind: units written, and a timer that is not enabled.

 The units are written before the verification, the reload and the enable, so a failure at any of those three leaves the
 files in place and the timer off. Before this report existed the failure was a bare rejection from the spawn, which said
 neither that the units were written nor how to finish, and on 2026-11-17 exactly that left the timer off for twelve days
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).

 @param unitDirectory - the unit folder the files were written to

 @param step - the step that failed, in the words the report uses

 @param failure - that step's own failure text

 @returns the report, ready for standard error

 @example
 ```ts
 installFailureReport({ unitDirectory: '/u', step: 'the unit verification', failure: 'exited 1' });
 ```
 */
export function installFailureReport({
  unitDirectory,
  step,
  failure,
}: {
  /**
   Folder the rendered units were written to.
   */
  readonly unitDirectory: string;
  /**
   The step that failed, in the words the report uses.
   */
  readonly step: string;
  /**
   That step's own failure text.
   */
  readonly failure: string;
},): string {
  return dedent`
    The daily update's units are written in ${unitDirectory}, and the timer is not enabled, because ${step} failed.
    ${failure}
    Finish the install with: systemctl --user enable --now ${TIMER_UNIT_NAME}
  `;
}

/**
 Runs one install command, and on failure says what the failed install left behind before the failure goes on.

 @param program - program name, resolved on `PATH`

 @param args - its arguments, one per array entry

 @param step - the step's name for the report

 @param unitDirectory - folder the rendered units were written to

 @param run - the runner that runs the command

 @param report - the sink the report reaches

 @throws Error the command's own failure, after the report is written
 */
async function runOrExplain({
  program,
  args,
  step,
  unitDirectory,
  run,
  report,
}: {
  /**
   Program name, resolved on `PATH`.
   */
  readonly program: string;
  /**
   Its arguments, one per array entry.
   */
  readonly args: readonly string[];
  /**
   The step's name for the report.
   */
  readonly step: string;
  /**
   Folder the rendered units were written to.
   */
  readonly unitDirectory: string;
  /**
   The runner that runs the command.
   */
  readonly run: InstallCommandRunner;
  /**
   The sink the report reaches.
   */
  readonly report: InstallReport;
},): Promise<void> {
  try {
    await run({
      program,
      args,
    },);
  }
  catch (error) {
    report(installFailureReport({
      unitDirectory,
      step,
      failure: caughtValueText(error,),
    },),);
    throw error;
  }
}

//endregion

/**
 Installs the units.

 @param argv - command-line arguments after the program name

 @param run - the runner every command goes through; a control scripts its own

 @param report - the sink every report reaches; a control collects its own

 @param threads - threads of the machine the CPU quota follows; a control scripts its own

 @returns the process exit code

 @throws Error when the directory is a linked worktree, a template cannot be rendered, or systemd rejects a unit

 @example
 ```ts
 process.exitCode = await main({ argv: process.argv.slice(2,), },);
 ```
 */
export async function main({
  argv,
  run = runInheriting,
  report = writeToStandardError,
  threads = availableParallelism(),
}: {
  /**
   Command-line arguments after the program name.
   */
  readonly argv: readonly string[];
  /**
   The runner every command goes through; a control scripts its own.
   */
  readonly run?: InstallCommandRunner;
  /**
   The sink every report reaches; a control collects its own.
   */
  readonly report?: InstallReport;
  /**
   Threads of the machine the CPU quota follows; a control scripts its own.
   */
  readonly threads?: number;
},): Promise<number> {
  /**
   Options of the command line.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      'no-enable': { type: 'boolean', },
      'unit-directory': { type: 'string', },
      repository: { type: 'string', },
    },
    strict: true,
  },);
  /**
   Absolute path of the main checkout the units will name.
   */
  const repository = await realpath(values.repository ?? process.cwd(),);
  await requireMainCheckout(repository,);
  /**
   Folder the rendered units are written to.
   */
  const unitDirectory = values['unit-directory']
    ?? join(
      process.env
        .XDG_CONFIG_HOME
        ?? join(
          homedir(),
          '.config',
        ),
      'systemd',
      'user',
    );
  /**
   Values of the unit templates' placeholders.
   */
  const placeholders: Readonly<Record<string, string>> = {
    REPOSITORY: repository,
    HOME: homedir(),
    NODE: await findOnPath('node',),
    CPU_QUOTA: cpuQuota({ threads, },),
    ...SERVICE_LIMITS,
  };

  await mkdir(
    unitDirectory,
    { recursive: true, },
  );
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
  await runOrExplain({
    program: 'systemd-analyze',
    args: [
      '--user',
      'verify',
      join(
        unitDirectory,
        SERVICE_UNIT_NAME,
      ),
      join(
        unitDirectory,
        TIMER_UNIT_NAME,
      ),
    ],
    step: 'the unit verification',
    unitDirectory,
    run,
    report,
  },);
  await runOrExplain({
    program: 'systemctl',
    args: [
      '--user',
      'daemon-reload',
    ],
    step: 'the reload of the unit files',
    unitDirectory,
    run,
    report,
  },);
  if (values['no-enable'] === true) {
    report(`installed the units in ${unitDirectory}; the timer is not enabled (--no-enable). Enable it with: ${
      TIMER_ENABLE_COMMAND
    }`,);
    return 0;
  }
  await runOrExplain({
    program: 'systemctl',
    args: [
      '--user',
      'enable',
      '--now',
      TIMER_UNIT_NAME,
    ],
    step: 'the enable of the timer',
    unitDirectory,
    run,
    report,
  },);
  return 0;
}
