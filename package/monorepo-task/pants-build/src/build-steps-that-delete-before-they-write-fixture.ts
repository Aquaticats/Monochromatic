/**
 Which build steps of the committed `BUILD` files take their output away before they write it again.

 While such a step runs, everything it removed is gone for whoever lists or loads it: another task, another checkout
 step, a program that is starting.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import { isBuildStepName, } from './what-a-step-writes-fixture.ts';

/**
 One step that deletes first, and how.
 */
export type DeletesFirst = {
  readonly step: string;
  readonly how: string;
};

/**
 Whether a target is a step of a build, not one a person runs to clean up.

 @param target - target

 @returns whether it is
 */
function isStepOfABuild(target: PantsTarget,): boolean {
  return (target.kind === 'adhoc_tool')
    && (target.environment === 'workspace')
    && isBuildStepName(target.name,)
    && (!target.name
      .endsWith('clean',));
}

/**
 How one step deletes before it writes, or nothing when it does not.

 A Rolldown configuration that takes the shared configuration puts its files in place by renaming them, whatever its
 `cleanDir` says, so only a configuration of its own can empty a folder.

 @param target - step

 @param root - checkout's folder

 @returns one sentence part, or none
 */
async function deletionsOf({
  target,
  root,
}: {
  readonly target: PantsTarget;
  readonly root: string;
},): Promise<readonly string[]> {
  if (target.runnable === '//:rm') return [`runs rm ${target.args
    .join(' ',)}`,];
  if (target.block
    .includes('for (const path of [',)
    && target.block
      .includes('rmSync(path',)) return ['removes the folders its script lists',];
  /**
   Configuration a Rolldown build reads, when the step is one.
   */
  const config = target.args[target.args
    .indexOf('--config',)
    + 1] ?? '';
  if ((target.runnable !== '//:rolldown') || (!target.args
    .includes('--config',))) return [];
  /**
   The configuration's text.
   */
  const text = await readFile(
    join(
      root,
      posix.join(
        target.folder,
        config,
      ),
    ),
    'utf8',
  );
  return (text.includes('cleanDir: true',) && (!text.includes('@monochromatic-dev/config-rolldown/',)))
    ? [`builds with ${config}, which sets cleanDir: true and so empties its folder first`,]
    : [];
}

/**
 Every step of a build that deletes before it writes.

 @param targets - every target of a checkout

 @param root - checkout's folder

 @returns the steps with how each deletes

 @example
 ```ts
 const found = await stepsThatDeleteFirst({ targets: await targetsOfCheckout(root,), root, },);
 ```
 */
export async function stepsThatDeleteFirst({
  targets,
  root,
}: {
  readonly targets: ReadonlyMap<string, PantsTarget>;
  readonly root: string;
},): Promise<readonly DeletesFirst[]> {
  /**
   Each step's findings.
   */
  const found = await Promise.all([...targets.values(),].filter(isStepOfABuild,)
    .map(async function findingsOf(target: PantsTarget,): Promise<readonly DeletesFirst[]> {
      /**
       Ways this step deletes.
       */
      const ways = await deletionsOf({
        target,
        root,
      },);
      return ways.map(function named(how: string,): DeletesFirst {
        return {
          step: target.address,
          how,
        };
      },);
    },),);
  return found.flat();
}
