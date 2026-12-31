/**
 What a change of the check catalogue reaches in the jobs that import it, read from the file's content.

 The catalogue is data for the plan and for the report at the end of each job. It changes many times a day, and one thing
 in it changes what a job runs: the tasks its checks name, which the package tests job leaves to them. So a change of the
 file reaches the packages whose named tasks were added or removed, and nothing else.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

/**
 The catalogue's data.
 */
export const CHECK_CATALOGUE_DATA_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts';

/**
 What opens a task of a package written as a string of the catalogue.
 */
const PACKAGE_TASK_OPENING = '\'//package/';

/**
 Every task of a package that a text writes as a string of its own, as `'//package/a/b:test:unit'`. A task a comment
 names in backticks is none.

 @param text - the text

 @returns each task reference once

 @example
 ```ts
 packageTasksWrittenIn("task: '//package/a/b:build',"); // a set of '//package/a/b:build'
 ```
 */
export function packageTasksWrittenIn(text: string,): ReadonlySet<string> {
  return new Set(text.split(PACKAGE_TASK_OPENING,)
    .slice(1,)
    .map(function taskOfRest(rest: string,): string {
      return `//package/${rest.slice(
        0,
        rest.indexOf('\'',),
      )}`;
    },),);
}

/**
 The package folders whose tasks one text writes and the other does not.

 @param before - the catalogue at the start of the range

 @param after - the catalogue at the commit under test

 @returns each folder once

 @example
 ```ts
 retaskedFoldersOf({ before: '', after: "'//package/a/b:build'" }); // ['package/a/b']
 ```
 */
export function retaskedFoldersOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): readonly string[] {
  /**
   The tasks written at the start.
   */
  const earlier = packageTasksWrittenIn(before,);
  /**
   The tasks written now.
   */
  const later = packageTasksWrittenIn(after,);
  /**
   The tasks only one of the two writes.
   */
  const moved = [
    ...[...earlier,].filter(function isGone(task: string,): boolean {
      return !later.has(task,);
    },),
    ...[...later,].filter(function isNew(task: string,): boolean {
      return !earlier.has(task,);
    },),
  ];
  return [
    ...new Set(moved.map(function folderOfTask(task: string,): string {
      return task.slice(
        '//'.length,
        task.indexOf(':',),
      );
    },),),
  ];
}

/**
 The catalogue's part in one range: the folders whose tasks moved, for a range from a commit that changed the file and
 holds it at both ends. Nothing otherwise, which leaves the file one the jobs run.

 @param changed - the range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns an object holding the folders, or holding nothing

 @example
 ```ts
 await catalogueChangeOfRange({ changed, headCommit, textAt });
 ```
 */
export async function catalogueChangeOfRange({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<{ readonly retasked?: readonly string[]; }> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(CHECK_CATALOGUE_DATA_PATH,))) return {};
  /**
   The file at both ends.
   */
  const [before = '', after = '',] = await Promise.all([
    changed.start,
    headCommit,
  ].map(async function textOfCommit(commit: string,): Promise<string> {
    return await textAt({
      commit,
      path: CHECK_CATALOGUE_DATA_PATH,
    },);
  },),);
  if ((before === '') || (after === '')) return {};
  return {
    retasked: retaskedFoldersOf({
      before,
      after,
    },),
  };
}
