#!/usr/bin/env node

/**
 The test step of `.github/workflows/pnpr-publish.yml`: this matrix leg's part of the planned packages, built, type
 checked and tested as the push checks do it, then packed for the publish job.

 The work is `ci-pnpr-publish-package-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, the leg's
 `SHARD`, the folder `TESTED_DIRECTORY` its tarballs and results go to, and `START_LIMIT_MINUTES`. A held-back package
 ends the step with status 1, after the results of every package are written.

 @example
 ```bash
 PACKAGES='package/or-throw/core' TESTED_DIRECTORY=/tmp/tested node package/monorepo-task/core-exec/src/ci-pnpr-publish-package-tests.ts
 ```
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  publishTestSummaryOf,
  testAndPackPackages,
} from './ci-pnpr-publish-package-tests-run.ts';
import { packageTestsShardFoldersOf, } from './ci-push-checks-package-tests-shards.ts';
import { startDeadlineOf, } from './ci-push-checks-per-package-step.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Tests and packs this leg's packages and writes what it found.

 @throws {@link StepExitError} With status 1 when a package is held back

 @example
 ```ts
 await runPublishTestsStep();
 ```
 */
async function runPublishTestsStep(): Promise<void> {
  /**
   The moment the step started.
   */
  const startedAt = Date.now();
  /**
   The shard this matrix leg tests.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This leg's packages.
   */
  const folders = packageTestsShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The plan starts this job only for packages to publish and never more legs than packages, so an empty leg means the
  // list was lost on the way.
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no package for this shard, so nothing would be tested; the plan job writes the list',
      status: 1,
    },);
  }
  /**
   Where the tarballs and the results go.
   */
  const outputDirectory = requiredEnvironment('TESTED_DIRECTORY',);
  await mkdir(
    outputDirectory,
    { recursive: true, },
  );
  say(`Testing and packing ${String(folders.length,)} package(s): ${folders.join(' ',)}`,);
  /**
   What was found of each.
   */
  const results = await testAndPackPackages({
    folders,
    cwd: process.cwd(),
    outputDirectory,
    deadline: startDeadlineOf(startedAt,),
  },);
  await writeFile(
    join(
      outputDirectory,
      `results-${String(shard.index,)}.json`,
    ),
    `${JSON.stringify(results,)}\n`,
  );
  for (const line of publishTestSummaryOf(results,))
    say(line,);
  if (results.some(function isRed(result,) {
    return result.verdict === 'red';
  },))
    throw new StepExitError(1,);
}

await runStep(runPublishTestsStep,);
