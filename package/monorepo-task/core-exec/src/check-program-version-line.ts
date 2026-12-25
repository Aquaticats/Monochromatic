#!/usr/bin/env node

/**
 The "Smoke test the executable (--version)" step of a release build: the built program must print exactly the version
 line of the release. `--version` of the programs released this way exits before it opens a display or reads a home
 folder, so an empty environment is enough.

 Reads `PROGRAM` (its path) and `EXPECTED_VERSION_LINE`. Imports only `node:` modules and sibling files that do, so it
 runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/check-program-version-line.ts
 ```
 */

import {
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { versionLineOf, } from './program-version-line.ts';

await runStep(async function checkProgramVersionLine(): Promise<void> {
  /**
   The line the release's program must print.
   */
  const expected = requiredEnvironment('EXPECTED_VERSION_LINE',);
  /**
   The line it prints.
   */
  const printed = await versionLineOf(requiredEnvironment('PROGRAM',),);
  say(printed,);
  if (printed !== expected) {
    say(`::error::Expected '${expected}' from --version, got '${printed}'.`,);
    throw new StepExitError(1,);
  }
},);
