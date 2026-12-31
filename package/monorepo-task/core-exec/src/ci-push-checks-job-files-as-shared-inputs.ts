/**
 For the checks that took all of `package/monorepo-task/` as a shared input, what a check judges instead: the files its
 job runs select everything, and the rest of that folder is judged like any package.

 Most changes there touch a program no such job runs, a release or a publication among them, and a check that selects
 everything holds several runners for an hour.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { MONOREPO_TASK_FOLDER, } from './ci-push-checks-catalogue.data.ts';
import { CHECK_CATALOGUE_DATA_PATH, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Which shared inputs a check judges

/**
 Reads the files one check's job runs at the commit under test.
 */
export type JobFilesReader = () => Promise<readonly string[]>;

/**
 A check's shared inputs with the task folder replaced by the files of that folder its job runs. What the job imports from
 elsewhere is judged as before, through the dependency graph. The check catalogue is left out: nothing in it changes what
 these jobs run, only what the check chooser selects and what a job reports at its end.

 @param patterns - the check's shared inputs

 @param jobFiles - the files its job runs, left out when they were not read; none leaves the inputs as they are, so that a
   job that could not be read never narrows anything

 @param includeJobFiles - whether the job's files select everything, true unless the check samples them

 @returns the inputs that select everything

 @example
 ```ts
 sharedPatternsWithJobFiles({ patterns: ['package/monorepo-task/'], jobFiles: ['package/monorepo-task/a.ts'] });
 // ['package/monorepo-task/a.ts']
 ```
 */
export function sharedPatternsWithJobFiles({
  patterns,
  jobFiles,
  includeJobFiles = true,
}: {
  readonly patterns: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly includeJobFiles?: boolean;
},): readonly string[] {
  if ((jobFiles === undefined) || (jobFiles.length === 0)) return patterns;
  return [
    ...patterns.filter(function isAnother(pattern: string,): boolean {
      return pattern !== MONOREPO_TASK_FOLDER;
    },),
    ...(includeJobFiles ? jobFiles.filter(function isOfTasks(path: string,): boolean {
      return path.startsWith(MONOREPO_TASK_FOLDER,) && (!path.endsWith('/',))
        && (path !== CHECK_CATALOGUE_DATA_PATH);
    },) : []),
  ];
}

/**
 A check's job files for one range: read only for a range from a commit that changed the task folder, which is the only
 one they can narrow.

 @param changed - the range

 @param jobFilesFrom - reads the files the check's job runs

 @returns an object holding them, or holding nothing

 @example
 ```ts
 await jobFilesOfRange({ changed, jobFilesFrom });
 ```
 */
export async function jobFilesOfRange({
  changed,
  jobFilesFrom,
}: {
  readonly changed: ChangedPaths;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<{ readonly jobFiles?: readonly string[]; }> {
  if ((jobFilesFrom === undefined) || (changed.start === WHOLE_TREE_START)) return {};
  if (![...changed.paths,].some(function isOfTasks(path: string,): boolean {
    return path.startsWith(MONOREPO_TASK_FOLDER,) || path.startsWith('.github/',);
  },)) return {};
  return { jobFiles: await jobFilesFrom(), };
}

//endregion Which shared inputs a check judges
