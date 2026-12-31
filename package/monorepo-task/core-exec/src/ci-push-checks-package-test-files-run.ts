/**
 Running one part of one package's unit test files through the repository's unit test discovery, and naming the command
 that runs it again.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { commandLineOfTask, } from './ci-push-checks-task-list-logic.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';
import {
  PART_LIMIT_MILLISECONDS,
  runStreamed,
  type OutputWriter,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';

//region Constants

/**
 The Pants target that runs one part's unit test files from the checkout root.
 */
const UNIT_TEST_FILES_TASK = '//package/monorepo-task/core-exec:unit:files';

//endregion Constants

//region Running a part's files

/**
 Runs one part of one package's unit test files.
 */
export type PackageTestFilesRunner = (request: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly write?: OutputWriter;
}) => Promise<PackageTestRun>;

/**
 The words of the Pants task line that runs one part's unit test files.

 @param folder - repository-relative package folder

 @param files - the part's unit test files, relative to the package folder

 @returns the task line's words

 @example
 ```ts
 unitTestFilesWordsOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'] });
 ```
 */
function unitTestFilesWordsOf({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: readonly string[];
},): readonly string[] {
  return [
    UNIT_TEST_FILES_TASK,
    '--',
    ...files.map(function pathOf(file: string,): string {
      return `${folder}/${file}`;
    },),
  ];
}

/**
 The command line that runs one part of a package's unit test files again at the checkout root.

 @param folder - repository-relative package folder

 @param files - the part's unit test files, relative to the package folder

 @returns the command line

 @example
 ```ts
 filePartCommandOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'] });
 ```
 */
export function filePartCommandOf({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: readonly string[];
},): string {
  return commandLineOfTask({
    words: unitTestFilesWordsOf({
      folder,
      files,
    },),
  },);
}

/**
 Runs one part of one package's unit test files through the discovery program, stopped at the part limit.

 @param folder - repository-relative package folder

 @param files - the part's unit test files, relative to the package folder

 @param cwd - the checkout root

 @param environment - variables the package's tests are given

 @returns the run's status and output

 @example
 ```ts
 await runPackageTestFiles({ folder: 'package/or-throw/core', files: ['src/wait.unit.test.ts'], cwd: process.cwd() });
 ```
 */
export async function runPackageTestFiles({
  folder,
  files,
  cwd,
  environment = {},
  write,
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly write?: OutputWriter;
},): Promise<PackageTestRun> {
  /**
   The Pants invocation that runs the named files through the unit files target.
   */
  const invocation = pantsTaskInvocationOf({
    words: unitTestFilesWordsOf({
      folder,
      files,
    },),
  },);
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: invocation.args,
    cwd,
    environment: {
      ...environment,
      ...invocation.env,
    },
    limitMilliseconds: PART_LIMIT_MILLISECONDS,
    ...(write === undefined ? {} : { write, }),
  },);
}

//endregion Running a part's files
