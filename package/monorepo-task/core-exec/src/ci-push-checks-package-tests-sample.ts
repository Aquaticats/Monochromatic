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
import { namedListOf, } from './ci-push-checks-reason-lists.ts';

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
 One folder per way, chosen from the given folders with the least measured time, ties going to the earlier folder path.

 @param folders - the folders that can fill a way

 @param allWays - every way a folder can fill

 @param waysOf - the ways one folder fills

 @param millisecondsOf - reads one folder's measured time

 @returns the chosen folder by way, the missing ways and the sample folders

 @example
 ```ts
 sampleWaysOf({ folders: ['package/a/core'], allWays: ['plain'], waysOf: () => ['plain'], millisecondsOf: () => 1 });
 ```
 */
export function sampleWaysOf({
  folders,
  allWays,
  waysOf,
  millisecondsOf,
}: {
  readonly folders: Iterable<string>;
  readonly allWays: readonly string[];
  readonly waysOf: (folder: string,) => Iterable<string>;
  readonly millisecondsOf: (folder: string,) => number;
},): TestRunSample {
  const chosen = new Map<string, { readonly folder: string; readonly milliseconds: number }>();
  for (const folder of folders) {
    const milliseconds = millisecondsOf(folder,);
    for (const way of waysOf(folder,)) {
      const held = chosen.get(way,);
      if ((held !== undefined)
        && ((held.milliseconds < milliseconds)
          || ((held.milliseconds === milliseconds) && (held.folder.localeCompare(folder,) <= 0)))) continue;
      chosen.set(way, { folder, milliseconds, },);
    }
  }
  return {
    ways: new Map(allWays.filter((way,) => chosen.has(way,),)
      .map((way,) => [way, chosen.get(way,)?.folder ?? '',] as const,),),
    missing: allWays.filter((way,) => !chosen.has(way,),),
    sample: orderedFoldersOf([...chosen.values(),].map((entry,) => entry.folder,),),
  };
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
  const needsByFolder = new Map<string, readonly string[]>();
  for (const entry of needs) {
    needsByFolder.set(entry.folder, [...needsByFolder.get(entry.folder,) ?? [], ...entry.needs,],);
  }
  return sampleWaysOf({
    folders: tested.keys(),
    allWays: [...PACKAGE_TEST_RUN_WAYS.map((entry,) => entry.way,), ...allRunnerNeedWays(),],
    waysOf: function waysOfPackage(folder: string,): readonly string[] {
      const target = tested.get(folder,);
      if (target === undefined) return [];
      const packageWays = new Set(PACKAGE_TEST_RUN_WAYS
        .filter((entry,) => entry.has(target,),)
        .map((entry,) => entry.way,),);
      for (const word of needsByFolder.get(folder,) ?? []) packageWays.add(runnerNeedWayOf(word,),);
      return packageWays;
    },
    millisecondsOf: (folder,) => millisecondsOf(folder,),
  },);
}

/**
 The changed files of a job: its job files and, when the job's workflow lines changed, the workflow itself.

 @param paths - the changed paths of the range

 @param jobFiles - the files the job runs, when they were read

 @param workflowJobChanged - whether the workflow's part for this job changed, left out when not read

 @returns the changed job files, ordered

 @example
 ```ts
 changedJobFilesOf({ paths: ['package/a/b/src/run.ts'], jobFiles: ['package/a/b/src/run.ts'] });
 ```
 */
export function changedJobFilesOf({
  paths,
  jobFiles,
  workflowJobChanged,
}: {
  readonly paths: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
},): readonly string[] {
  const jobSet = new Set(jobFiles ?? [],);
  return orderedFoldersOf(paths.filter((path,) => jobSet.has(path,)
    || ((path === '.github/workflows/push-checks.yml') && (workflowJobChanged !== false)),),);
}

/**
 The sentence a plan's reason line carries when a program that runs a check changed.

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @param added - how many items the sample adds beyond what the push reaches

 @param runs - what the program runs

 @param counted - what a sample item is

 @returns the sentence

 @example
 ```ts
 jobProgramNoteOf({ changedJobFiles: ['package/a/b/src/run.ts'], added: 2 });
 ```
 */
export function jobProgramNoteOf({
  changedJobFiles,
  added,
  runs = 'the tests',
  counted = 'package',
}: {
  readonly changedJobFiles: readonly string[];
  readonly added: number;
  readonly runs?: string;
  readonly counted?: string;
},): string {
  return `a program that runs ${runs} changed: ${namedListOf(changedJobFiles,)}; the sample adds ${String(added,)} ${counted}(s)`;
}

/**
 The selected items when a program that runs a check changed: what the push reaches, extra items and the sample.

 @param reachedPackages - the items the push reaches and keeps red

 @param extraPackages - items always selected with the check

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @param sample - one item for each way the check treats them

 @param runs - what the program runs

 @param counted - what a sample item is

 @returns the selected items and the note

 @example
 ```ts
 selectionWithSampleOf({ reachedPackages: [], changedJobFiles: ['package/a/b/src/run.ts'], sample, runs: 'the tests' });
 ```
 */
export function selectionWithSampleOf({
  reachedPackages,
  extraPackages = [],
  changedJobFiles,
  sample,
  runs = 'the tests',
  counted = 'package',
}: {
  readonly reachedPackages: readonly string[];
  readonly extraPackages?: readonly string[];
  readonly changedJobFiles: readonly string[];
  readonly sample: TestRunSample;
  readonly runs?: string;
  readonly counted?: string;
},): {
  readonly packages: readonly string[];
  readonly note: string
} {
  const beforeSample = orderedFoldersOf([...reachedPackages, ...extraPackages,],);
  const alreadySelected = new Set(beforeSample,);
  const sampleAdded = sample.sample.filter((folder,) => !alreadySelected.has(folder,),);
  return {
    packages: orderedFoldersOf([...beforeSample, ...sample.sample,],),
    note: jobProgramNoteOf({ changedJobFiles, added: sampleAdded.length, runs, counted, },),
  };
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
  return selectionWithSampleOf({
    reachedPackages,
    extraPackages: tested.has(CORE_EXEC_PACKAGE_FOLDER,)
      ? [CORE_EXEC_PACKAGE_FOLDER,]
      : [],
    changedJobFiles,
    sample: sampleTestRunWaysOf({
      tested,
      needs,
      millisecondsOf,
    },),
  },);
}

//endregion Choosing the sample
