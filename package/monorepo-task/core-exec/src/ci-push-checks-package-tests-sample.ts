/**
 The packages a push tries when a program that runs the package tests changed: one package for each way the tests run,
 with the least measured time, chosen from the commit under test.

 The ways are what `ci-push-checks-package-tests-one-package.ts` and the runner needs tell apart: a package's type check,
 unit tests, window test and other test tasks, whether it has no unit test task, and each kind of need the runner's needs
 code separates. A way with no package is reported so the test beside this module can turn red on it.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  allRunnerNeedWays,
  runnerNeedWayOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  PackageTestTarget,
  SampleProfile,
} from './ci-push-checks-package-tests-targets.ts';
import {
  PACKAGE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-tested-package-runner-needs.data.ts';
import {
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import { namedListOf, } from './ci-push-checks-reason-lists.ts';

export type { SampleProfile, } from './ci-push-checks-package-tests-targets.ts';

//region Constants

/**
 The package that holds the programs running the tests, always tested when one of them changes.
 */
export const CORE_EXEC_PACKAGE_FOLDER = 'package/monorepo-task/core-exec';

/**
 What a package costs a sample while no list holds a measured time of it: more than any measured one, so it is chosen only
 where nothing measured fills the way. A plan's default is short, and `package/system-monitor/app`, new and taken for 20
 seconds, was the cheap crate of the closure sample in run 52058591799 and took nine minutes of it.
 */
export const UNMEASURED_SAMPLE_COST: number = Number.MAX_SAFE_INTEGER;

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
    way: 'other-lint-task',
    has: function hasOtherLintTask(target: PackageTestTarget,): boolean {
      return target.lintTasks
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
    ?? UNMEASURED_SAMPLE_COST;
}

/**
 The one way a package is linted, for a check that tells its packages apart by nothing else.

 @returns the name of that way alone

 @example
 ```ts
 waysOfALintedPackage(); // ['linted']
 ```
 */
function waysOfALintedPackage(): readonly string[] {
  return ['linted',];
}

/**
 The packages to try for one commit: for each way the tests run, the tested package of that way with the least measured
 time, ties going to the earlier folder path.

 @param tested - the packages the check can test in the commit under test

 @param needs - what the packages need of the runner before their tests

 @param millisecondsOf - reads one package's measured time

 @param profile - ways and cost when another check chooses its own job sample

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
  profile,
}: {
  readonly tested?: ReadonlyMap<string, PackageTestTarget>;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly millisecondsOf?: (folder: string,) => number;
  readonly profile?: SampleProfile;
},): TestRunSample {
  /**
   Every way a package can fill.
   */
  const allWays = profile?.allWays ?? (tested === undefined ? waysOfALintedPackage() : [
    ...PACKAGE_TEST_RUN_WAYS.map(function nameOf(entry,): string {
      return entry.way;
    },),
    ...allRunnerNeedWays(),
  ]);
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
   The ways one package fills.
   */
  const waysOf = profile?.waysOf ?? (tested === undefined
    ? waysOfALintedPackage
    : function waysOfFolder(folder: string,): readonly string[] {
      /**
       The package target of this folder.
       */
      const target = tested.get(folder,);
      if (target === undefined) return [];
      return [
        ...PACKAGE_TEST_RUN_WAYS
          .filter(function fills(entry,): boolean {
            return entry.has(target,);
          },)
          .map(function nameOf(entry,): string {
            return entry.way;
          },),
        ...(needsByFolder.get(folder,)
          ?? []).map(function wayOfNeed(word: string,): string {
            return runnerNeedWayOf(word,);
          },),
      ];
    });
  /**
   The chosen package of each way so far.
   */
  const chosen = new Map<string, {
    readonly folder: string;
    readonly cost: number
  }>();
  for (const folder of profile?.candidates ?? tested?.keys()
    ?? []) {
    for (const way of new Set(waysOf(folder,),)) {
      /**
       The package chosen for this way so far.
       */
      const held = chosen.get(way,);
      if ((held !== undefined)
        && ((held.cost < (profile?.costOf ?? millisecondsOf)(folder,))
          || ((held.cost === (profile?.costOf ?? millisecondsOf)(folder,))
            && (held.folder
              .localeCompare(folder,)
              <= 0)))) continue;
      chosen.set(
        way,
        {
          folder,
          cost: (profile?.costOf ?? millisecondsOf)(folder,),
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
        string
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
 The changed files of a job: its job files and, when the job's workflow lines changed, the workflow itself.

 @param paths - the changed paths of the range

 @param jobFiles - the files the job runs, when they were read

 @param workflowJobChanged - whether the workflow's part for this job changed

 @returns the changed job files, ordered

 @example
 ```ts
 changedJobFilesOf({ paths: ['package/a/b/src/run.ts'], jobFiles: ['package/a/b/src/run.ts'], workflowJobChanged: false });
 ```
 */
export function changedJobFilesOf({
  paths,
  jobFiles,
  workflowJobChanged = false,
}: {
  readonly paths: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
},): readonly string[] {
  if (jobFiles === undefined) return [];
  /**
   The job's files.
   */
  const jobSet = new Set(jobFiles,);
  return orderedFoldersOf(paths.filter(function isJobFile(path: string,): boolean {
    return jobSet.has(path,)
      || ((path === '.github/workflows/push-checks.yml') && workflowJobChanged);
  },),);
}

/**
 The packages a check selects when its job's files changed: what the push reaches, the packages every run needs and the
 sample, with the note a reason line carries.

 @param request - the reached packages, changed job files, sample, candidates, always-selected packages and job name

 @returns the selected packages and the note

 @example
 selectionWithSampleOf({ reachedPackages: [], changedJobFiles: ['package/a/b/src/run.ts'], profile: { allWays: ['linted'] } });
 */
export function selectionWithSampleOf(request: {
  readonly reachedPackages: readonly string[];
  readonly changedJobFiles: readonly string[];
  readonly profile?: SampleProfile;
  readonly tested?: ReadonlyMap<string, PackageTestTarget>;
  readonly always?: readonly string[];
  readonly runs?: string;
  readonly candidates?: Iterable<string>;
},): PackageSelection {
  /**
   The changed files of the job, and the packages the push reaches without them.
   */
  const {
    changedJobFiles,
    reachedPackages,
  } = request;
  if (changedJobFiles.length === 0) {
    return {
      all: false,
      packages: reachedPackages,
    };
  }
  /**
   The packages the check can pick the sample from.
   */
  const candidates = new Set(request.candidates
    ?? request.profile
      ?.candidates
    ?? request.tested
      ?.keys(),);
  /**
   The sample of ways in the commit under test.
   */
  const sample = sampleTestRunWaysOf({
    ...(request.tested === undefined ? {} : { tested: request.tested, }),
    profile: {
      ...request.profile,
      candidates,
    },
  },);
  /**
   The packages selected before the sample.
   */
  const beforeSample = orderedFoldersOf([
    ...reachedPackages,
    ...(request.always ?? [CORE_EXEC_PACKAGE_FOLDER,]).filter(function isCandidate(folder: string,): boolean {
      return candidates.has(folder,);
    },),
  ],);
  /**
   The packages selected before the sample, for looking one up.
   */
  const alreadySelected = new Set(beforeSample,);
  /**
   What the sample adds beyond the packages before it.
   */
  const added = sample.sample
    .filter(function isAdded(folder: string,): boolean {
      return !alreadySelected.has(folder,);
    },);
  /**
   What the changed program runs, in the words of the plan's note.
   */
  const runs = request.runs
    ?? request.profile
      ?.runs
    ?? 'tests';
  /**
   What the note calls one item of the sample.
   */
  const counted = request.profile
    ?.counted
    ?? 'package';
  return {
    all: false,
    packages: orderedFoldersOf([
      ...beforeSample,
      ...sample.sample,
    ],),
    note: `a program that runs the ${runs} changed: ${namedListOf(changedJobFiles,)}; the sample adds ${String(added.length,)} ${counted}(s)`,
  };
}

//endregion Choosing the sample
