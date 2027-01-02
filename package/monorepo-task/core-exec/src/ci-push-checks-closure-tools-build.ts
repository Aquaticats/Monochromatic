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
import { once, } from 'node:events';
import { dirname, } from 'node:path';

import { closureBuildEnvironmentOf, } from './ci-push-checks-closure-build-folder.ts';
import { warmedEnvironment, } from './ci-push-checks-closure-warmed-environment.ts';
import {
  runStep,
  say,
} from './github-actions-step-support.ts';
import { WARM_MANIFEST_PATH, } from './lint-monochromatic-lint-warm.ts';

/**
 Lets the linter check the small package the driver is warmed with, so that the rule's library is built into the shared
 folder the workflow stores. When it cannot, each package's check builds the library itself, which only takes longer.

 @param environment - variables the warming settled on
 */
async function warmSharedLibrary(environment: NodeJS.ProcessEnv,): Promise<void> {
  /**
   The running linter.
   */
  const child = spawn(
    'monochromatic-lint',
    [dirname(WARM_MANIFEST_PATH,),],
    {
      env: environment,
      stdio: [
        'ignore',
        'ignore',
        'inherit',
      ],
    },
  );
  try {
    await once(
      child,
      'exit',
    );
    say(`The linter that builds the closure rule's library ended with ${String(child.exitCode ?? child.signalCode,)}.`,);
  }
  catch (error) {
    say(`::notice::The linter did not start, so the closure rule's library is not stored: ${String(error,)}`,);
  }
}

await runStep(async function buildClosureTools(): Promise<void> {
  say('::notice::No stored tools of the closure rule fit this Rust version and rule, so this job builds them.',);
  /**
   The runner's temporary folder, below which the check builds.
   */
  const { RUNNER_TEMP, } = process.env;
  /**
   Variables every Cargo of the check reads.
   */
  const environment = await warmedEnvironment({
    cwd: process.cwd(),
    build: closureBuildEnvironmentOf({ runnerTemp: RUNNER_TEMP ?? '', },),
  },);
  await warmSharedLibrary(environment,);
},);
