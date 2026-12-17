/**
 Hands a package without a `task.ts` over to `mise run`.

 A package whose tasks exist only in `mise.toml` cannot be run from `task.ts`; when `mise` is on the caller's `PATH`
 the same words go to `mise run`, so an agent needs one command. Where `mise` is absent, as on GitHub's runners, the
 caller gets the task CLI's ordinary missing-task-file refusal.

 @module
 */

import { constants, } from 'node:fs';
import { access, stat, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { packageDirectory, } from './task-locations.ts';

/**
 What the CLI runs when a package has no `task.ts` and `mise` is reachable.
 */
export type MiseHandover = {
  /**
   The `mise` executable found on the caller's `PATH`.
   */
  readonly program: string;
  /**
   The arguments `mise` receives, beginning with `run`.
   */
  readonly args: readonly string[];
  /**
   The package path, without `package/`, for the one line that says where the task was handed over.
   */
  readonly packagePath: string;
};

/**
 The code the operating system answers for a path that is not there or is not executable.
 */
const MISSING_PATH_CODE = 'ENOENT';
/**
 The code the operating system answers for a path that is not executable.
 */
const NO_EXECUTE_CODE = 'EACCES';

/**
 Says whether `path` is an executable regular file, treating a missing or non-executable path as false.

 @param path - Candidate program path

 @returns Whether the path names an executable regular file
 */
async function isExecutableFile(path: string,): Promise<boolean> {
  try {
    const metadata = await stat(path,);
    if (!metadata.isFile())
      return false;
    await access(
      path,
      constants.X_OK,
    );
    return true;
  }
  catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if ((code === MISSING_PATH_CODE) || (code === NO_EXECUTE_CODE))
      return false;
    throw error;
  }
}

/**
 Finds `name` as an executable file in the directories of a `PATH` value.

 @param name - Program name to look for

 @param pathValue - The caller's `PATH` value

 @returns Absolute program path, or undefined when no directory holds it
 */
async function findOnPath({
  name,
  pathValue,
}: {
  readonly name: string;
  readonly pathValue: string;
},): Promise<string | undefined> {
  for (const directory of pathValue.split(delimiter,)) {
    if (directory === '')
      continue;
    /**
     The program path under this `PATH` directory.
     */
    const candidate = join(
      directory,
      name,
    );
    if (await isExecutableFile(candidate,))
      return candidate;
  }
  return undefined;
}

/**
 Decides whether a request names a package without `task.ts` that `mise` can run, and what to run.

 @param request - Repository root, requested task name, caller words and environment

 @returns Jump to `mise run`, or undefined when ordinary dispatch must handle the request

 @example
 ```ts
 const handover = await miseHandoverOf({
   root: '/repo',
   taskName: '//package/config/dprint:lint',
   argv: ['--', 'a b'],
   environment: process.env,
 },);
 ```
 */
export async function miseHandoverOf({
  root,
  taskName,
  argv,
  environment,
}: {
  readonly root: string;
  readonly taskName: string;
  readonly argv: readonly string[];
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<MiseHandover | undefined> {
  if (!taskName.startsWith('//'))
    return undefined;
  /**
   The first colon after the package prefix separates its task suffix.
   */
  const separator = taskName.indexOf(
    ':',
    2,
  );
  if (separator === (-1))
    return undefined;
  /**
   The package path without the leading `//`.
   */
  const packagePath = taskName.slice(
    2,
    separator,
  );
  let directory: string;
  try {
    directory = await packageDirectory({
      root,
      packagePath,
    },);
  }
  catch {
    // A missing manifest or malformed package path keeps the task CLI's own diagnostic.
    return undefined;
  }
  if (await stat(
    join(
      directory,
      'task.ts',
    ),
    { throwIfNoEntry: false, },
  ) !== undefined)
    return undefined;
  /**
   The name of the `PATH` variable as the environment spells it.
   */
  const pathKey = Object.keys(environment,)
    .find(function pathKey(key,) { return key.toLowerCase() === 'path'; },);
  /**
   The `PATH` value this process carries.
   */
  const pathValue = (pathKey === undefined ? '' : environment[pathKey]) ?? '';
  /**
   The `mise` program found on that search path.
   */
  const program = await findOnPath({
    name: 'mise',
    pathValue,
  },);
  if (program === undefined)
    return undefined;
  return {
    program,
    args: [
      'run',
      taskName,
      ...argv,
    ],
    packagePath,
  };
}
