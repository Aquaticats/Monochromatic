/**
 The files one fixed check really uses of those every check shares: the programs its job starts, what its own task runs
 and names, and everything those load. A change to any other workflow, action or program of the task folder leaves the
 check's result as it was, so it does not start the check.

 Only checks the daily run starts whatever changed are read this way, which are those of the Linux profile. A rule here
 that ever leaves out a file that matters is found by that run within a day.

 A program counts when a step or an action of the job starts it, when a target of the task starts, names or declares it,
 and when one of those imports it, however far down. A program that starts another by its name alone would be missed, so
 `ci-push-checks-job-files-as-shared-inputs.unit.test.ts` fails for one that is not known to only print or list the name.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import {
  addressOf,
  targetsIn,
  targetsReachedFrom,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { MONOREPO_TASK_FOLDER, } from './ci-push-checks-catalogue.data.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  importClosureOf,
  jobProgramFilesOf,
  programsStartedBy,
  type JobFileResolution,
} from './ci-push-checks-package-tests-job-files.ts';
import { PACKAGE_TESTS_CHECK_ID, } from './ci-push-checks-package-tests-check.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Which checks are read this way

/**
 The checks that take every shared input and still choose their packages one by one, each with a reading of its own.
 */
const CHECKS_THAT_CHOOSE_PACKAGES: ReadonlySet<string> = new Set([
  BROWSER_TESTS_CHECK_ID,
  PACKAGE_TESTS_CHECK_ID,
  RUST_TESTS_CHECK_ID,
],);

/**
 Whether a check takes every shared input, runs as a whole and is started by the daily run whatever changed.

 @param check - the check

 @returns whether only the shared files its job uses start it

 @example
 ```ts
 countsOnlyFilesItsJobUses(check);
 ```
 */
export function countsOnlyFilesItsJobUses(check: PushCheck,): boolean {
  return (check.sharedInputs === undefined)
    && (check.platform === 'linux')
    && (check.nightly !== true)
    && (!check.wholeTree)
    && (!check.alwaysRun)
    && (!CHECKS_THAT_CHOOSE_PACKAGES.has(check.id,));
}

//endregion Which checks are read this way

//region The files a text names

/**
 The ending of a program's file name.
 */
const PROGRAM_ENDING = '.ts';

/**
 The folder that holds the programs jobs and tasks start by name.
 */
const PROGRAM_FOLDER = `${MONOREPO_TASK_FOLDER}core-exec/src/`;

/**
 The characters a file name is written with.
 */
const NAME_CHARACTERS: ReadonlySet<string> = new Set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.',);

/**
 The programs of the task folder a text names in quotes, or, for a target, anywhere.

 @param text - a program's or a target's text

 @param quotedOnly - whether only a name inside a string counts, which leaves out the names comments write in backticks

 @param paths - every path the commit's tree holds

 @returns each named program's path

 @example
 ```ts
 programsNamedIn({ text: "run('./a.ts')", quotedOnly: true, paths }); // ['package/monorepo-task/core-exec/src/a.ts']
 ```
 */
export function programsNamedIn({
  text,
  quotedOnly,
  paths,
}: {
  readonly text: string;
  readonly quotedOnly: boolean;
  readonly paths: ReadonlySet<string>;
},): readonly string[] {
  /**
   The programs found so far.
   */
  const named = new Set<string>();
  for (let end = text.indexOf(PROGRAM_ENDING,); end !== (-1); end = text.indexOf(
    PROGRAM_ENDING,
    end + 1,
  )) {
    /**
     Where the name begins.
     */
    let start = end;
    while ((start > 0) && NAME_CHARACTERS.has(text.charAt(start - 1,),)) start -= 1;
    /**
     The path the name would have in the program folder.
     */
    const path = `${PROGRAM_FOLDER}${text.slice(
      start,
      end,
    )}${PROGRAM_ENDING}`;
    if (!paths.has(path,)) continue;
    /**
     Where the folders written before the name begin.
     */
    let before = start;
    while ((before > 0) && ((text.charAt(before - 1,) === '/') || NAME_CHARACTERS.has(text.charAt(before - 1,),))) before -= 1;
    if ((!quotedOnly) || (text.charAt(before - 1,) !== '`')) named.add(path,);
  }
  return [...named,];
}

//endregion The files a text names

//region Following a job and a task

/**
 What reading the commit under test takes.
 */
type CommitReading = {
  /**
   The text of one folder's `BUILD` file, the root's under the empty folder, empty for none.
   */
  readonly buildTextOf: (folder: string,) => string;
  /**
   Reads files of the commit under test, leaving out what it does not hold.
   */
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  /**
   The folder of each workspace package by name.
   */
  readonly folderOfName: ReadonlyMap<string, string>;
  /**
   The tree's paths and workspace packages.
   */
  readonly resolution: JobFileResolution;
};

/**
 The files of the task folder a check's own task runs or names, with everything they load.

 @param task - the task as the catalogue names it

 @param reading - reads the commit under test

 @returns each file once

 @example
 ```ts
 await filesOfTask({ task: '//package/logger/core:build', reading });
 ```
 */
async function filesOfTask({
  task,
  reading,
}: {
  readonly task: string;
  readonly reading: CommitReading;
},): Promise<readonly string[]> {
  /**
   The task's target and every target it runs after or starts.
   */
  const reached = targetsReachedFrom({
    starts: [
      addressOf({
        from: '',
        address: pantsTargetAddressOf({ task, },),
      },),
    ],
    targetsOf: function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
      return targetsIn(reading.buildTextOf(folder,),);
    },
    followsInvoked: true,
  },);
  return await importClosureOf({
    entries: reached.flatMap(function filesOfTarget({ target, },): readonly string[] {
      return [
        ...programsStartedBy(target.text,),
        ...programsNamedIn({
          text: target.text,
          quotedOnly: false,
          paths: reading.resolution
            .paths,
        },),
        // An input written from the package's own folder, such as `../../monorepo-task/pants-build/src/sandbox-setup.ts`.
        ...target.inputs
          .flatMap(function inputOfTasks(input: string,): readonly string[] {
            /**
             What follows the task folder's name, nothing for an input elsewhere.
             */
            const [, rest,] = input.split('monorepo-task/',);
            return rest === undefined ? [] : [`${MONOREPO_TASK_FOLDER}${rest}`,];
          },),
      ];
    },),
    textsOf: reading.textsOf,
    folderOfName: reading.folderOfName,
    resolution: reading.resolution,
  },);
}

//endregion Following a job and a task

//region The readers

/**
 A reader of the shared files each fixed check uses, by the check's id.

 The jobs' files are read once for all checks that share a job, and nothing is read before a range asks.

 @param reading - reads the commit under test

 @returns each reader; a check that is not read this way has none

 @example
 ```ts
 fixedCheckJobFilesReadersOf({ buildTextOf, textsOf, folderOfName, resolution }).get('logger-fuzz');
 ```
 */
export function fixedCheckJobFilesReadersOf(reading: CommitReading,): ReadonlyMap<string, JobFilesReader> {
  /**
   The files each job runs, read when a check of it first asks.
   */
  const filesByJob = new Map<string, Promise<readonly string[]>>();
  /**
   The files one job runs.

   @param job - the job's id in the workflow

   @returns each file once

   @example
   ```ts
   await filesOfJob('heavy-linux');
   ```
   */
  async function filesOfJob(job: string,): Promise<readonly string[]> {
    return await jobProgramFilesOf({
      job,
      ...reading,
    },);
  }
  return new Map(CHECK_CATALOGUE.filter(countsOnlyFilesItsJobUses,)
    .map(function readerOf(check: PushCheck,): readonly [
      string,
      JobFilesReader,
    ] {
      return [
        check.id,
        async function readFiles(): Promise<readonly string[]> {
          /**
           The job's files, which another check of the job may have read.
           */
          const ofJob = filesByJob.get(check.job,) ?? filesOfJob(check.job,);
          filesByJob.set(
            check.job,
            ofJob,
          );
          /**
           The files of the job, none for a job that could not be read, which leaves every shared input as it is.
           */
          const jobFiles = await ofJob;
          if ((jobFiles.length === 0) || (check.task === undefined)) return jobFiles;
          return [
            ...new Set([
              ...jobFiles,
              ...await filesOfTask({
                task: check.task,
                reading,
              },),
            ],),
          ];
        },
      ];
    },),);
}

//endregion The readers
