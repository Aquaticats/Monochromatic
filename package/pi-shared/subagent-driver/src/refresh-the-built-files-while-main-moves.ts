#!/usr/bin/env node
/**
 `refresh-the-built-files-while-main-moves`: rebuilds the built file Pi loads of every plugin of this repository for the commit the main
 checkout's `main` stands at, takes another pass for each move of `main` that lands while a pass runs, and says in words a person can
 act on what it could not rebuild. This is what `pi-plugins-refresh.service` runs at each move (`../README.md`, "The unit that rebuilds
 them when main moves").

 Options: `--repository <path>` (default: the checkout this command runs in, found by walking up from the working folder),
 `--deadline-seconds <n>` (default: {@link RUN_SECONDS}), and `--quiet-when-current`, which says nothing when one pass found every
 built file current, so a journal gets a line per move only when the move changed something or could not be rebuilt.

 @module
 */

import {
  argv,
  cwd,
  stderr,
} from 'node:process';
import { realpath, } from 'node:fs/promises';
import { parseArgs, } from 'node:util';
import { bringTheBuiltFilesOfThePiPluginsUpToDate, } from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { pluginPackagesOfACheckout, } from './reading-the-plugin-packages-of-a-checkout.ts';
import { changedInputsOf, } from './the-paths-a-pi-plugin-is-built-from.ts';
import {
  installDiffersFromTheLock,
  headOf,
  workingTreeChangesIn,
} from './reading-the-main-checkout-before-a-refresh.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  RUN_SECONDS,
  linesOfWhatAPersonCanDo,
  rebuildWhileMainMoves,
} from './refreshing-the-built-files-while-main-moves.ts';

/**
 The word that keeps this command silent when one pass found every built file current, which is the shape the unit's service wants.
 */
const QUIET_WHEN_CURRENT = '--quiet-when-current';

/**
 The status this command leaves when the built files are not the ones the checkout's `main` commit would produce, which the service's
 own journal and state show as a failed run.
 */
const NOT_CURRENT_STATUS = 1;

/**
 Sends one line to the journal.

 @param line - the line, without its newline
 */
function say(line: string,): void {
  stderr.write(`${line}\n`,);
}

//region The command

/**
 Options of the command line.
 */
const { values, } = parseArgs({
  args: argv.slice(2,),
  options: {
    repository: { type: 'string', },
    'deadline-seconds': { type: 'string', },
    'quiet-when-current': { type: 'boolean', },
  },
  strict: true,
},);

/**
 The checkout whose built files Pi loads, which is the one this command was run in unless another was named.
 */
const mainCheckout = await realpath(values.repository ?? await checkoutFolderOf({ from: cwd(), },),);

/**
 What one run of the service did.
 */
const run = await rebuildWhileMainMoves({
  mainCheckout,
  refresh: function refresh(input,) {
    return bringTheBuiltFilesOfThePiPluginsUpToDate({
      mainCheckout: input.mainCheckout,
      run: runCommandWithChildProcess,
    },);
  },
  readTheCommit: function readTheCommit(input,) {
    return headOf({
      run: runCommandWithChildProcess,
      mainCheckout: input.mainCheckout,
    },);
  },
  say,
  deadlineMilliseconds: (values['deadline-seconds'] === undefined
    ? RUN_SECONDS
    : Number(values['deadline-seconds'],)) * MILLISECONDS_PER_SECOND,
},);

if (run.current) {
  if ((values['quiet-when-current'] !== true) || (run.passes > 1)) {
    say(
      `pi plugins: every built file in ${mainCheckout} is current for main at ${run.heads
        .at(-1,)
        ?? 'no commit'}`
        + ` after ${String(run.passes,)} pass(es)`,
    );
  }
}
else {
  // The remedies are read from the checkout itself rather than from the words of the line the refresh printed, so a change to those
  // words cannot quietly turn an actionable journal line into one that names no step.
  /**
   What the checkout says about the two states a rebuild cannot start from, asked side by side.
   */
  const [changes, installDiffers, packages,] = await Promise.all([
    workingTreeChangesIn({
      run: runCommandWithChildProcess,
      mainCheckout,
    },),
    installDiffersFromTheLock({ mainCheckout, },),
    pluginPackagesOfACheckout({ mainCheckout, },),
  ],);
  for (const line of linesOfWhatAPersonCanDo({
    mainCheckout,
    stopping: {
      installDiffers,
      ...(changes.paths === undefined
        ? {}
        : {
          changedPaths: changedInputsOf({
            plugins: packages.plugins,
            changedPaths: changes.paths,
            workspacePackages: packages.workspacePackages,
          },)
            .length,
        }),
    },
  },)) {
    say(line,);
  }
  process.exitCode = NOT_CURRENT_STATUS;
}

//endregion
