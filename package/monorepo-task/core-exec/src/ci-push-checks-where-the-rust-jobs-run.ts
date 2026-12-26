/**
 Which machine a Rust check of the push checks takes: a Namespace machine when that saves the people who wait enough
 time, and a GitHub machine otherwise.

 A Namespace machine has more processors and keeps what the last run built, and its minutes come out of a monthly plan. A
 small selection gains little there. The plan writes the choice into the check's matrix leg, which both the job's machine
 and its last step read.

 Such a check takes one machine for all its packages. Namespace keeps the cache volume only of a job that ends green
 (measured on 2026-12-26 in run 51950381251), so the job ends green there also with a red package, and the check's own
 answer turns the run's status red. With several legs one leg's answer would hide another's.

 Imports only sibling modules that import `node:` builtins, because the plan runs with the runner's own Node.

 @module
 */

import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';

/**
 The time a Namespace machine has to save a check before the check takes one: the twelve minutes the owner named on
 2026-12-26 (doc/decision/ci-provider.md).
 */
export const SAVING_THAT_PAYS_MILLISECONDS: number = 720_000;

/**
 Whether a check takes a Namespace machine.

 A plan that runs on a GitHub machine sends every check to GitHub too: that is the nightly run, a request from a fork, and
 every run while `PUSH_CHECKS_ON_GITHUB_MACHINES` is set.

 @param estimatedMilliseconds - what the selected packages take on GitHub's machines, summed

 @param timesFaster - how many times faster one Namespace machine does the same work

 @param runnerName - the name of the runner the plan runs on

 @returns whether it does

 @example
 ```ts
 takesNamespaceMachine({ estimatedMilliseconds: 3_600_000, timesFaster: 4, runnerName: 'nsc-runner-1' }); // true
 ```
 */
export function takesNamespaceMachine({
  estimatedMilliseconds,
  timesFaster,
  runnerName,
}: {
  readonly estimatedMilliseconds: number;
  readonly timesFaster: number;
  readonly runnerName: string;
},): boolean {
  if (!runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,)) return false;
  return (estimatedMilliseconds - (estimatedMilliseconds / timesFaster)) >= SAVING_THAT_PAYS_MILLISECONDS;
}
