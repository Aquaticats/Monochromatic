/**
 Hands a task that no `task.ts` names over to `mise run`.

 Many a `task.ts` names only the tasks GitHub runs, and some packages have none; their other tasks exist only in
 `mise.toml`. When `mise` is on the caller's `PATH`
 the same words go to `mise run`, so an agent needs one command. Where `mise` is absent, as on GitHub's runners, the
 caller gets the task CLI's ordinary refusal of a missing task or task file.

 @module
 */

import { constants, } from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { loadPackageTasks, } from './load.ts';
import { packageDirectory, } from './task-locations.ts';

/**
 What the CLI runs when no `task.ts` names the task and `mise` is reachable.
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
   The package path, with `package/`, for the one line that says where the task was handed over.
   */
  readonly packagePath: string;
  /**
   What the package lacks, as the words after its path in that line.
   */
  readonly reason: string;
};

/**
 The request is not one this handover runs.
 */
export const NO_MISE_HANDOVER: unique symbol = Symbol('Task-run dispatch owns this request',);

/**
 No directory on the search path holds the program.
 */
const NO_PROGRAM_ON_PATH: unique symbol = Symbol('No directory on PATH holds mise',);

/**
 The package directory cannot be resolved, so ordinary dispatch keeps its own diagnostic.
 */
const NO_PACKAGE_FOLDER: unique symbol = Symbol('package folder cannot be resolved',);

/**
 The code the operating system answers for a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code the operating system answers for a path that is not executable.
 */
const NO_EXECUTE_CODE = 'EACCES';

/**
 Whether an error the operating system gave names a path that is missing or not executable.

 @param error - Value caught from a file-system call

 @returns Whether its code is `ENOENT` or `EACCES`
 */
function isAbsentProgramError(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && ((error.code === MISSING_PATH_CODE) || (error.code === NO_EXECUTE_CODE));
}

/**
 Says whether `path` is an executable regular file, treating a missing or non-executable path as false.

 @param path - Candidate program path

 @returns Whether the path names an executable regular file
 */
async function isExecutableFile(path: string,): Promise<boolean> {
  try {
    /**
     The file system metadata of the candidate.
     */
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
    if (isAbsentProgramError(error,))
      return false;
    throw error;
  }
}

/**
 One `PATH` directory's candidate for a program.
 */
type PathCandidate = {
  readonly candidate: string;
  readonly executable: boolean;
};

/**
 Checks one `PATH` directory for the program.

 @param directory - Folder on the search path

 @param name - Program name to look for

 @returns The candidate path and whether it is executable
 */
async function pathCandidateOf({
  directory,
  name,
}: {
  readonly directory: string;
  readonly name: string;
},): Promise<PathCandidate> {
  /**
   The program path under this `PATH` directory.
   */
  const candidate = join(
    directory,
    name,
  );
  return {
    candidate,
    executable: await isExecutableFile(candidate,),
  };
}

/**
 Finds `name` as an executable file in the directories of a `PATH` value.

 @param name - Program name to look for

 @param pathValue - The caller's `PATH` value

 @returns Absolute program path, or {@link NO_PROGRAM_ON_PATH} when no directory holds it
 */
async function findOnPath({
  name,
  pathValue,
}: {
  readonly name: string;
  readonly pathValue: string;
},): Promise<string | typeof NO_PROGRAM_ON_PATH> {
  /**
   The search path directories that name a folder.
   */
  const directories = pathValue.split(delimiter,)
    .filter(function namesFolder(directory) { return directory !== ''; },);
  /**
   Each candidate program with the answer whether it is executable.
   */
  const answers = await Promise.all(directories.map(async function hasProgram(directory) {
    return await pathCandidateOf({
      directory,
      name,
    },);
  },),);
  /**
   The first candidate in `PATH` order that is executable.
   */
  const found = answers.find(function executable(answer) {
    return answer.executable;
  },);
  return found === undefined ? NO_PROGRAM_ON_PATH : found.candidate;
}

/**
 Resolves the package folder, or answers {@link NO_PACKAGE_FOLDER} for the paths ordinary dispatch owns.

 @param root - Repository root

 @param packagePath - Package path without the leading `//`

 @returns The absolute package folder, or {@link NO_PACKAGE_FOLDER}
 */
async function packageFolderOf({
  root,
  packagePath,
}: {
  readonly root: string;
  readonly packagePath: string;
},): Promise<string | typeof NO_PACKAGE_FOLDER> {
  try {
    return await packageDirectory({
      root,
      packagePath,
    },);
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    // A missing manifest or malformed package path keeps the task CLI's own diagnostic.
    return NO_PACKAGE_FOLDER;
  }
}

/**
 Decides whether a request names a task of a package that only `mise` can run, and what to run.

 @param root - Repository root

 @param taskName - Requested task name

 @param argv - Caller words after the task name

 @param environment - Caller environment whose `PATH` is searched

 @returns Jump to `mise run`, or {@link NO_MISE_HANDOVER} when ordinary dispatch must handle the request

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
},): Promise<MiseHandover | typeof NO_MISE_HANDOVER> {
  if (!taskName.startsWith('//'))
    return NO_MISE_HANDOVER;
  /**
   The first colon after the package prefix separates its task suffix.
   */
  const separator = taskName.indexOf(
    ':',
    2,
  );
  if (separator === (-1))
    return NO_MISE_HANDOVER;
  /**
   The package path without the leading `//`.
   */
  const packagePath = taskName.slice(
    2,
    separator,
  );
  /**
   The package folder, or the marker that ordinary dispatch owns this path.
   */
  const directory = await packageFolderOf({
    root,
    packagePath,
  },);
  if (directory === NO_PACKAGE_FOLDER)
    return NO_MISE_HANDOVER;
  /**
   The task name without its package.
   */
  const ownName = taskName.slice(separator + 1,);
  /**
   Where the package's own task definitions stand, if it has any.
   */
  const taskFile = join(
    directory,
    'task.ts',
  );
  /**
   Whether the package has task definitions of its own.
   */
  const hasTaskFile = (await stat(
    taskFile,
    { throwIfNoEntry: false, },
  )) !== undefined;
  if (hasTaskFile && Object.hasOwn(
    await loadPackageTasks(taskFile,),
    ownName,
  ))
    return NO_MISE_HANDOVER;
  /**
   The name of the `PATH` variable as the environment spells it.
   */
  const pathKey = Object.keys(environment,)
    .find(function pathKey(key) { return key.toLowerCase() === 'path'; },);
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
  if (program === NO_PROGRAM_ON_PATH)
    return NO_MISE_HANDOVER;
  return {
    program,
    args: [
      'run',
      taskName,
      ...argv,
    ],
    packagePath,
    reason: hasTaskFile ? `has no task ${ownName} in its task.ts` : 'has no task.ts',
  };
}
