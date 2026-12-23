#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that prepares the Rust packages whose closure check needs more than
 Ubuntu packages.

 It reads the plan's `PACKAGES` list and the matrix's `SHARD` value from the environment and prepares the folders of
 this matrix leg alone, with the program a person can also run by hand (`prepare-rust-closure-packages.ts`). A folder
 that needs nothing is only named.

 @example
 ```bash
 PACKAGES='package/terminal/app' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-closure-prepare.ts
 ```
 */

import { closureShardFoldersOf, } from './ci-push-checks-closure-shards.ts';
import { parseOxlintShard, } from './ci-push-checks-oxlint-shards.ts';
import {
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { runPreparationProgram, } from './rust-closure-preparation.ts';

/**
 The environment variable holding the plan's package list.
 */
const PACKAGES_VARIABLE = 'PACKAGES';

/**
 The environment variable holding the matrix leg, `<index>/<total>`.
 */
const SHARD_VARIABLE = 'SHARD';

/**
 Runs the step.

 @throws {@link StepExitError} With the status of the first preparation that failed

 @example
 ```ts
 await runPrepareStep();
 ```
 */
async function runPrepareStep(): Promise<void> {
  /**
   The folders this matrix leg checks.
   */
  const folders = closureShardFoldersOf({
    packages: process.env[PACKAGES_VARIABLE] ?? '',
    shard: parseOxlintShard({ text: process.env[SHARD_VARIABLE] ?? '', },),
  },);
  if (folders.length === 0) {
    say('No Rust package to prepare',);
    return;
  }
  /**
   The status the preparation ended with.
   */
  const status = await runPreparationProgram({ folders, },);
  if (status !== 0) throw new StepExitError(status,);
}

await runStep(runPrepareStep,);
