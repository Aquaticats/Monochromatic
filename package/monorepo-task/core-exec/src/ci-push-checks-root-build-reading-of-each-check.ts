/**
 For each check that reads the root `BUILD` by its content, what its job runs, and a reader of what a change of the file
 reaches in it.

 The checks are the ones whose shared inputs held the root `BUILD`: the package tests, the browser tests, the Oxlint
 package check and the closure rule check. A check without a reader here keeps the file as a shared input that selects
 everything.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { buildTargetNamesOf, } from './ci-push-checks-browser-tests-suite-needs.ts';
import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import {
  PACKAGE_TESTS_CHECK_ID,
  type CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
import {
  actionFilesUsedBy,
  importClosureOf,
  JOB_WORKFLOW_PATH,
  jobTextOf,
  programsStartedBy,
} from './ci-push-checks-package-tests-job-files.ts';
import { stepsNeededBy, } from './ci-push-checks-package-tests-runner-needs.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import { TEST_TASK_LIST_PATHS, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import { oxlintTaskNamesOf, } from './ci-push-checks-test-tasks.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  ROOT_BUILD_PATH,
  rootBuildImpactOf,
  type RootBuildImpact,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

//region What each job runs

/**
 The settings Pants reads, which name targets of the root by their environments.
 */
const PANTS_SETTINGS_PATH = 'pants.toml';

/**
 What a job's lines say when it puts Pants on the runner or runs it. A job that says neither runs no target.
 */
const RUNS_PANTS_MARKS: readonly string[] = [
  '/actions/pants-setup',
  'run: pants ',
];

/**
 The targets every check that builds a package runs of its folder, whether or not the folder declares them.
 */
const BUILD_TARGETS: readonly string[] = [
  'build',
  'build.js',
];

/**
 The addresses of some targets of one folder.

 @param folder - the package folder

 @param names - the target names

 @returns each address

 @example
 ```ts
 addressesOf({ folder: 'package/a/b', names: ['build'] }); // ['//package/a/b:build']
 ```
 */
function addressesOf({
  folder,
  names,
}: {
  readonly folder: string;
  readonly names: readonly string[];
},): readonly string[] {
  return names.map(function addressOfName(name: string,): string {
    return `//${folder}:${name}`;
  },);
}

/**
 The addresses the package tests job runs for one folder: its type check, its unit tests, its other test tasks, its
 other lint tasks, its builds, and the tasks its needs name.

 @param folder - the package folder

 @param testable - what the check can test

 @returns each address

 @example
 ```ts
 packageTestStartsOf({ folder: 'package/a/b', testable });
 ```
 */
export function packageTestStartsOf({
  folder,
  testable,
}: {
  readonly folder: string;
  readonly testable: TestablePackages;
},): readonly string[] {
  /**
   The folder as the check runs it, when it runs anything of it.
   */
  const tested = testable.tested
    .get(folder,);
  return [
    ...[
      tested?.typeCheckTask ?? '',
      tested?.unitTestTask ?? '',
      ...(tested?.testTasks ?? []),
      ...(tested?.lintTasks ?? []),
    ].filter(function isRun(task: string,): boolean {
      return task !== '';
    },)
      .map(function addressOfTask(task: string,): string {
        return pantsTargetAddressOf({ task, },);
      },),
    ...addressesOf({
      folder,
      names: BUILD_TARGETS,
    },),
    ...stepsNeededBy({
      folder,
      needs: PACKAGE_TEST_RUNNER_NEEDS,
    },)
      .filter(function isTask(step,): boolean {
        return step.kind === 'task';
      },)
      .map(function addressOfStep(step,): string {
        return step.target;
      },),
  ];
}

/**
 The addresses the Oxlint package job runs for one folder: its lint and its builds.

 @param folder - the package folder

 @param buildTextOf - the text of one folder's `BUILD` file, empty for none

 @returns each address

 @example
 ```ts
 lintStartsOf({ folder: 'package/a/b', buildTextOf });
 ```
 */
function lintStartsOf({
  folder,
  buildTextOf,
}: {
  readonly folder: string;
  readonly buildTextOf: (folder: string,) => string;
},): readonly string[] {
  return addressesOf({
    folder,
    names: [
      ...oxlintTaskNamesOf({ targets: targetsIn(buildTextOf(folder,),), },),
      ...BUILD_TARGETS,
    ],
  },);
}

/**
 The addresses a job that runs no Pants target runs for a folder: none.

 @returns no address

 @example
 ```ts
 noTargets(); // []
 ```
 */
function noTargets(): readonly string[] {
  return [];
}

/**
 The texts that name what one job itself runs: its lines, its composite actions, the programs those start with everything
 they import, and the settings Pants reads. None for a job that runs no Pants.

 @param job - the job's id in the workflow

 @param textsOf - reads files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @returns the texts

 @example
 ```ts
 await ownTextsOf({ job: 'oxlint-packages', textsOf, folderOfName });
 ```
 */
async function ownTextsOf({
  job,
  textsOf,
  folderOfName,
}: {
  readonly job: string;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
},): Promise<readonly string[]> {
  /**
   The workflow that holds the job.
   */
  const workflowText = (await textsOf([JOB_WORKFLOW_PATH,],)).get(JOB_WORKFLOW_PATH,) ?? '';
  if (workflowText === '') return [];
  /**
   The job's own lines.
   */
  const jobText = jobTextOf({
    workflowText,
    job,
  },);
  if (!RUNS_PANTS_MARKS.some(function says(mark: string,): boolean {
    return jobText.includes(mark,);
  },)) return [];
  /**
   The composite actions the job uses.
   */
  const actions = await textsOf(actionFilesUsedBy(jobText,),);
  /**
   The job's lines and its actions'.
   */
  const steps = [
    jobText,
    ...actions.values(),
  ];
  /**
   The programs the steps start and what they import.
   */
  const programs = await importClosureOf({
    entries: steps.flatMap(function programsOfStep(text: string,): readonly string[] {
      return programsStartedBy(text,);
    },),
    textsOf,
    folderOfName,
  },);
  return [
    ...steps,
    ...(await textsOf([
      ...programs.filter(function isFile(path: string,): boolean {
        // The list of tasks no job runs is imported, and what it names is what the job does not run.
        return (!path.endsWith('/',)) && (!TEST_TASK_LIST_PATHS.includes(path,));
      },),
      PANTS_SETTINGS_PATH,
    ],)).values(),
  ];
}

//endregion What each job runs

//region One reader for each check

/**
 What a fixed check's own task address names.

 @param check - the check, whose task may be named

 @returns the package folder and Pants address, or nothing when it names no package task

 @example
 ```ts
 taskPlaceOf({ task: '//package/a/core:build' });
 ```
 */
function taskPlaceOf(check: {
  readonly task?: string;
},): Absence<{
  readonly folder: string;
  readonly address: string;
}> {
  if (check.task === undefined) return NOTHING_FOUND;
  /**
   The Pants target address the task names.
   */
  const address = pantsTargetAddressOf({ task: check.task, },);
  /**
   Where its package path ends.
   */
  const colonAt = address.indexOf(':',);
  if ((!address.startsWith('//',)) || (colonAt <= '//'.length)) return NOTHING_FOUND;
  /**
   The package folder holding the target.
   */
  const folder = address.slice(
    '//'.length,
    colonAt,
  );
  return folder === '' ? NOTHING_FOUND : present({
    folder,
    address,
  },);
}

/**
 A reader of what a root `BUILD` change reaches, for each check that reads the file by its content.

 @param testable - what the package tests check can test

 @param folders - every package folder

 @param buildTextOf - the text of one folder's `BUILD` file at the commit under test, the root's under the empty folder,
   empty for none

 @param textsOf - reads files of the commit under test, leaving out what it does not hold

 @param textAt - reads one file at one commit

 @param folderOfName - the folder of each workspace package by name

 @returns each reader by its check's id

 @example
 ```ts
 rootImpactReadersOf({ testable, folders, buildTextOf, textsOf, textAt, folderOfName });
 ```
 */
export function rootImpactReadersOf({
  testable,
  folders,
  buildTextOf,
  textsOf,
  textAt,
  folderOfName,
}: {
  readonly testable: TestablePackages;
  readonly folders: readonly string[];
  readonly buildTextOf: (folder: string,) => string;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly textAt: CommitTextReader;
  readonly folderOfName: ReadonlyMap<string, string>;
},): ReadonlyMap<string, RootBuildImpactReader> {
  /**
   One check's reader, which reads what its job runs at most once.

   @param job - the check's job, which carries its id

   @param startsOf - the addresses the job runs for one folder

   @returns the reader

   @example
   ```ts
   readerOf({ job: 'closure-rust', startsOf: () => [] });
   ```
   */
  function readerOf({
    job,
    startsOf,
    readsOwnTexts = true,
    foldersToRead = folders,
  }: {
    readonly job: string;
    readonly startsOf: (folder: string,) => readonly string[];
    readonly readsOwnTexts?: boolean;
    readonly foldersToRead?: readonly string[];
  },): RootBuildImpactReader {
    /**
     The job's own texts, once something asked for them.
     */
    const held = new Map<string, Promise<readonly string[]>>();
    return async function impactFrom(start: string,): Promise<RootBuildImpact> {
      /**
       The job's own texts, read only for a job that puts Pants on the runner.
       */
      const ownTexts = !readsOwnTexts
        ? Promise.resolve([] as readonly string[])
        : held.get(job,) ?? ownTextsOf({
          job,
          textsOf,
          folderOfName,
        },);
      held.set(
        job,
        ownTexts,
      );
      return rootBuildImpactOf({
        before: await textAt({
          commit: start,
          path: ROOT_BUILD_PATH,
        },),
        after: buildTextOf('',),
        job: {
          ownTexts: await ownTexts,
          startsOf,
        },
        folders: foldersToRead,
        buildTextOf,
      },);
    };
  }
  /**
   Each fixed check that runs one Pants task has a reader whose job runs that task in its package folder.
   */
  const readers = new Map<string, RootBuildImpactReader>([
    [
      PACKAGE_TESTS_CHECK_ID,
      readerOf({
        job: PACKAGE_TESTS_CHECK_ID,
        startsOf: function startsOfTests(folder: string,): readonly string[] {
          return packageTestStartsOf({
            folder,
            testable,
          },);
        },
      },),
    ],
    [
      BROWSER_TESTS_CHECK_ID,
      readerOf({
        job: BROWSER_TESTS_CHECK_ID,
        startsOf: function startsOfSuite(folder: string,): readonly string[] {
          return addressesOf({
            folder,
            names: buildTargetNamesOf(
              targetsIn(buildTextOf(folder,),),
            ),
          },);
        },
      },),
    ],
    [
      OXLINT_PACKAGES_CHECK_ID,
      readerOf({
        job: OXLINT_PACKAGES_CHECK_ID,
        startsOf: function startsOfLint(folder: string,): readonly string[] {
          return lintStartsOf({
            folder,
            buildTextOf,
          },);
        },
      },),
    ],
    [
      CLOSURE_RUST_CHECK_ID,
      readerOf({
        job: CLOSURE_RUST_CHECK_ID,
        startsOf: noTargets,
      },),
    ],
  ],);
  for (const check of CHECK_CATALOGUE) {
    if (STATE_MERGE_OF_CHECK.has(check.id,)) continue;
    /**
     Where the check's own task runs, or nothing for a check that runs no Pants target.
     */
    const place = taskPlaceOf(check);
    if (place.present) {
      /**
       The folder and address of the check's own task.
       */
      const {
        folder: taskFolder,
        address: taskAddress,
      } = place.value;
      readers.set(
        check.id,
        readerOf({
          job: check.job,
          readsOwnTexts: false,
          foldersToRead: [...new Set([
            ...folders,
            taskFolder,
          ],),],
          startsOf: function startsOfTask(folder: string,): readonly string[] {
            return folder === taskFolder ? [taskAddress,] : [];
          },
        },),
      );
      continue;
    }
    readers.set(
      check.id,
      readerOf({
        job: check.job,
        readsOwnTexts: false,
        foldersToRead: folders,
        startsOf: noTargets,
      },),
    );
  }
  return readers;
}

//endregion One reader for each check
