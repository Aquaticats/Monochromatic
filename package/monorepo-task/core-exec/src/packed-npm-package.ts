/**
 The packed file of an npm package and the folder it came from: finding the one tarball, unpacking it, putting its built
 files where the tests load them, and telling whether those files are still the packed ones.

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

import {
  pathFacts,
  runProgramOrEnd,
} from './github-actions-step-support.ts';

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
 Unpacks a tarball of `pnpm pack`.

 @param tarball - The tarball

 @param into - Folder to unpack it in

 @returns The unpacked package, which such a tarball keeps under `package/`

 @throws {@link StepExitError} With tar's status when it cannot unpack it

 @example
 ```ts
 const unpacked = await unpackTarball({ tarball: '/tmp/out/a.tgz', into: '/tmp/unpack', });
 ```
 */
export async function unpackTarball(
  {
    tarball,
    into,
  }: {
    readonly tarball: string;
    readonly into: string;
  },
): Promise<string> {
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      tarball,
      '--directory',
      into,
    ],
    cwd: process.cwd(),
  },);
  return join(
    into,
    'package',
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

 @param onlyPacked - Whether to pass over files the folder holds beside the packed ones, for a package whose manifest
 leaves built files out of its tarball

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
    onlyPacked = false,
  }: {
    readonly unpacked: string;
    readonly folder: string;
    readonly entries: readonly string[];
    readonly onlyPacked?: boolean;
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
        return (!onlyPacked) && (!packedFiles.includes(file,));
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
