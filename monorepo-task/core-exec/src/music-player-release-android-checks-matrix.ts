#!/usr/bin/env node

/**
 The "Divide the Android host checks over runners" step of `.github/workflows/music-player-release.yml`: writes the legs
 of its `android-checks` job as the output `matrix`, each with its shard and the tools its tasks need, as the push checks
 divide the same checks when nothing else runs in that job.

 Reads `GITHUB_OUTPUT`. Imports only `node:` modules and sibling files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-android-checks-matrix.ts
 ```
 */

import { androidAppShardMatrixOf, } from './ci-push-checks-android-app-shards.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function divideAndroidChecks(): Promise<void> {
  /**
   The legs as one JSON line.
   */
  const matrix = androidAppShardMatrixOf({
    runs: true,
    linterKotlinRuns: false,
  },);
  say(`The Android host checks run on: ${matrix}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `matrix=${matrix}\n`,
  },);
},);
