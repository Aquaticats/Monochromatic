/**
 The other ways a task's `files` lists and its build steps can disagree: both lose what makes a cached answer honest. A list
 that leaves a built folder out keeps it only while the task rebuilds that folder in every run and its key holds whatever
 the rebuild reads. A task that neither lists nor rebuilds a built folder of its own package can be answered from the cache
 of another build. Test support of the suite beside it.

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
      if ((task === undefined) || doesNothing(task,)) return [];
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

//region A built folder neither listed nor rebuilt

/**
 Every task that runs in the checkout, is answered from a cache shared between checkouts and does work, yet neither lists
 nor rebuilds a folder of its own package's `dist` that some step builds.

 @param checkout - the checkout

 @returns one sentence for each

 @example
 ```ts
 neitherListedNorRebuilt(checkout,);
 ```
 */
export function neitherListedNorRebuilt(checkout: Checkout,): readonly string[] {
  /**
   Built folders under each package's `dist`.
   */
  const built = Map.groupBy(
    [...new Set([...checkout.written
      .values(),].flat(),),].filter(function isBuilt(written,) {
      // A whole `dist` is what a step is taken to write when nothing says less, so it names no folder a task must hold.
        return written.includes('/dist/',) && (!written.endsWith('/dist/**',));
      },),
    function packageOf(written,) {
      return written.split('/',)
        .slice(
        0,
        'package/category/name'.split('/',)
          .length,
        )
        .join('/',);
    },
  );
  return [...checkout.run
    .keys(),].flatMap(function findingsOf(address,) {
    /**
     The task read.
     */
      const task = checkout.targets
        .get(address,);
      if ((task === undefined) || (task.cacheScope !== 'success')
        || (task.environment !== 'workspace')
        || doesNothing(task,)) return [];
    /**
     The lists it names.
     */
      const lists = listsOf({
        task,
        targets: checkout.targets,
      },);
      return (built.get(task.folder,) ?? []).filter(function isNeither(written,) {
        return (!lists.some(function holds(list,) {
          return listHolds({
            list,
            written,
          },);
        },)) && (stepsWriting({
          task,
          written,
          checkout,
        },)
          .length
          === 0);
      },)
        .map(function finding(written,) {
          return `${address} neither lists nor rebuilds ${written}`;
        },);
    },);
}

//endregion A built folder neither listed nor rebuilt
