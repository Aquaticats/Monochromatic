#!/usr/bin/env node

/**
 The Oxlint package check of `.github/workflows/push-checks.yml`: the packages whose TypeScript files the check's range
 changed, each linted with its own `lint:oxlint` task.

 The selection and the task runs are `ci-push-checks-oxlint-packages.ts` beside this file; this entry reads the plan's
 `SINCE` value, which the workflow gives the step as an environment variable, and turns the check's status into the
 step's. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 SINCE=whole-tree node package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts
 ```
 */

import { oxlintChangedPackages, } from './ci-push-checks-oxlint-packages.ts';
import { WHOLE_TREE_START } from './ci-push-checks-types.ts';
import { runProgram, runStep, StepExitError } from './github-actions-step-support.ts';

/**
 Runs the Oxlint package check for this step.

 @throws {@link StepExitError} With status 1 when a package failed or a known-red package became clean

 @example
 ```ts
 await runOxlintCheck();
 ```
 */
async function runOxlintCheck(): Promise<void> {
  /**
   The plan's own range value for this check, which it always writes.
   */
  const since = process.env['SINCE'] ?? WHOLE_TREE_START;
  /**
   The status the check ended with.
   */
  const status = await oxlintChangedPackages({
    since,
    cwd: process.cwd(),
    prepare: async function buildOxlintConfig({ cwd, },): Promise<void> {
      const outcome = await runProgram({
        file: 'task-run',
        args: ['//package/config/oxlint:build:js:node',],
        cwd,
      },);
      if (outcome.status !== 0) {
        throw new Error(`building the Oxlint config ended with status ${String(outcome.status,)}`,);
      }
    },
  },);
  if (status !== 0) throw new StepExitError(status,);
}

await runStep(runOxlintCheck,);
