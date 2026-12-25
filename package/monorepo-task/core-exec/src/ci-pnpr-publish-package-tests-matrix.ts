#!/usr/bin/env node

/**
 The step of `.github/workflows/pnpr-publish.yml` that sizes the test job's matrix from the planned packages, as the push
 checks size theirs, and writes it as the step's `matrix` output.

 @example
 ```bash
 PACKAGES='package/or-throw/core' GITHUB_OUTPUT=/tmp/output node package/monorepo-task/core-exec/src/ci-pnpr-publish-package-tests-matrix.ts
 ```
 */

import { packageTestsShardMatrixOf, } from './ci-push-checks-package-tests-shards.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Writes the matrix of the planned packages.

 @example
 ```ts
 await writeShardMatrix();
 ```
 */
async function writeShardMatrix(): Promise<void> {
  /**
   The matrix's legs as one JSON line.
   */
  const matrix = packageTestsShardMatrixOf({ packages: requiredEnvironment('PACKAGES',), },);
  say(`matrix=${matrix}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `matrix=${matrix}\n`,
  },);
}

await runStep(writeShardMatrix,);
