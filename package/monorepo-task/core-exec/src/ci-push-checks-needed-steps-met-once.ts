/**
 Meets each step the crates of one shard need once, whichever crate asks for it first.

 Imports only sibling modules that import `node:` builtins, because the job runs with the runner's own Node.

 @module
 */

import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  OutputWriter,
  PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';

/**
 Meets one step a crate's tests need, such as another package's build.
 */
export type NeededStepRunner = (request: {
  readonly step: NeededStep;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: OutputWriter;
},) => Promise<PackageTestRun>;

/**
 A runner that meets each step once and answers a later request for it with what meeting it left.

 @param runNeeded - meets one step

 @returns the runner to hand to every crate of the shard

 @example
 ```ts
 const runOnce = neededStepsMetOnce(runNeededStep);
 await runOnce({ step: { kind: 'task', target: '//package/a/core:build' }, cwd: process.cwd() });
 ```
 */
export function neededStepsMetOnce(runNeeded: NeededStepRunner,): NeededStepRunner {
  /**
   What each step already asked for leaves, by its kind and target.
   */
  const met = new Map<string, Promise<PackageTestRun>>();
  return function runOnce(request,): Promise<PackageTestRun> {
    /**
     The step's kind and target, which name it.
     */
    const {
      kind,
      target,
    } = request.step;
    /**
     What names the step.
     */
    const key = `${kind}:${target}`;
    /**
     The run an earlier crate asked for.
     */
    const held = met.get(key,);
    if (held !== undefined) return held;
    /**
     This step's own run.
     */
    const run = runNeeded(request,);
    met.set(
      key,
      run,
    );
    return run;
  };
}
