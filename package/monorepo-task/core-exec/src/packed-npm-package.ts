/**
 The packed file of an npm package and the folder it came from: finding the one tarball, unpacking it, putting its built
 files where the tests load them, and telling whether the files that publish are still the ones the folder holds, for a
 package with a build and for one whose sources pack as they are.

 Imports only `node:` modules and sibling files that do.

 @module
 */

import {
  cp,
  readdir,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import { pathFacts, } from './github-actions-step-support.ts';

/**
 The manifest of a package, which `pnpm pack` rewrites and the pack job's tarball inspection and smoke test check.
 */
const MANIFEST_FILE = 'package.json';

/**
 The license `pnpm pack` copies from the workspace's root into the tarball of a package that holds none of that name.
 */
const LICENSE_FILE = 'LICENSE';

/**
 The files `pnpm pack` puts in a tarball whatever the manifest's `files` says.
 */
const FILES_EVERY_TARBALL_MAY_HOLD: ReadonlySet<string> = new Set([
  MANIFEST_FILE,
  LICENSE_FILE,
  'README.md',
],);

//region Reading folders

/**
 Every regular file under a folder, by its path from that folder. Links are not followed, and a folder named in
 `skipped` is not entered.

 @param folder - Folder to walk

 @param skipped - Folder names to leave out

 @returns Paths from `folder`, sorted

 @example
 ```ts
 const files = await filesUnder({ folder: 'package/a/b', skipped: ['node_modules',], });
 ```
 */
export async function filesUnder(
  {
    folder,
    skipped = [],
  }: {
    readonly folder: string;
    readonly skipped?: readonly string[];
  },
): Promise<readonly string[]> {
  /**
   Files found so far.
   */
  const files: string[] = [];
  /**
   Folders still to read, so the walk needs no recursion.
   */
  const pending: string[] = [folder,];
  for (let current = pending.pop(); current !== undefined; current = pending.pop()) {
    /**
     What this folder holds.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- which folders come next is known only from this one.
    const entries = await readdir(
      current,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       Path of the entry.
       */
      const path = join(
        current,
        entry.name,
      );
      if (entry.isDirectory()) {
        if (!skipped.includes(entry.name,))
          pending.push(path,);
      }
      else if (entry.isFile())
        files.push(relative(
          folder,
          path,
        ),);
    }
  }
  return files.toSorted();
}

//endregion Reading folders

//region The packed file

/**
 The one tarball of a pack folder.

 @param folder - Where `pnpm pack` wrote

 @returns The tarball's path

 @throws {@link Error} When the folder holds none, or more than one

 @example
 ```ts
 const tarball = await onlyTarball('/tmp/npm-pack');
 ```
 */
export async function onlyTarball(folder: string,): Promise<string> {
  /**
   Every tarball of the folder.
   */
  const tarballs = (await readdir(folder,)).filter(function isTarball(name: string,): boolean {
    return name.endsWith('.tgz',);
  },);
  /**
   The first of them, and whether there is another.
   */
  const [tarball, ...others] = tarballs;
  if ((tarball === undefined) || (others.length > 0))
    throw new Error(`${folder} holds ${String(tarballs.length,)} .tgz files; the pack step writes exactly one, and that one is tested and published.`,);
  return join(
    folder,
    tarball,
  );
}

/**
 The entries under `dist/` of an unpacked tarball, which are what the package's tests load.

 @param unpacked - The unpacked `package` folder

 @returns Names under `dist`

 @throws {@link Error} When the tarball holds no built files

 @example
 ```ts
 const entries = await builtEntries('/tmp/x/package'); // ['final']
 ```
 */
export async function builtEntries(unpacked: string,): Promise<readonly string[]> {
  /**
   Where the tarball keeps its built files.
   */
  const built = join(
    unpacked,
    'dist',
  );
  if (!(await pathFacts(built,)).exists)
    throw new Error('The tarball holds no built files under dist/, so nothing here can show that the tests ran against what is published.',);
  /**
   What `dist` holds.
   */
  const entries = await readdir(built,);
  if (entries.length === 0)
    throw new Error('The tarball holds an empty dist/, so nothing here can show that the tests ran against what is published.',);
  return entries;
}

/**
 Replaces the folder's built files with the packed ones, so the tests load the bytes that publish.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @param entries - Names under `dist`

 @example
 ```ts
 await placeBuiltFiles({ unpacked, folder: 'package/a/b', entries: ['final',], });
 ```
 */
export async function placeBuiltFiles(
  {
    unpacked,
    folder,
    entries,
  }: {
    readonly unpacked: string;
    readonly folder: string;
    readonly entries: readonly string[];
  },
): Promise<void> {
  await Promise.all(entries.map(async function place(entry: string,): Promise<void> {
    /**
     Where the tests load this entry from.
     */
    const target = join(
      folder,
      'dist',
      entry,
    );
    await rm(
      target,
      {
        recursive: true,
        force: true,
      },
    );
    await cp(
      join(
        unpacked,
        'dist',
        entry,
      ),
      target,
      { recursive: true, },
    );
  },),);
}

/**
 The files of one entry under `dist/`, by their path from that entry.

 @param path - The entry, a folder or one file

 @returns The folder's files, one empty path for a file, and none for an entry that is not there

 @example
 ```ts
 await filesOfEntry('package/a/b/dist/final');
 ```
 */
async function filesOfEntry(path: string,): Promise<readonly string[]> {
  /**
   What is there.
   */
  const facts = await pathFacts(path,);
  if (!facts.exists)
    return [];
  return facts.isFile ? ['',] : await filesUnder({ folder: path, },);
}

/**
 Which built files of the folder are not the packed ones: changed, gone, or added.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @param entries - Names under `dist`

 @returns One line per file that differs, none when the folder holds exactly the packed bytes

 @example
 ```ts
 const differences = await builtDifferences({ unpacked, folder: 'package/a/b', entries: ['final',], });
 ```
 */
export async function builtDifferences(
  {
    unpacked,
    folder,
    entries,
  }: {
    readonly unpacked: string;
    readonly folder: string;
    readonly entries: readonly string[];
  },
): Promise<readonly string[]> {
  /**
   The differences of each entry.
   */
  const perEntry = await Promise.all(entries.map(async function compare(entry: string,): Promise<readonly string[]> {
    /**
     The packed folder of this entry.
     */
    const packed = join(
      unpacked,
      'dist',
      entry,
    );
    /**
     The folder the tests load it from.
     */
    const loaded = join(
      folder,
      'dist',
      entry,
    );
    /**
     Files of both, by path.
     */
    const [packedFiles, loadedFiles,] = await Promise.all([
      filesOfEntry(packed,),
      filesOfEntry(loaded,),
    ],);
    /**
     How a line names one of them.

     @param file - its path from the entry

     @returns its path from the package folder
     */
    function named(file: string,): string {
      return join(
        'dist',
        entry,
        file,
      );
    }
    /**
     Files the folder holds and the tarball does not.
     */
    const added = loadedFiles
      .filter(function isAdded(file: string,): boolean {
        return !packedFiles.includes(file,);
      },)
      .map(function addedLine(file: string,): string {
        return `${named(file,)} is not in the tarball`;
      },);
    /**
     Files of the tarball that are gone from the folder or hold other bytes.
     */
    const changed = await Promise.all(packedFiles.map(async function compareFile(file: string,): Promise<string> {
      if (!loadedFiles.includes(file,))
        return `${named(file,)} is gone`;
      /**
       Bytes of both.
       */
      const [packedBytes, loadedBytes,] = await Promise.all([
        readFile(join(
          packed,
          file,
        ),),
        readFile(join(
          loaded,
          file,
        ),),
      ],);
      return packedBytes.equals(loadedBytes,) ? '' : `${named(file,)} differs from the tarball's`;
    },),);
    return [
      ...changed.filter(function isDifference(line: string,): boolean {
        return line !== '';
      },),
      ...added,
    ];
  },),);
  return perEntry.flat();
}

//endregion The packed file

//region The packed sources of a package without a build

/**
 Which files of the tarball of a package without a build are not the folder's: other bytes, or not there. Every file but the
 manifest is compared, and the license `pnpm pack` took from the repository's root, which is where this runs, is held against
 that one.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @returns One line per file that differs, none when the folder holds exactly the packed bytes

 @throws {@link Error} When the tarball holds nothing that is the package's own

 @example
 ```ts
 const differences = await sourceDifferences({ unpacked, folder: 'package/a/b', });
 ```
 */
export async function sourceDifferences(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<readonly string[]> {
  /**
   Every file of the tarball.
   */
  const packedFiles = await filesUnder({ folder: unpacked, },);
  if (packedFiles.every(function isAlwaysThere(file: string,): boolean {
    return FILES_EVERY_TARBALL_MAY_HOLD.has(file,);
  },))
    throw new Error('The tarball holds no file of the package beside its manifest, license and README, so nothing here can show that the tests ran against what is published.',);
  /**
   What each file says of itself.
   */
  const lines = await Promise.all(packedFiles.filter(function isNotTheManifest(file: string,): boolean {
    return file !== MANIFEST_FILE;
  },)
    .map(async function compare(file: string,): Promise<string> {
      /**
       Where the folder holds the file.
       */
      const own = join(
        folder,
        file,
      );
      /**
       Whether the folder holds it.
       */
      const { isFile, } = await pathFacts(own,);
      if ((!isFile) && (file !== LICENSE_FILE))
        return `${file} is gone`;
      /**
       Bytes of the packed file and of the one it came from.
       */
      const [packedBytes, sourceBytes,] = await Promise.all([
        readFile(join(
          unpacked,
          file,
        ),),
        readFile(isFile ? own : LICENSE_FILE,),
      ],);
      return packedBytes.equals(sourceBytes,) ? '' : `${file} differs from the tarball's`;
    },),);
  return lines.filter(function isDifference(line: string,): boolean {
    return line !== '';
  },);
}

//endregion The packed sources of a package without a build
