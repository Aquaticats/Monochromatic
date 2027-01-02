#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that builds the closure rule's two tools when none are stored for this
 Rust version and rule, so that they can be stored before a package is checked.

 The driver is warmed by `cargo dylint --path`, and the linter then warms the rule's library in the shared closure cache
 (`~/.cache/monochromatic-lint/closure/<toolchain>/library-<hash>/`), which the workflow stores beside the driver the
 linter now loads with `--lib-path`. The old target folder stays stored too because the warm command still builds there.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-closure-tools-build.ts
 ```
 */

import { spawn, } from 'node:child_process';

import { closureBuildEnvironmentOf, } from './ci-push-checks-closure-build-folder.ts';
import { warmedEnvironment, } from './ci-push-checks-closure-warmed-environment.ts';
import {
  runStep,
  say,
} from './github-actions-step-support.ts';
import { WARM_MANIFEST_PATH, } from './lint-monochromatic-lint-warm.ts';

/**
 Runs the linter once over the warm package so its shared closure library is built into the cache the workflow stores.

 @param environment - the environment the warm step settled for the linter
 */
async function warmSharedLibrary(environment: NodeJS.ProcessEnv,): Promise<void> {
  return await new Promise(function run(function resolvePromise(resolve,) {
    const child = spawn(
      'monochromatic-lint',
      [WARM_MANIFEST_PATH,],
      {
        cwd: process.cwd(),
        env: environment,
        stdio: [
          'ignore',
          'ignore',
          'inherit',
        ],
      },
    );
    child.once(
      'error',
      function failed(error: Error,) {
        say(`::notice::The shared closure library warm could not start the linter: ${String(error,)}`,);
        resolve();
      },
    );
    child.once(
      'close',
      function ended(status: number | null,) {
        say(`Warmed the shared closure library: monochromatic-lint exited ${String(status,)}`,);
        resolve();
      },
    );
  },),);
}

await runStep(async function buildClosureTools(): Promise<void> {
  say('::notice::No stored tools of the closure rule fit this Rust version and rule, so this job builds them.',);
  /**
   The runner's temporary folder, below which the check builds.
   */
  const { RUNNER_TEMP, } = process.env;
  const environment = await warmedEnvironment({
    cwd: process.cwd(),
    build: closureBuildEnvironmentOf({ runnerTemp: RUNNER_TEMP ?? '', },),
  },);
  await warmSharedLibrary(environment,);
},);
