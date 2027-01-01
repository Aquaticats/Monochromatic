/**
 Logic of `pants --no-pantsd run //:chromapm.timer.install`: renders the versioned systemd unit files of the
 daily update into `~/.config/systemd/user` and enables the timer without ever reloading the user manager.

 A manager reads a unit file when it first loads that unit, and only a reload makes it read a file whose unit it already holds
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`). One reload of this workstation's user manager once
 ended the graphical session (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`), so the install asks for
 none: it writes the files, makes the manager let go of any older copy of them, and enables with `--no-reload`. A manager that keeps its
 copy has the timer running again when it ran before, says which copy it holds, and exits nonzero.

 Run it from the main checkout: the units name that checkout's absolute path. Options: `--no-enable` (write and verify only, leave
 the timer as it was found), `--unit-directory <path>` (default: `$XDG_CONFIG_HOME/systemd/user`), `--repository <path>`
 (default: the current directory). The entry that calls {@link main} is `daily-update-timer-install.ts`.

 @module
 */

import {
  COMMAND_MILLISECONDS,
  complaintOf,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  mkdir,
  realpath,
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
import {
  type InstallCommandRunner,
  type InstallReport,
  installFailureReport,
  runCheckingCommand,
} from './daily-update-timer-install-commands.ts';
import { enableTimerWithManager, } from './daily-update-timer-install-enable.ts';
import {
  findOnPath,
  SERVICE_LIMITS,
  SERVICE_UNIT_NAME,
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
  UNIT_SOURCE_DIRECTORY,
  requireMainCheckout,
  writeRenderedUnits,
} from './daily-update-timer-install-units.ts';

/**
 The report sink a real install uses: standard error, one newline after the text.

 @param text - the report, without its newline
 */
function writeToStandardError(text: string,): void {
  process.stderr
    .write(`${text}\n`,);
}

/**
 Installs the units.

 @param argv - command-line arguments after the program name

 @param run - the runner every command goes through; a control scripts its own

 @param report - the sink every report reaches; a control collects its own

 @param threads - threads of the machine the CPU quota follows; a control scripts its own

 @returns the process exit code

 @throws Error when the directory is a linked worktree, a template cannot be rendered, or a unit file cannot be written

 @example
 ```ts
 process.exitCode = await main({ argv: process.argv.slice(2,), },);
 ```
 */
export async function main({
  argv,
  run = runCheckingCommand,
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
  await writeRenderedUnits({
    unitDirectory,
    repository,
    placeholders,
  },);
  /**
   What the manager's verification of the two written files answered.
   */
  const verified = await run({
    command: 'systemd-analyze',
    words: [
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
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  if (verified.status !== 0) {
    report(installFailureReport({
      unitDirectory,
      step: 'the unit verification',
      failure: complaintOf({ answered: verified, },),
    },),);
    return 1;
  }
  if (values['no-enable'] === true) {
    report(`installed the units in ${unitDirectory}; the timer is not enabled (--no-enable). Enable it with: ${
      TIMER_ENABLE_COMMAND
    }`,);
    return 0;
  }
  return await enableTimerWithManager({
    unitDirectory,
    run,
    report,
  },);
}
