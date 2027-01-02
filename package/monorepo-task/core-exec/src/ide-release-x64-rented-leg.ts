#!/usr/bin/env node

/**
 The work one x64 leg of `.github/workflows/ide-release.yml` does on the machine `mvm` rents for it: the same steps the
 leg runs on GitHub, with the tools `mvm` prepared and `ci-rented-machine-leg.ts` cleaned of the second copies Ubuntu has.

 Reads `LEG` (`tests` or `build`) and `VERSION` for the build leg. Imports only `node:` and sibling files that need no
 installed package, because the step runs with a Node that has none.

 @example
 ```bash
 LEG='build' VERSION='0.2.0' node package/monorepo-task/core-exec/src/ide-release-x64-rented-leg.ts
 ```
 */

import {
  runBuildLeg,
} from './ide-release-x64-rented-build-leg.ts';
import {
  runTestsLeg,
} from './ide-release-x64-rented-tests-leg.ts';
import {
  initialEnvironment,
} from './ide-release-x64-rented-steps.ts';
import {
  failWith,
  requiredEnvironment,
  runStep,
} from './github-actions-step-support.ts';

await runStep(async function runTheRentedLeg(): Promise<void> {
  /**
   The leg the machine runs.
   */
  const leg = requiredEnvironment('LEG',);
  if (leg === 'tests') {
    await runTestsLeg(initialEnvironment(),);
    return;
  }
  if (leg === 'build') {
    await runBuildLeg(initialEnvironment(),);
    return;
  }
  failWith({
    message: `::error::LEG names ${leg}, and a rented x64 leg of the IDE release is tests or build.`,
    status: 1,
  },);
},);
