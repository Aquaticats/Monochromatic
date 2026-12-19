/**
 The status handling of the `cargo-shadow-suite` push check: it runs the package's own `test:push-check` task through
 Pants, which accepts the left-out ending of a degraded run only after printing every left-out test and its reason, and
 fails on every status but success.

 Imports only `node:` modules and sibling files that do, because the heavy Linux job starts this step with the runner's
 Node before any workspace dependency is installed.

 @module
 */

import type {
  ProgramRequest,
  ProgramResult,
} from './github-actions-step-support.ts';

/**
 The package task the check runs: the suite task that accepts the left-out ending and exits 0 when every test it ran
 passed, after printing every left-out test and its reason, and exits nonzero only for a failed test or its own error.
 */
export const CARGO_SHADOW_SUITE_TASK = '//package/cargo-shadow/cli:test:push-check';

/**
 The package test task's own left-out status, kept here as an accepted status in case a runner passes the task's status
 through instead of mapping every nonzero task status to its own failure.
 */
export const CARGO_SHADOW_TESTS_LEFT_OUT_STATUS = 69;

/**
 The outcome the step reports when the suite left tests out.
 */
export const CARGO_SHADOW_TESTS_LEFT_OUT_LINE =
  'cargo-shadow-suite: the suite left named tests out with their reasons; none of the tests that ran failed (status 69).';

/**
 What runs one program for this check.
 */
export type CargoShadowSuiteProgramRunner = (request: ProgramRequest,) => Promise<ProgramResult>;

/**
 Whether a task status is an accepted ending of the cargo-shadow suite.

 @param status - the exit status the Pants target ended with

 @returns whether the suite passed, either running every test or leaving some out with their reasons

 @example
 ```ts
 acceptedCargoShadowSuiteStatus({ status: 69 }); // true
 ```
 */
export function acceptedCargoShadowSuiteStatus({ status, }: { readonly status: number; },): boolean {
  return (status === 0) || (status === CARGO_SHADOW_TESTS_LEFT_OUT_STATUS);
}

/**
 Runs the cargo-shadow test suite through the injected runner.

 @param runProgram - the program runner the check calls

 @param request - the Pants request the check makes

 @returns the program's outcome, whose status {@link acceptedCargoShadowSuiteStatus} judges

 @example
 ```ts
 const outcome = await runCargoShadowSuite({ runProgram, request });
 ```
 */
export function runCargoShadowSuite({
  runProgram,
  request,
}: {
  readonly runProgram: CargoShadowSuiteProgramRunner;
  readonly request: ProgramRequest;
},): Promise<ProgramResult> {
  return runProgram(request,);
}
