/**
 The package a run of `.github/workflows/npm-publish.yml` was started for: its folder, checked, and the targets Pants lists for a
 folder, which the build step and the test step of the pack job both read. Whether the package declares a `build` target decides
 for both whether what publishes is built files or the sources as they are.

 Imports only `node:` modules and sibling files that do.

 @module
 */

import {
  failWith,
  jsonAt,
  pathFacts,
  runProgram,
  StepExitError,
} from './github-actions-step-support.ts';
import type { ListedTarget, } from './npm-package-test-runs.ts';
import { PANTS_PROGRAM, } from './pants-task-invocation.ts';

/**
 Parts of a package's folder under `package/`: its category and its name.
 */
const PACKAGE_NAME_PARTS = 2;

/**
 The name of the target that builds a package.
 */
const BUILD_TARGET = 'build';

/**
 The package's folder, checked to be one folder of one category.

 @param name - `category/name`, as the workflow's choice gives it

 @returns `package/category/name`

 @throws {@link StepExitError} When the name is no such folder or holds no `BUILD`

 @example
 ```ts
 const folder = await chosenPackageFolderOf('logger/core');
 ```
 */
export async function chosenPackageFolderOf(name: string,): Promise<string> {
  /**
   The category and the name.
   */
  const parts = name.split('/',);
  /**
   The folder from the repository root.
   */
  const folder = `package/${name}`;
  if ((parts.length !== PACKAGE_NAME_PARTS)
    || parts.some(function isNoFolderName(part: string,): boolean {
      return (part === '') || part.startsWith('.',);
    },)
    || (!(await pathFacts(`${folder}/BUILD`,)).isFile))
    failWith({
      message: `::error::NPM_PACKAGE is '${name}', and ${folder}/BUILD is no package's. Give the folder under package/, such as logger/core, and run from the repository root.`,
      status: 1,
    },);
  return folder;
}

/**
 Whether a value is a target as `pants peek` prints it.

 @param value - One element of the printed array

 @returns True when it holds an address and a target type

 @example
 ```ts
 isListedTarget({ address: 'package/a/b:test.unit', target_type: 'adhoc_tool', });
 ```
 */
function isListedTarget(value: unknown,): value is ListedTarget {
  return ((typeof jsonAt({
    value,
    keys: ['address',],
  },)) === 'string') && ((typeof jsonAt({
    value,
    keys: ['target_type',],
  },)) === 'string');
}

/**
 Every runnable target the folders' `BUILD` files declare, as Pants reads them.

 @param folders - Package folders

 @returns The targets

 @throws {@link StepExitError} With Pants' status when it cannot list them

 @throws {@link Error} When it prints something else than targets

 @example
 ```ts
 const targets = await listedTargetsOf(['package/logger/core',],);
 ```
 */
export async function listedTargetsOf(folders: readonly string[],): Promise<readonly ListedTarget[]> {
  /**
   What Pants printed about them.
   */
  const answer = await runProgram({
    file: PANTS_PROGRAM,
    args: [
      '--no-pantsd',
      '--no-colors',
      '--level=error',
      '--filter-target-type=adhoc_tool,run_shell_command',
      'peek',
      '--exclude-defaults',
      ...folders.map(function everyTargetOf(folder: string,): string {
        return `${folder}:`;
      },),
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (answer.status !== 0)
    throw new StepExitError(answer.status,);
  /**
   The parsed array.
   */
  const targets: unknown = JSON.parse(answer.stdout,);
  if ((!Array.isArray(targets,)) || (!targets.every(isListedTarget,)))
    throw new Error(`pants peek printed no list of targets for ${folders.join(', ',)}`,);
  return targets;
}

/**
 Whether a package declares a `build` target.

 @param folder - The package folder

 @param targets - Targets listed for it, sidecars' among them

 @returns True when one of them is the folder's `build`

 @example
 ```ts
 declaresBuild({ folder: 'package/logger/core', targets, });
 ```
 */
export function declaresBuild(
  {
    folder,
    targets,
  }: {
    readonly folder: string;
    readonly targets: readonly ListedTarget[];
  },
): boolean {
  return targets.some(function isItsBuild({ address, }: ListedTarget,): boolean {
    return address === `${folder}:${BUILD_TARGET}`;
  },);
}
