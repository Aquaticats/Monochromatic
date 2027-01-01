/**
 What publishes of an npm package, put or found in the package's folder so that its tests run against it: the built files
 of the tarball for a package with a build, and the folder's own files, held to the tarball, for one without.

 @module
 */

import {
  failWith,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  builtDifferences,
  builtEntries,
  placeBuiltFiles,
  sourceDifferences,
} from './packed-npm-package.ts';

/**
 What publishes, as the step holds the folder to it.
 */
type PublishedFiles = {
  /**
   How a line names them.
   */
  readonly named: 'built files' | 'packed files';

  /**
   Which of them the folder no longer holds as the tarball does.
   */
  readonly differences: () => Promise<readonly string[]>;
};

/**
 The built files of a package with a build, put where its tests load them.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @returns How to compare them again

 @throws Error When the tarball holds no built files

 @example
 ```ts
 const published = await placedBuiltFiles({ unpacked, folder, },);
 ```
 */
export async function placedBuiltFiles(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<PublishedFiles> {
  /**
   What the tarball holds under `dist/`.
   */
  const entries = await builtEntries(unpacked,);
  await placeBuiltFiles({
    unpacked,
    folder,
    entries,
  },);
  return {
    named: 'built files',
    differences: async function ofTheBuild(): Promise<readonly string[]> {
      return await builtDifferences({
        unpacked,
        folder,
        entries,
      },);
    },
  };
}

/**
 The sources of a package without a build, which have to be what the folder holds before anything is tested.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @returns How to compare them again

 @throws StepExitError With status 1 when a packed file is not the folder's

 @example
 ```ts
 const published = await sourcesAsPacked({ unpacked, folder, },);
 ```
 */
export async function sourcesAsPacked(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<PublishedFiles> {
  /**
   Which of the folder's files the tarball does not hold as they are.

   @returns one line per such file
   */
  async function differences(): Promise<readonly string[]> {
    return await sourceDifferences({
      unpacked,
      folder,
    },);
  }
  /**
   What differs before any task ran.
   */
  const before = await differences();
  for (const difference of before)
    sayOnStandardError(`::error::Before any task, ${folder}/${difference}, so what would be tested is not what publishes.`,);
  if (before.length > 0)
    failWith({
      message: `::error::${folder} is not what the tarball holds, so nothing is tested and nothing is published.`,
      status: 1,
    },);
  return {
    named: 'packed files',
    differences,
  };
}
