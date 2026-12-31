/**
 The core-exec unit tests that read the workflow and composite-action folders, found by the strings their own source
 holds so that a new test of the workflow files runs on a workflow change without a second list kept beside it.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Where the tests live and what they name

/**
 The core-exec source folder, relative to the repository root, which holds its unit tests.
 */
const CORE_EXEC_SOURCE_FOLDER = 'package/monorepo-task/core-exec/src';

/**
 The suffix that makes a file a unit test.
 */
const UNIT_TEST_SUFFIX = '.unit.test.ts';

/**
 The folder strings that make a unit test one that checks the workflow files.
 */
const WORKFLOW_FOLDER_STRINGS: readonly string[] = [
  '.github/workflows',
  '.github/actions',
];

//endregion Where the tests live and what they name

//region Finding the files

/**
 Every core-exec unit-test file whose source names `.github/workflows` or `.github/actions`.

 @param root - the repository root

 @returns each test's repository-relative path, sorted

 @throws Error when the source folder or one of its files cannot be read

 @example
 ```ts
 await workflowFolderUnitTestFiles({ root: process.cwd() });
 ```
 */
export async function workflowFolderUnitTestFiles({
  root,
}: {
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   The absolute source folder holding the unit tests.
   */
  const sourceFolder = join(
    root,
    CORE_EXEC_SOURCE_FOLDER,
  );
  /**
   The entries of that folder.
   */
  const entries = await readdir(
    sourceFolder,
    { withFileTypes: true, },
  );
  /**
   Every unit-test file name, sorted.
   */
  const names = entries
    .filter(function isUnitTest(entry,): boolean {
      /**
       The entry's own name.
       */
      const { name, } = entry;
      return entry.isFile() && name.endsWith(UNIT_TEST_SUFFIX,);
    },)
    .map(function nameOf(entry,): string {
      return entry.name;
    },)
    .toSorted();
  /**
   Each candidate's text, read in parallel.
   */
  const texts = await Promise.all(names.map(async function readOne(name: string,): Promise<{
    readonly name: string;
    readonly text: string;
  }> {
    return {
      name,
      text: await readFile(
        join(
          sourceFolder,
          name,
        ),
        'utf8',
      ),
    };
  },),);
  return texts
    .filter(function namesWorkflowFolder(candidate,): boolean {
      return WORKFLOW_FOLDER_STRINGS.some(function isNamed(folder: string,): boolean {
        return candidate.text
          .includes(folder,);
      },);
    },)
    .map(function asRepositoryPath(candidate,): string {
      return `${CORE_EXEC_SOURCE_FOLDER}/${candidate.name}`;
    },);
}

//endregion Finding the files
