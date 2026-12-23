#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that turns the plan's selected Rust packages into the Ubuntu packages
 the job installs before the closure check runs.

 It reads the plan's `PACKAGES` list and the matrix's `SHARD` value from the environment and appends `libraries=<space-separated names>` to
 `GITHUB_OUTPUT`, so the install step reads the names through an environment variable and never through a shell
 expression.

 @example
 ```bash
 PACKAGES='package/music-player/desktop-app' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-closure-libraries.ts
 ```
 */

import { closureShardFoldersOf, } from './ci-push-checks-closure-shards.ts';
import {
  systemLibrariesFor,
} from './ci-push-checks-closure-system-libraries.ts';
import {
  type OxlintShard,
  parseOxlintShard,
} from './ci-push-checks-oxlint-shards.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The environment variable holding the plan's package list.
 */
const PACKAGES_VARIABLE = 'PACKAGES';

/**
 The environment variable holding the matrix leg, `<index>/<total>`.
 */
const SHARD_VARIABLE = 'SHARD';

/**
 The step's output variable the install step reads.
 */
const LIBRARIES_OUTPUT = 'libraries';

/**
 Writes the Ubuntu package names this matrix leg's packages need into `GITHUB_OUTPUT`.

 @param packages - the plan's space-separated package folders

 @param shard - the matrix leg

 @param output - the runner output file, or an empty string when unset

 @returns the names written, for the log

 @example
 ```ts
 await publishLibraries({ packages: 'package/music-player/desktop-app', shard: { index: 1, total: 1 }, output: '/dev/null' });
 ```
 */
async function publishLibraries({
  packages,
  shard,
  output,
}: {
  readonly packages: string;
  readonly shard: OxlintShard;
  readonly output: string;
},): Promise<readonly string[]> {
  /**
   The Ubuntu packages this leg's folders need.
   */
  const libraries = systemLibrariesFor({
    packages: closureShardFoldersOf({
      packages,
      shard,
    },),
  },);
  if (output !== '') {
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `${LIBRARIES_OUTPUT}=${libraries.join(' ',)}\n`,
    },);
  }
  return libraries;
}

/**
 Runs the step.

 @throws {@link StepExitError} With status 1 when `GITHUB_OUTPUT` is unset

 @example
 ```ts
 await runLibrariesStep();
 ```
 */
async function runLibrariesStep(): Promise<void> {
  /**
   The plan's package list.
   */
  const packages = process.env[PACKAGES_VARIABLE] ?? '';
  /**
   The runner output file, which workflow steps always set.
   */
  const output = process.env
    .GITHUB_OUTPUT
    ?? '';
  /**
   The Ubuntu packages the step published.
   */
  const libraries = await publishLibraries({
    packages,
    shard: parseOxlintShard({ text: process.env[SHARD_VARIABLE] ?? '', },),
    output,
  },);
  say(`The Rust packages of this job need ${libraries.length === 0 ? 'no extra Ubuntu package' : libraries.join(' ',)}`,);
}

await runStep(runLibrariesStep,);
