/**
 How many Namespace machines a check takes once the plan has sent it there, and the constants of that rule.

 A Namespace machine has more processors and keeps what the last run built, and its minutes come out of a monthly plan. A
 check takes one Namespace machine for all its packages until its time expected there passes ten minutes, and two
 machines above that, so the crates are cut over two cache volumes. Namespace keeps the cache volume only of a job that
 ends green (measured on 2026-12-26 in run 51950381251): with one machine or two, each leg keeps its job green there also
 with a red crate, so the volume survives. Only a leg on a Namespace machine hides its red from the job, so each of the
 two Rust jobs publishes an outcome for each of at most MOST_NAMESPACE_LEGS Namespace legs, under a name with its shard
 number; the status job asks for every Namespace leg the plan's matrix names, failing one that wrote none. A leg on a
 GitHub machine that is red turns the job red, and the job's conclusion answers for all of those legs together.

 Imports only sibling modules that import `node:` builtins, because the check chooser runs with the runner's own Node.

 @module
 */

/**
 The time a Namespace machine has to save the whole run before a check takes one: the twelve minutes the owner named on
 2026-12-26 (doc/decision/ci-provider.md).
 */
export const SAVING_THAT_PAYS_MILLISECONDS: number = 720_000;

/**
 The time a check is expected to take on one Namespace machine before a second machine pays: ten minutes.
 */
export const SECOND_MACHINE_MILLISECONDS: number = 600_000;

/**
 The greatest number of Namespace legs a Rust job can have, and so of Namespace legs the workflow publishes an outcome
 for. The plan cuts its crates over at most this many Namespace machines.
 */
export const MOST_NAMESPACE_LEGS: number = 2;

/**
 How many Namespace machines a check takes, from the time it is expected to take there and how many crates it has.

 Zero means the check stays on GitHub's machines. One or two means a Namespace machine each, never more than there are
 crates, because a crate cannot be cut over two machines.

 @param estimatedMilliseconds - what the selected packages take on GitHub's machines, summed

 @param timesFaster - how many times faster one Namespace machine does the same work

 @param takesNamespaceMachine - whether the check chooser chose a Namespace machine for the check

 @param packageCount - how many crates the check runs, so no machine is left without one

 @returns zero, one or two Namespace machines

 @example
 ```ts
 namespaceMachineCountOf({ estimatedMilliseconds: 3_600_000, timesFaster: 4, takesNamespaceMachine: true, packageCount: 20 }); // 2
 ```
 */
export function namespaceMachineCountOf({
  estimatedMilliseconds,
  timesFaster,
  takesNamespaceMachine = true,
  packageCount = Number.POSITIVE_INFINITY,
}: {
  readonly estimatedMilliseconds: number;
  readonly timesFaster: number;
  readonly takesNamespaceMachine?: boolean;
  readonly packageCount?: number;
},): number {
  if (!takesNamespaceMachine) return 0;
  /**
   What one Namespace machine is expected to take.
   */
  const expectedMilliseconds = estimatedMilliseconds / timesFaster;
  /**
   How many machines the expected time calls for.
   */
  const wanted = expectedMilliseconds > SECOND_MACHINE_MILLISECONDS ? MOST_NAMESPACE_LEGS : 1;
  return Math.min(
    wanted,
    packageCount,
  );
}
