/**
 Every target of a checkout with what its own process writes and what it runs, read once. Test support of the suite beside
 it.

 @module
 */

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import {
  runBy,
  writtenBy,
} from './what-a-step-writes-fixture.ts';

//region Shared reading

/**
 Every target with what its own process writes and what it runs, read once.
 */
export type Checkout = {
  readonly targets: ReadonlyMap<string, PantsTarget>;
  readonly written: ReadonlyMap<string, readonly string[]>;
  readonly run: ReadonlyMap<string, readonly PantsTarget[]>;
};

/**
 Read what every target writes and runs.

 @param targets - every target

 @param root - checkout's folder

 @returns the checkout's targets with both

 @example
 ```ts
 await checkoutOf({ targets: await targetsOfCheckout(process.cwd(),), root: process.cwd(), },);
 ```
 */
export async function checkoutOf({
  targets,
  root,
}: {
  readonly targets: ReadonlyMap<string, PantsTarget>;
  readonly root: string;
},): Promise<Checkout> {
  return {
    targets,
    written: new Map(
      await Promise.all([...targets.values(),].map(async function written(target,) {
        return [
          target.address,
          await writtenBy({
            target,
            targets,
            root,
          },),
        ] as const;
      },),),
    ),
    run: new Map([...targets.values(),].filter(function isTask(target,) {
      return target.kind !== 'files';
    },)
      .map(function run(target,) {
        return [
          target.address,
          runBy({
            address: target.address,
            targets,
          },),
        ] as const;
      },),),
  };
}

/**
 The `files` targets a task names itself.

 @param task - task

 @param targets - every target

 @returns its lists

 @example
 ```ts
 listsOf({ task, targets, },);
 ```
 */
export function listsOf({
  task,
  targets,
}: {
  readonly task: PantsTarget;
  readonly targets: ReadonlyMap<string, PantsTarget>;
},): readonly PantsTarget[] {
  return task.dependencies
    .flatMap(function filesTarget(address,) {
    /**
     The target the address names.
     */
      const target = targets.get(address,);
      return target?.kind === 'files' ? [target,] : [];
    },);
}

/**
 The steps a task runs before its own process that write one glob.

 @param task - task

 @param written - glob of {@link writtenBy}

 @param checkout - the checkout

 @returns those steps

 @example
 ```ts
 stepsWriting({ task, written: 'package/a/b/dist/final/node/**', checkout, },);
 ```
 */
export function stepsWriting({
  task,
  written,
  checkout,
}: {
  readonly task: PantsTarget;
  readonly written: string;
  readonly checkout: Checkout;
},): readonly PantsTarget[] {
  return (checkout.run
    .get(task.address,)
    ?? []).filter(function writes(step,) {
      return (step.address !== task.address) && (checkout.written
        .get(step.address,)
        ?? []).includes(written,);
    },);
}

//endregion Shared reading
