/**
 The packages a push tries when a program that runs the package tests changed: one package for each way the tests run,
 with the least measured time, chosen from the commit under test.

 The ways are what `ci-push-checks-package-tests-one-package.ts` and the runner needs tell apart: a package's type check,
 unit tests, window test and other test tasks, whether it has no unit test task, and each kind of need the runner's needs
 code separates. A way with no package is reported so the test beside this module can turn red on it.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  allRunnerNeedWays,
  runnerNeedWayOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import {
  PACKAGE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-tested-package-runner-needs.data.ts';
import {
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';

//region Constants

/**
 The package that holds the programs running the tests, always tested when one of them changes.
 */
export const CORE_EXEC_PACKAGE_FOLDER = 'package/monorepo-task/core-exec';

/**
 The ways of running a package's checks that `ci-push-checks-package-tests-one-package.ts` tells apart: its type check,
 its unit tests, its window test and its other test tasks, and a package with no unit test task.
 */
const PACKAGE_TEST_RUN_WAYS: readonly {
  readonly way: string;
  readonly has: (target: PackageTestTarget,) => boolean
}[] = [
  {
    way: 'type-check',
    has: function hasTypeCheck(target: PackageTestTarget,): boolean {
      return target.typeCheckTask !== '';
    },
  },
  {
    way: 'unit-test',
    has: function hasUnitTest(target: PackageTestTarget,): boolean {
      return target.unitTestTask !== '';
    },
  },
  {
    way: 'window-test',
    has: function hasWindowTest(target: PackageTestTarget,): boolean {
      return (target.windowTestTask ?? '') !== '';
    },
  },
  {
    way: 'other-test-task',
    has: function hasOtherTestTask(target: PackageTestTarget,): boolean {
      return target.testTasks
        .length
        > 0;
    },
  },
  {
    way: 'no-unit-test',
    has: function hasNoUnitTest(target: PackageTestTarget,): boolean {
      return target.unitTestTask === '';
    },
  },
];

//endregion Constants

//region Choosing the sample

/**
 One package per way the tests run, and the ways no package of the commit fills.
 */
export type TestRunSample = {
  /**
   The chosen package folder by way.
   */
  readonly ways: ReadonlyMap<string, string>;
  /**
   Each way no tested package fills.
   */
  readonly missing: readonly string[];
  /**
   The chosen package folders, each once, ordered.
   */
  readonly sample: readonly string[];
};

/**
 The measured time of one package, or the default for a package no run measured.

 @param folder - the package folder

 @returns the measured milliseconds

 @example
 ```ts
 measuredMillisecondsOf('package/or-throw/core');
 ```
 */
function measuredMillisecondsOf(folder: string,): number {
  return TESTED_PACKAGE_MILLISECONDS.get(folder,)
    ?? DEFAULT_TESTED_PACKAGE_MILLISECONDS;
}

/**
 The packages to try for one commit: for each way the tests run, the tested package of that way with the least measured
 time, ties going to the earlier folder path.

 @param tested - the packages the check can test in the commit under test

 @param needs - what the packages need of the runner before their tests

 @param millisecondsOf - reads one package's measured time

 @returns the chosen package by way, the missing ways and the sample folders

 @example
 ```ts
 sampleTestRunWaysOf({ tested, needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function sampleTestRunWaysOf({
  tested,
  needs = PACKAGE_TEST_RUNNER_NEEDS,
  millisecondsOf = measuredMillisecondsOf,
}: {
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly millisecondsOf?: (folder: string,) => number;
},): TestRunSample {
  /**
   Every way a package can fill.
   */
  const allWays = [
    ...PACKAGE_TEST_RUN_WAYS.map(function nameOf(entry,): string {
      return entry.way;
    },),
    ...allRunnerNeedWays(),
  ];
  /**
   The needs of one package, each once.
   */
  const needsByFolder = new Map<string, readonly string[]>();
  for (const entry of needs) {
    needsByFolder.set(
      entry.folder,
      [
        ...needsByFolder.get(entry.folder,)
          ?? [],
        ...entry.needs,
      ],
    );
  }
  /**
   The chosen package of each way so far.
   */
  const chosen = new Map<string, {
    readonly folder: string;
    readonly milliseconds: number
  }>();
  for (const [folder, target,] of tested) {
    /**
     The ways this package fills.
     */
    const packageWays = new Set(PACKAGE_TEST_RUN_WAYS
      .filter(function fills(entry,): boolean {
        return entry.has(target,);
      },)
      .map(function nameOf(entry,): string {
        return entry.way;
      },),);
    for (const word of needsByFolder.get(folder,)
      ?? []) packageWays.add(runnerNeedWayOf(word,),);
    /**
     This package's measured time.
     */
    const milliseconds = millisecondsOf(folder,);
    for (const way of packageWays) {
      /**
       The package chosen for this way so far.
       */
      const held = chosen.get(way,);
      if (held !== undefined) {
        /**
         The folder and measured time the chosen package holds.
         */
        const {
          folder: heldFolder,
          milliseconds: heldMilliseconds,
        } = held;
        if ((heldMilliseconds < milliseconds)
          || ((heldMilliseconds === milliseconds) && (heldFolder.localeCompare(folder,) <= 0))) continue;
      }
      chosen.set(
        way,
        {
          folder,
          milliseconds,
        },
      );
    }
  }
  return {
    ways: new Map(allWays.filter(function isChosen(way: string,): boolean {
      return chosen.has(way,);
    },)
      .map(function chosenEntryOf(way: string,): readonly [
        string,
        string,
      ] {
        return [
          way,
          chosen.get(way,)
            ?.folder
            ?? '',
        ];
      },),),
    missing: allWays.filter(function isMissing(way: string,): boolean {
      return !chosen.has(way,);
    },),
    sample: orderedFoldersOf([...chosen.values(),]
      .map(function folderOf(entry,): string {
        return entry.folder;
      },),),
  };
}

/**
 The sentence a plan's reason line carries when a program that runs the tests changed.

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @param added - how many packages the sample adds beyond what the push reaches

 @returns the sentence

 @example
 ```ts
 jobProgramNoteOf({ changedJobFiles: ['package/a/b/src/run.ts'], added: 2 });
 ```
 */
export function jobProgramNoteOf({
  changedJobFiles,
  added,
}: {
  readonly changedJobFiles: readonly string[];
  readonly added: number;
},): string {
  return `a program that runs the tests changed: ${changedJobFiles.join(', ',)}; the sample adds ${String(added,)} package(s)`;
}

/**
 The packages a push tests when a program that runs the tests changed: what the push reaches, the package that holds the
 job's programs when it is tested, and the sample, with the note a reason line carries.

 @param reachedPackages - the packages the push reaches and keeps red

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @param tested - the packages the check can test in the commit under test

 @param needs - what the packages need of the runner before their tests

 @param millisecondsOf - reads one package's measured time

 @returns the selected packages and the note

 @example
 ```ts
 selectionWithTestSampleOf({ reachedPackages: [], changedJobFiles: ['package/a/b/src/run.ts'], tested });
 ```
 */
export function selectionWithTestSampleOf({
  reachedPackages,
  changedJobFiles,
  tested,
  needs = PACKAGE_TEST_RUNNER_NEEDS,
  millisecondsOf = measuredMillisecondsOf,
}: {
  readonly reachedPackages: readonly string[];
  readonly changedJobFiles: readonly string[];
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly millisecondsOf?: (folder: string,) => number;
},): {
  readonly packages: readonly string[];
  readonly note: string
} {
  /**
   The packages selected before the sample, with the package holding the job's programs when it is tested.
   */
  const beforeSample = orderedFoldersOf([
    ...reachedPackages,
    ...(tested.has(CORE_EXEC_PACKAGE_FOLDER,)
      ? [CORE_EXEC_PACKAGE_FOLDER,]
      : []),
  ],);
  /**
   One tested package for each way the tests run in the commit under test.
   */
  const sample = sampleTestRunWaysOf({
    tested,
    needs,
    millisecondsOf,
  },);
  /**
   What the sample adds beyond the packages the push reaches.
   */
  const alreadySelected = new Set(beforeSample,);
  /**
   The sample packages the packages before the sample did not already hold.
   */
  const sampleAdded = sample.sample
    .filter(function isAdded(folder: string,): boolean {
      return !alreadySelected.has(folder,);
    },);
  return {
    packages: orderedFoldersOf([
      ...beforeSample,
      ...sample.sample,
    ],),
    note: jobProgramNoteOf({
      changedJobFiles,
      added: sampleAdded.length,
    },),
  };
}

/**
 A reason with the job program note added when a program that runs the tests changed, and the reason untouched otherwise.

 @param reason - the reason already found

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @returns the reason

 @example
 ```ts
 withJobProgramNoteOf({ reason: 'why', changedJobFiles: [] }); // 'why'
 ```
 */
export function withJobProgramNoteOf({
  reason,
  changedJobFiles,
}: {
  readonly reason: string;
  readonly changedJobFiles: readonly string[];
},): string {
  return changedJobFiles.length === 0
    ? reason
    : `${reason}; ${jobProgramNoteOf({
      changedJobFiles,
      added: 0,
    },)}`;
}

//endregion Choosing the sample
