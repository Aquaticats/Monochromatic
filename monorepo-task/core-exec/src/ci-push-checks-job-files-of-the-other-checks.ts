/**
 A reader of the files each job runs, for the checks that took all of `package/monorepo-task/` as a shared input; what a
 check does with them is in `ci-push-checks-job-files-as-shared-inputs.ts`.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import {
  PLAYWRIGHT_TEST_KINDS,
  type PlaywrightTestKind,
} from './ci-push-checks-browser-tests-kinds.ts';
import { buildTargetNamesOf, } from './ci-push-checks-browser-tests-suite-needs.ts';
import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { oxlintTaskNamesOf, } from './ci-push-checks-task-programs.ts';
import { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import { RUST_LINT_CHECK_ID, } from './ci-push-checks-rust-lint-check.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  jobProgramFilesOf,
  type JobFileResolution,
} from './ci-push-checks-package-tests-job-files.ts';

//region What each job runs

/**
 A reader of the job files for each check that took the task folder as a shared input.

 @param lintedFolders - the folders the Oxlint job lints

 @param suiteFolders - the folders whose browser tests the browser job runs

 @param buildTextOf - the text of one folder's `BUILD` file at the commit under test, the root's under the empty folder,
   empty for none

 @param textsOf - reads files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @param resolution - the tree's paths and workspace packages, which makes each closure exact files

 @returns each reader by its check's id

 @example
 ```ts
 jobFilesReadersOf({ lintedFolders, suiteFolders, buildTextOf, textsOf, folderOfName });
 ```
 */
export function jobFilesReadersOf({
  lintedFolders,
  suiteFolders,
  buildTextOf,
  textsOf,
  folderOfName,
  resolution,
}: {
  readonly lintedFolders: Iterable<string>;
  readonly suiteFolders: Iterable<string>;
  readonly buildTextOf: (folder: string,) => string;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
  readonly resolution?: JobFileResolution;
},): ReadonlyMap<string, JobFilesReader> {
  /**
   One check's reader.

   @param job - the check's job, which carries its id

   @param runTasks - the tasks the job runs through Pants, left out for a job that runs none

   @returns the reader

   @example
   ```ts
   readerOf({ job: 'closure-rust' });
   ```
   */
  function readerOf({
    job,
    runTasks,
  }: {
    readonly job: string;
    readonly runTasks?: readonly string[];
  },): JobFilesReader {
    return async function read(): Promise<readonly string[]> {
      return await jobProgramFilesOf({
        job,
        ...(runTasks === undefined ? {} : { runTasks, }),
        buildTextOf,
        textsOf,
        folderOfName,
        ...(resolution === undefined ? {} : { resolution, }),
      },);
    };
  }
  return new Map([
    [
      CLOSURE_RUST_CHECK_ID,
      readerOf({ job: CLOSURE_RUST_CHECK_ID, },),
    ],
    [
      RUST_LINT_CHECK_ID,
      readerOf({ job: RUST_LINT_CHECK_ID, },),
    ],
    [
      RUST_TESTS_CHECK_ID,
      readerOf({ job: RUST_TESTS_CHECK_ID, },),
    ],
    [
      OXLINT_PACKAGES_CHECK_ID,
      readerOf({
        job: OXLINT_PACKAGES_CHECK_ID,
        runTasks: [...lintedFolders,].flatMap(function lintTasksOf(folder: string,): readonly string[] {
          return oxlintTaskNamesOf({ targets: targetsIn(buildTextOf(folder,),), },)
            .map(function addressOfTask(name: string,): string {
              return `//${folder}:${name}`;
            },);
        },),
      },),
    ],
    [
      BROWSER_TESTS_CHECK_ID,
      readerOf({
        job: BROWSER_TESTS_CHECK_ID,
        runTasks: [
          ...PLAYWRIGHT_TEST_KINDS.map(function taskOf(kind: PlaywrightTestKind,): string {
            return kind.task;
          },),
          ...[...suiteFolders,].flatMap(function buildsOf(folder: string,): readonly string[] {
            /**
             What the folder's BUILD file declares.
             */
            const targets = targetsIn(buildTextOf(folder,),);
            return buildTargetNamesOf(targets,)
              .map(function addressOfBuild(name: string,): string {
                return `//${folder}:${name}`;
              },);
          },),
        ],
      },),
    ],
  ],);
}

//endregion What each job runs
