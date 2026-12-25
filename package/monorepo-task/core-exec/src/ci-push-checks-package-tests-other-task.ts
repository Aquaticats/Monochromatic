/**
 Running one of a package's test, check or verify tasks beside its unit tests.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Running a task

/**
 Runs one of a package's other test tasks.
 */
export type PackageTaskRunner = (request: {
  readonly task: string;
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
}) => Promise<PackageTestRun>;

/**
 Runs one of a package's test tasks through Pants.

 @param task - the task reference

 @param cwd - the checkout root

 @param environment - variables the package's tests are given

 @returns the task's status and output

 @example
 ```ts
 await runPackageTask({ task: '//package/forbidden-strings/cli:test:scripts', cwd: process.cwd() });
 ```
 */
export async function runPackageTask({
  task,
  cwd,
  environment = {},
}: {
  readonly task: string;
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
    environment,
  },);
}

//endregion Running a task
