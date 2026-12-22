/**
 Runtime dependency entries declared by a package manifest, for staging packages
 whose shipped files import packages their built entry does not import.
 */

import {
  runtimeDependencies,
} from './package-manifest-dependencies.ts';

/**
 One installed package waiting to be staged with its source folder.

 @example
 ```ts
 const entries = await declaredPackageDependencyEntries('/repo/package/demo/cli');
 ```
 */
export type DeclaredPackageDependencyEntry = {
  readonly name: string;
  readonly fromDirectory: string;
  readonly optional: boolean;
};

/**
 Builds staging entries for a package's declared runtime dependencies.

 @param packageDirectory - package folder whose manifest names the dependencies,
   or absent when only imported packages should be staged

 @returns dependency entries in manifest order, or an empty list

 @example
 ```ts
 const entries = await declaredPackageDependencyEntries('/repo/package/demo/cli');
 ```
 */
export async function declaredPackageDependencyEntries(
  packageDirectory?: string,
): Promise<readonly DeclaredPackageDependencyEntry[]> {
  /**
   Package folder to read dependencies from, when requested.
   */
  const directory = packageDirectory;
  if (directory === undefined)
    return [];
  /**
   Declared runtime dependencies of that package.
   */
  const dependencies = await runtimeDependencies(directory,);
  return dependencies.map(function toStagingEntry(dependency,): DeclaredPackageDependencyEntry {
    return {
      name: dependency.name,
      fromDirectory: directory,
      optional: dependency.optional,
    };
  },);
}
