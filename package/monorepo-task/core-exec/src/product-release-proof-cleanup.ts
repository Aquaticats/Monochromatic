#!/usr/bin/env node

/**
 The last step of a release's proof job, run however the job ended: removes the branch the job made to start the push
 checks on, when it made one, and ends that run first when the release was cancelled.

 Reads `RELEASED_PRODUCT`, `RELEASE_COMMIT`, `GITHUB_REPOSITORY`, `GITHUB_RUN_ID`, `GITHUB_RUN_ATTEMPT` and
 `JOB_STATUS`.

 @example
 ```bash
 RELEASED_PRODUCT=ide RELEASE_COMMIT="$(git rev-parse HEAD)" GITHUB_REPOSITORY=owner/name GITHUB_RUN_ID=1 \
   GITHUB_RUN_ATTEMPT=1 JOB_STATUS=success node package/monorepo-task/core-exec/src/product-release-proof-cleanup.ts
 ```
 */

import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import { releasedProductNamed, } from './product-release-proof-products.data.ts';
import {
  proofRefOf,
  removeProofRef,
} from './product-release-proof-start.ts';

await runStep(async function removeBranch(): Promise<void> {
  /**
   What is released.
   */
  const product = releasedProductNamed(requiredEnvironment('RELEASED_PRODUCT',),);
  /**
   The branch this attempt may have made.
   */
  const ref = proofRefOf({
    productId: product.id,
    runId: requiredEnvironment('GITHUB_RUN_ID',),
    attempt: requiredEnvironment('GITHUB_RUN_ATTEMPT',),
  },);
  await removeProofRef({
    runner: runProgram,
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    ref,
    commit: requiredEnvironment('RELEASE_COMMIT',),
    cancel: process.env
      .JOB_STATUS
      === 'cancelled',
    attempts: READ_ATTEMPTS,
  },);
  say(`The branch ${ref} is gone.`,);
},);
