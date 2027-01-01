/**
 The start of every closure rule run: builds the rule's two tools where they are missing, and answers with the environment
 the linter and Cargo read after it.

 With the tools in place this takes about a second, so the check runs it whether the tools were fetched, built by the step
 before it or are still missing.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  CLOSURE_LIBRARY_PATH,
  isProgramFile,
  warmClosureDriver,
} from './lint-monochromatic-lint-warm.ts';
import {
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Warms the Dylint driver and returns the environment every child of the check reads.

 @param cwd - the checkout root

 @param build - the variables that name the folder the job builds into

 @returns the environment with the lock's toolchain and the rustup proxies first on `PATH`

 @example
 ```ts
 const environment = await warmedEnvironment({ cwd: process.cwd(), build: {} });
 ```
 */
export async function warmedEnvironment({
  cwd,
  build,
}: {
  readonly cwd: string;
  readonly build: Readonly<Record<string, string>>;
},): Promise<NodeJS.ProcessEnv> {
  /**
   The warm run's answer, with the environment the linter and Cargo must use.
   */
  const warm = await warmClosureDriver({
    cwd,
    baseEnvironment: {
      ...process.env,
      ...build,
    },
    holdsProgram: isProgramFile,
    library: CLOSURE_LIBRARY_PATH,
  },);
  if (!warm.proxiesPresent) {
    sayOnStandardError('::warning::No rustup proxy directory was found on PATH, so the closure rule may read the '
      + 'repository shadows and skip every package for a missing rustc-dev',);
  }
  if (warm.status !== 0) {
    sayOnStandardError(`::error::Warming the Dylint driver the closure rule loads ended with status ${String(warm.status,)}; no package could be checked`,);
    throw new StepExitError(1,);
  }
  return warm.environment;
}
