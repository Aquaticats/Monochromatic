/**
 Which machine a Rust check of the push checks takes: a Namespace machine when that saves the people who wait enough
 time, and a GitHub machine otherwise.

 A Namespace machine has more processors and keeps what the last run built, and its minutes come out of a monthly plan. A
 small selection gains little there. The plan writes the choice into the check's matrix leg, which both the job's machine
 and its last step read.

 A check takes one Namespace machine for all its packages until its time expected there passes ten minutes, and two
 machines above that, so the crates are cut over two cache volumes. Namespace keeps the cache volume only of a job that
 ends green (measured on 2026-12-26 in run 51950381251): with one machine or two, each leg keeps its job green there also
 with a red crate, so the volume survives. Each leg publishes the check's own outcome under a name with its shard number,
 and the status job asks for every leg the plan's matrix names, failing a leg that wrote none. GitHub evaluates output
 names without a matrix value, so the workflow lists the names for every shard up to RUST_JOB_OUTCOME_SHARDS and each
 leg's value names it through an expression.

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
 The time a check is expected to take on one Namespace machine before a second machine pays: ten minutes.
 */
export const SECOND_MACHINE_MILLISECONDS: number = 600_000;

/**
 The most shards a Rust job's output names cover. GitHub accepts only static output names, so the workflow writes one
 output name for each shard up to this count and each leg fills its own through its expression. The full tree asked for
 11 Rust tests shards and 5 Rust lint shards from the measured lists on 2026-12-27.
 */
export const RUST_JOB_OUTCOME_SHARDS: number = 32;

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

/**
 How many Namespace machines a check takes, from the time it is expected to take there and how many crates it has.

 Zero means the check stays on GitHub's machines. One or two means a Namespace machine each, never more than there are
 crates, because a crate cannot be cut over two machines.

 @param estimatedMilliseconds - what the selected packages take on GitHub's machines, summed

 @param timesFaster - how many times faster one Namespace machine does the same work

 @param runnerName - the name of the runner the plan runs on

 @param packageCount - how many crates the check runs, so no machine is left without one

 @returns zero, one or two Namespace machines

 @example
 ```ts
 namespaceMachineCountOf({ estimatedMilliseconds: 3_600_000, timesFaster: 4, runnerName: 'nsc-runner-1', packageCount: 20 }); // 2
 ```
 */
export function namespaceMachineCountOf({
  estimatedMilliseconds,
  timesFaster,
  runnerName,
  packageCount = Number.POSITIVE_INFINITY,
}: {
  readonly estimatedMilliseconds: number;
  readonly timesFaster: number;
  readonly runnerName: string;
  readonly packageCount?: number;
},): number {
  if (!takesNamespaceMachine({
    estimatedMilliseconds,
    timesFaster,
    runnerName,
  },)) return 0;
  /**
   What one Namespace machine is expected to take.
   */
  const expectedMilliseconds = estimatedMilliseconds / timesFaster;
  /**
   How many machines the expected time calls for.
   */
  const wanted = expectedMilliseconds > SECOND_MACHINE_MILLISECONDS ? 2 : 1;
  return Math.min(
    wanted,
    packageCount,
  );
}
