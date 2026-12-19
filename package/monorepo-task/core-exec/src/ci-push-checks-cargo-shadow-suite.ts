#!/usr/bin/env node

/**
 The `cargo-shadow-suite` check of `.github/workflows/push-checks.yml`: it runs the `cargo-shadow` Rust test suite
 through Pants, whose `test:push-check` task reports success after printing every test a host without a delegated
 control group left out and its reason, because Pants maps any nonzero task status to its own failure status.

 Imports only `node:` modules and sibling files that do, because the heavy Linux job starts this step with the runner's
 Node before any workspace dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-suite.ts
 ```
 */

import {
  acceptedCargoShadowSuiteStatus,
  CARGO_SHADOW_SUITE_TASK,
  CARGO_SHADOW_TESTS_LEFT_OUT_LINE,
  CARGO_SHADOW_TESTS_LEFT_OUT_STATUS,
  runCargoShadowSuite,
} from './ci-push-checks-cargo-shadow-suite-logic.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import {
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs the cargo-shadow suite for this step.

 @throws {@link StepExitError} With the status the suite ended with when it failed
 */
async function runCargoShadowSuiteStep(): Promise<void> {
  /**
   What the Pants target gave.
   */
  const outcome = await runCargoShadowSuite({
    runProgram,
    request: {
      file: PANTS_PROGRAM,
      args: pantsExportCodegenArgsOf({ task: CARGO_SHADOW_SUITE_TASK, },),
      cwd: process.cwd(),
    },
  },);
  if (!acceptedCargoShadowSuiteStatus({ status: outcome.status, },)) {
    throw new StepExitError(outcome.status,);
  }
  if (outcome.status === CARGO_SHADOW_TESTS_LEFT_OUT_STATUS) {
    say(CARGO_SHADOW_TESTS_LEFT_OUT_LINE,);
  }
}

await runStep(runCargoShadowSuiteStep,);
