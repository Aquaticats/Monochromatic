/**
 Finds every cached task whose `files` lists leave out a generated file the task does not make. Its key then holds nothing
 of that file, so the answer can come from another version of it. Test support of the suite beside it.

 @module
 */

import { posix, } from 'node:path';

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import {
  doesNothing,
  listHolds,
} from './what-a-step-writes-fixture.ts';
import {
  listsOf,
  stepsWriting,
  type Checkout,
} from './what-each-pants-target-writes-and-runs-fixture.ts';

//region A list that leaves a built folder out

/**
 Globs a task declares it reads: its invalidation sources and its own lists.

 @param task - task

 @param targets - every target

 @returns repository-relative globs
 */
function declaredReadsOf({
  task,
  targets,
}: {
  readonly task: PantsTarget;
  readonly targets: ReadonlyMap<string, PantsTarget>;
},): readonly string[] {
  return [
    ...task.invalidation,
    ...listsOf({
      task,
      targets,
    },)
      .flatMap(function sources(list,) {
        return list.sources;
      },),
  ];
}

/**
 Whether some glob of a set takes in everything another glob names.

 @param glob - glob to take in

 @param declared - the set

 @returns whether it is taken in
 */
function isTakenIn({
  glob,
  declared,
}: {
  readonly glob: string;
  readonly declared: readonly string[];
},): boolean {
  return declared.some(function takesIn(other,) {
    return (other === glob)
      || (other.endsWith('/**',) && glob.startsWith(other.slice(
        0,
        -'**'.length,
      ),))
      || (other.endsWith('/**/*',) && glob.startsWith(other.slice(
        0,
        -'**/*'.length,
      ),))
      || posix.matchesGlob(
        glob,
        other,
      );
  },);
}

/**
 Every place a `files` list other than a package's `sources` leaves a built file out of a task's key without the task
 rebuilding it safely.

 @param checkout - the checkout

 @returns one sentence for each

 @example
 ```ts
 leftOutWithoutARebuild(checkout,);
 ```
 */
export function leftOutWithoutARebuild(checkout: Checkout,): readonly string[] {
  /**
   Every glob any step writes.
   */
  const everyWritten = [...new Set([...checkout.written
    .values(),].flat(),),];
  return [...checkout.run
    .keys(),].flatMap(function findingsOf(address,) {
    /**
     The task read.
     */
      const task = checkout.targets
        .get(address,);
    // The cached answer of a step that does nothing is nothing, whatever its key holds.
    // A task answered anew in every run needs no key, and a sandbox holds nothing its lists leave out.
      if ((task === undefined) || (task.cacheScope !== 'success')
        || (task.environment !== 'workspace')
        || doesNothing(task,)) return [];
      return listsOf({
        task,
        targets: checkout.targets,
      },)
        .filter(function isVariant(list,) {
      // A package's `sources` leaves its built and generated files out for every task, as the files they are.
          return (list.name !== 'sources') && (list.leftOut
            .length
            > 0);
        },)
        .flatMap(function findingsOfList(list,) {
          return everyWritten.filter(function isLeftOut(written,) {
            return listHolds({
              list: {
                ...list,
                leftOut: [],
              },
              written,
            },) && (!listHolds({
              list,
              written,
            },));
          },)
            .flatMap(function findingsOfWritten(written,) {
            /**
             The steps of this task that rebuild what the list leaves out.
             */
              const steps = stepsWriting({
                task,
                written,
                checkout,
              },);
            /**
             What the finding starts with.
             */
              const said = `${address} lists ${list.address}, which leaves ${written} out`;
              if (steps.length === 0) return [`${said}, and runs no step that writes it`,];
              return steps.flatMap(function findingsOfStep(step,) {
                if (step.cacheScope !== 'session') {
                  return [`${said}, and ${step.address} can be answered from the cache without writing it`,];
                }
              /**
               What the step reads that the task's own key does not.
               */
                const missing = declaredReadsOf({
                  task: step,
                  targets: checkout.targets,
                },)
                  .filter(function isMissing(glob,) {
                    return !isTakenIn({
                      glob,
                      declared: declaredReadsOf({
                        task,
                        targets: checkout.targets,
                      },),
                    },);
                  },);
                return missing.length === 0
                  ? []
                  : [`${said}, and does not declare what ${step.address} reads: ${missing.join(', ',)}`,];
              },);
            },);
        },);
    },);
}

//endregion A list that leaves a built folder out
