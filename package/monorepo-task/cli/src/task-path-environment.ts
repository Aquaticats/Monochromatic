/**
 Builds the `PATH` a task body sees from the existing package tool bins between
 its working directory and the repository root.
 */

import {
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

/**
 Resolves package-local tool bins before inherited system tools.

 @param root - Boundary of the repository-owned bin search.

 @param cwd - Working directory of this task body.

 @param inherited - Fixed invocation environment plus explicit inherited overrides.

 @returns PATH fragment for this task's command processes.

 @example
 ```ts
 await taskPathEnvironment({ root: '/repo', cwd: '/repo/package/a/b', inherited: process.env });
 ```
 */
export async function taskPathEnvironment(
  {
    root,
    cwd,
    inherited,
  }: {
    readonly root: string;
    readonly cwd: string;
    readonly inherited: Readonly<NodeJS.ProcessEnv>
  },
): Promise<NodeJS.ProcessEnv> {
  /**
   Windows environment names can retain mixed-case PATH spelling.
   */
  const pathKey = Object.keys(inherited,)
    .find(function pathKey(key) { return key.toLowerCase() === 'path'; })
    ?? 'PATH';
  /**
   Directories from the task working directory up to the repository boundary.
   */
  const candidates: string[] = [];
  for (let directory = cwd; ;) {
    candidates.push(directory,);
    if (directory === root)
      break;
    /**
     Stop at the filesystem root even if the configured repository boundary is outside this path.
     */
    const parent = dirname(directory,);
    if (parent === directory)
      break;
    directory = parent;
  }
  /**
   Whether each candidate directory has a module folder whose bin belongs on PATH.
   */
  const hasModules = await Promise.all(candidates.map(async function modulesPresent(directory: string,): Promise<boolean> {
    /**
     Metadata of this directory's module folder, when it exists.
     */
    const modules = await stat(
      join(
        directory,
        'node_modules',
      ),
      { throwIfNoEntry: false, },
    );
    return (modules !== undefined)
      && ((directory === root) || modules.isDirectory());
  },),);
  /**
   Local tool bins precede ancestor and system bins in lookup order.
   */
  const directories: string[] = [];
  for (const [index, directory,] of candidates.entries()) {
    if (hasModules[index] !== true) {
      continue;
    }
    directories.push(join(
      directory,
      'node_modules',
      '.bin',
    ),);
  }
  directories.push(inherited[pathKey] ?? '',);
  return { [pathKey]: directories.join(delimiter,), };
}
