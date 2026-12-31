#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that builds the closure rule's two tools when none are stored for this
 Rust version and rule, so that they can be stored before a package is checked.

 The folder they are built into also takes what the checked packages compile. Stored after the check it held 393 MB on
 2026-12-31, and 49 MB when nothing but the tools was in it.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-closure-tools-build.ts
 ```
 */

import { closureBuildEnvironmentOf, } from './ci-push-checks-closure-build-folder.ts';
import { warmedEnvironment, } from './ci-push-checks-closure-warmed-environment.ts';
import {
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function buildClosureTools(): Promise<void> {
  say('::notice::No stored tools of the closure rule fit this Rust version and rule, so this job builds them.',);
  /**
   The runner's temporary folder, below which the check builds.
   */
  const { RUNNER_TEMP, } = process.env;
  await warmedEnvironment({
    cwd: process.cwd(),
    build: closureBuildEnvironmentOf({ runnerTemp: RUNNER_TEMP ?? '', },),
  },);
},);
