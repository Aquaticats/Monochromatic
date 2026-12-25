/**
 The three ways a task's `files` lists and its build steps can disagree. Test support of the suite beside it.

 A list beside a step that writes what it holds can end the task while it is being built. A list that leaves a built
 folder out keeps the task's cached answer honest only while the task rebuilds that folder in every run and its key holds
 whatever the rebuild reads. A task that neither lists nor rebuilds a built folder of its own package can be answered
 from the cache of another build.

 @module
 */

import { posix, } from 'node:path';

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import {
  doesNothing,
  listHolds,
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
 */
function listsOf({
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
 */
function stepsWriting({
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

//region A list beside the step that writes it

/**
 One task that lists a file while a step it runs writes it.
 */
export type ListedWhileWritten = {
  readonly task: string;
  readonly step: string;
  readonly list: string;
  readonly written: string;
};

/**
 Every task that names a `files` list holding what one of its build steps writes.

 @param checkout - the checkout

 @returns one finding for each task, step, list and written glob

 @example
 ```ts
 listedWhileWritten(checkout,); // [] when no task lists what a step of its writes
 ```
 */
export function listedWhileWritten(checkout: Checkout,): readonly ListedWhileWritten[] {
  return [...checkout.run
    .keys(),].flatMap(function findingsOf(address,) {
    /**
     The task read.
     */
      const task = checkout.targets
        .get(address,);
      if (task === undefined) return [];
    /**
     The lists it names.
     */
      const lists = listsOf({
        task,
        targets: checkout.targets,
      },);
      if (lists.length === 0) return [];
      return (checkout.run
        .get(address,)
        ?? []).flatMap(function findingsOfStep(step,) {
          if (step.address === address) return [];
          return (checkout.written
            .get(step.address,)
            ?? []).flatMap(function findingsOfWritten(written,) {
              return lists.filter(function holds(list,) {
                return listHolds({
                  list,
                  written,
                },);
              },)
                .map(function finding(list,): ListedWhileWritten {
                  return {
                    task: address,
                    step: step.address,
                    list: list.address,
                    written,
                  };
                },);
            },);
        },);
    },);
}

//endregion A list beside the step that writes it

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
