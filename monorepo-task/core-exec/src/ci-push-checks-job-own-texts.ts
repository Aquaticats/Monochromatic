/**
 The texts that name what one push-check job itself runs: its workflow lines, its composite actions, the programs those
 start with everything they import, and the settings Pants reads.

 Imports only `node:` modules and sibling files that do, because the check chooser runs it with the runner's own Node.

 @module
 */

import {
  actionFilesUsedBy,
  importClosureOf,
  JOB_WORKFLOW_PATH,
  jobTextOf,
  programsStartedBy,
} from './ci-push-checks-package-tests-job-files.ts';
import { TEST_TASK_LIST_PATHS, } from './ci-push-checks-test-tasks-no-job-runs.ts';

//region Constants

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

//endregion Constants

//region The texts of one job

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
export async function ownTextsOf({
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

//endregion The texts of one job
