/**
 Resolving installed packages from Node's `node_modules` lookup order and
 copying their trees into the staged bin folder.
 */

import {
  cp,
  mkdir,
  readFile,
  realpath,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import { RecordingEnvironmentError, } from './errors.ts';

/**
 Parent directory of a folder, or empty text at the filesystem root.

 @param directory - folder being walked

 @returns parent path, or empty text at the root

 @example
 ```ts
 const root = parentDirectoryOrEmpty('/repo');
 ```
 */
export function parentDirectoryOrEmpty(directory: string,): string {
  /**
   Parent folder one level above.
   */
  const parent = dirname(directory,);
  return parent === directory ? '' : parent;
}

/**
 Checks whether a package manifest exists in a folder.

 @param directory - candidate package directory

 @returns whether it holds a package.json

 @example
 ```ts
 const present = await hasPackageManifest('/repo/package/demo/cli');
 ```
 */
export async function hasPackageManifest(directory: string,): Promise<boolean> {
  try {
    await readFile(
      join(
        directory,
        'package.json',
      ),
      'utf8',
    );
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Resolves an installed package folder using Node's `node_modules` lookup
 order, dereferencing pnpm's link into the package directory.

 @param name - package name

 @param fromDirectory - folder whose `node_modules` and ancestors are searched

 @returns real path of the installed package folder

 @throws RecordingEnvironmentError when the package is not installed

 @example
 ```ts
 const directory = await resolveInstalledPackage({ name: 'rolldown', fromDirectory: '/repo' });
 ```
 */
export async function resolveInstalledPackage({
  name,
  fromDirectory,
}: {
  readonly name: string;
  readonly fromDirectory: string;
},): Promise<string> {
  /**
   Folder being searched and each of its ancestors.
   */
  for (
    let current = resolve(fromDirectory,);
    current !== '';
    current = parentDirectoryOrEmpty(current,)
  ) {
    /**
     Candidate package folder under this ancestor's node_modules.
     */
    const candidate = join(
      current,
      'node_modules',
      ...name.split('/',),
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each parent depends on the previous folder.
    if (await hasPackageManifest(candidate,)) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- resolves the matching package.
      return await realpath(candidate,);
    }
  }
  throw new RecordingEnvironmentError(
    `built CLI imports package "${name}", which is not installed from ${fromDirectory}`,
  );
}

/**
 Copies one installed package into the staged `node_modules`, without nested
 `node_modules` folders and with symlinks materialized as files.

 @param sourceDirectory - real path of the installed package

 @param destinationDirectory - staged package folder

 @example
 ```ts
 await copyPackageTree({ sourceDirectory: '/installed/dep', destinationDirectory: '/staged/dep' });
 ```
 */
export async function copyPackageTree({
  sourceDirectory,
  destinationDirectory,
}: {
  readonly sourceDirectory: string;
  readonly destinationDirectory: string;
},): Promise<void> {
  await mkdir(
    destinationDirectory,
    { recursive: true, },
  );
  await cp(
    sourceDirectory,
    destinationDirectory,
    {
      recursive: true,
      dereference: true,
      filter(sourcePath,) {
        /**
         Path of the source entry relative to its package folder.
         */
        const inside = relative(
          sourceDirectory,
          sourcePath,
        );
        return (inside === '')
          || (!inside.split(sep,)
            .includes('node_modules',));
      },
    },
  );
}

/**
 Sentinel returned when an optional dependency is not installed.
 */
export const SKIPPED_OPTIONAL_PACKAGE: unique symbol = Symbol('optional package was not installed',);

/**
 Resolves one pending package, skipping an absent optional dependency.

 @param entry - pending package entry

 @returns real installed folder, or {@link SKIPPED_OPTIONAL_PACKAGE}

 @example
 ```ts
 const found = await installedPackageOrSkip({ name: 'demo', fromDirectory: '/repo', optional: false });
 ```
 */
export async function installedPackageOrSkip(entry: {
  readonly name: string;
  readonly fromDirectory: string;
  readonly optional: boolean;
},): Promise<string | typeof SKIPPED_OPTIONAL_PACKAGE> {
  try {
    return await resolveInstalledPackage({
      name: entry.name,
      fromDirectory: entry.fromDirectory,
    },);
  }
  catch (error) {
    if (entry.optional)
      return SKIPPED_OPTIONAL_PACKAGE;
    throw error;
  }
}
