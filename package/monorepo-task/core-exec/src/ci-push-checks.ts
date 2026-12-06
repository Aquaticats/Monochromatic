#!/usr/bin/env node
/**
 The push-checks selection: for one run of the push-checks workflow, which checks it needs, where each check's range
 starts, and what each record step must do.

 The workflow runs this right after checkout, with the runner's own Node and no dependency installed, so every module it
 loads imports `node:` builtins only and the checked-in TypeScript is the artifact that ships. It reads three things:
 GitHub's own event variables, the checkout's history, and the Actions API through `gh api` with `actions: read`.

 The contract this program keeps, and what a workflow step does with its answers, is written in the README of
 `package/monorepo-task/core-exec`.

 Usage:

 ```sh
 # decide for this run and append the answers to $GITHUB_OUTPUT
 node package/monorepo-task/core-exec/src/ci-push-checks.ts

 # print the record step each check is recorded by, for the workflow's own step names
 node package/monorepo-task/core-exec/src/ci-push-checks.ts --print-record-steps
 ```

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  decideRun,
  recordStepLines,
  runProgram,
} from './ci-push-checks-run.ts';

try {
  console.log(process.argv
    .includes('--print-record-steps',)
    ? recordStepLines()
      .join('\n',)
    : await decideRun({ runner: runProgram, },),);
}
catch (error) {
  /**
   What the refusal says, which a runner reads as an error annotation on the step.
   */
  const message = error instanceof SelectionError
    ? error.message
    : `the plan failed: ${String(error,)}`;
  console.error(`::error::${message}`,);
  process.exitCode = 1;
}
