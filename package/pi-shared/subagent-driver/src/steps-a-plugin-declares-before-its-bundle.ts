/**
 Runs the steps a plugin package declares before it bundles, through Pants, before the refresh calls the bundler itself (issue 6792).

 Which targets those are is the package's to declare and this refresh's to read, never a list of package names kept here: the
 committed Pants targets hold the answer, and `./the-pants-targets-of-a-package.ts` reads them. Each step is handed to Pants whole,
 so Pants owns the target's own dependencies, its shell and its environment.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { PiPluginBuiltFile, } from './built-files-of-the-pi-plugins.ts';
import type { RunCommand, } from './run-command.ts';
import {
  BUNDLING_TARGET_NAME,
  type DeclaredSteps,
  stepsDeclaredBeforeTheBundle,
} from './the-pants-targets-of-a-package.ts';
import { complaintAndStatusOf, } from './the-complaint-of-a-failed-command.ts';

export {
  BUNDLING_TARGET_NAME,
  type DeclaredSteps,
  stepsDeclaredBeforeTheBundle,
} from './the-pants-targets-of-a-package.ts';

//region Constants

/**
 The program that owns this repository's tasks, which runs each declared step.
 */
export const PANTS_PROGRAM = 'pants';

/**
 Seconds one declared step may take. The slowest of the steps this repository's three packages declare reads a provider's live
 listing, so a step still running after two minutes is one that will not end.
 */
const STEP_SECONDS = 120;

//endregion Constants

//region Running what a package declares

/**
 Runs one step a package declares, answering what a person is told when it did not end at 0.

 @param run - how a command is run

 @param plugin - the package whose step this is

 @param step - the Pants target address the package declared

 @returns why the step did not end at 0, or nothing when it did

 @example
 ```ts
 const reason = await runOneDeclaredStep({ run, plugin, step: '//package/x:generate', });
 ```
 */
async function runOneDeclaredStep({
  run,
  plugin,
  step,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
  readonly step: string;
},): Promise<string> {
  /**
   What Pants answered when asked to run the step, in the package's own folder.
   */
  const answered = await run({
    command: PANTS_PROGRAM,
    words: [
      '--no-pantsd',
      'export-codegen',
      step,
    ],
    folder: plugin.folder,
    timeoutMilliseconds: STEP_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  if (answered.killedByItsOwnBound === true) {
    return `the step "${step}" of ${plugin.name} did not end within ${String(STEP_SECONDS,)} s, so it was stopped`;
  }
  if (answered.problem !== undefined) {
    return `the step "${step}" of ${plugin.name} could not be run: ${answered.problem}`;
  }
  if (answered.status !== 0) {
    return `the step "${step}" of ${plugin.name} failed: ${complaintAndStatusOf({ answered, },)}`;
  }
  return '';
}

/**
 Runs every step a package declares before it bundles, in the order its bundling target names them, and stops at the first that does
 not end at 0.

 @param run - how a command is run

 @param plugin - the package whose steps are run

 @returns why a step did not end at 0, or nothing when every step the package declares ran

 @example
 ```ts
 const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin, });
 ```
 */
export async function runTheStepsDeclaredBeforeTheBundle({
  run,
  plugin,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
},): Promise<string> {
  /**
   What the package declares, or why it could not be read.
   */
  const declared: DeclaredSteps = await stepsDeclaredBeforeTheBundle({
    plugin,
  },);
  if ('problem' in declared) {
    return declared.problem;
  }
  for (const step of declared.steps) {
    /* oxlint-disable eslint/no-await-in-loop -- one step, then the next, in the order the package declared them: a later step reads what an earlier one wrote, so a promise per step would run them at once; see doc/lint/sequential-awaits.md */
    /**
     Why that step did not end at 0, which is empty when it did.
     */
    const reason = await runOneDeclaredStep({
      run,
      plugin,
      step,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (reason.length > 0) {
      return reason;
    }
  }
  return '';
}

//endregion Running what a package declares
