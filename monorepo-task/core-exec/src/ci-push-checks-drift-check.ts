#!/usr/bin/env node

/**
 The drift checks of `.github/workflows/push-checks.yml`: one step each, and the sentence that repairs what it finds.

 The checks, their commands and their remedies are `ci-push-checks-drift-check-logic.ts` beside this file; this entry reads
 the workflow's `DRIFT_CHECK` and turns the failing command's status into the step's. Imports only `node:` modules and
 sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 DRIFT_CHECK=committed-file-outputs node package/monorepo-task/core-exec/src/ci-push-checks-drift-check.ts
 ```
 */

import {
  checkNamed,
  type DriftCommand,
  runDriftCheck,
} from './ci-push-checks-drift-check-logic.ts';
import {
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs one drift check's command, sharing its own output with the step.

 @param command - the program, its arguments and the checkout

 @param cwd - the checkout

 @returns the program's own status

 @example
 ```ts
 const status = await runCommand({ file: 'git', args: ['status'], }, process.cwd());
 ```
 */
async function runCommand({
  command,
  cwd,
}: {
  readonly command: DriftCommand;
  readonly cwd: string;
},): Promise<number> {
  /**
   What the command left; its own output is the step's.
   */
  const outcome = await runProgram({
    file: command.file,
    args: command.args,
    cwd,
  },);
  return outcome.status;
}

/**
 Runs this step's drift check.

 @throws {@link StepExitError} With the failing command's own status

 @example
 ```ts
 await runDriftStep();
 ```
 */
async function runDriftStep(): Promise<void> {
  /**
   The check the workflow named.
   */
  const check = checkNamed({ name: requiredEnvironment('DRIFT_CHECK',), },);
  /**
   The checkout the check runs in.
   */
  const cwd = process.cwd();
  /**
   The status the check ended with.
   */
  const status = await runDriftCheck({
    check,
    cwd,
    run: async function runOne(command: DriftCommand,): Promise<number> {
      return await runCommand({
        command,
        cwd,
      },);
    },
  },);
  if (status !== 0) {
    sayOnStandardError(`::error::${check.remedy}`,);
    throw new StepExitError(status,);
  }
  say(`${check.title} agrees with what its tool renders`,);
}

await runStep(runDriftStep,);
