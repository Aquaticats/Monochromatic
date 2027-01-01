import {
  glob,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Pack directory discovery

/**
 Directories holding packed npm tarballs.

 Reads `NPM_PACK_DIR` when set; otherwise looks for `changeset-pack-*` directories under `RUNNER_TEMP`, which the
 changesets pack action writes.

 @returns One directory per pack run.

 @throws Error when neither variable names a directory or no changeset pack directory exists.

 @example
 ```ts
 await packDirectories();
 ```
 */
export async function packDirectories(): Promise<readonly string[]> {
  /**
   Explicit pack destination used by the targeted npm publish workflow and local checks.
   */
  const explicit = process.env
    .NPM_PACK_DIR;
  if ((explicit !== undefined) && (explicit !== ''))
    return [explicit,];
  /**
   GitHub Actions temporary directory holding changesets pack output.
   */
  const runnerTemp = process.env
    .RUNNER_TEMP;
  if ((runnerTemp === undefined) || (runnerTemp === ''))
    throw new Error('No packed tarball directory named: set NPM_PACK_DIR to a directory of .tgz files or RUNNER_TEMP to a directory holding changeset-pack-* directories');
  /**
   Entries under the runner temporary directory.
   */
  const entries = await readdir(
    runnerTemp,
    { withFileTypes: true, },
  );
  /**
   Directories the changesets pack action wrote.
   */
  const directories = entries
    .filter(function isChangesetPack(entry,) {
      if (!entry.isDirectory())
        return false;
      return entry
        .name
        .startsWith('changeset-pack-',);
    },)
    .map(function toPath(entry,) {
      return join(
        runnerTemp,
        entry.name,
      );
    },);
  if (directories.length === 0)
    throw new Error(`No changeset-pack-* directory under ${runnerTemp}; packed tarballs could not be checked`);
  return directories;
}

/**
 Lists every tarball in the given pack directories.

 @param directories - Directories holding packed `.tgz` files.

 @returns Absolute tarball paths in directory order.

 @throws Error when one directory holds no `.tgz` file.

 @example
 ```ts
 await tarballsIn({ directories: await packDirectories() });
 ```
 */
export async function tarballsIn({ directories, }: { readonly directories: readonly string[]; },): Promise<readonly string[]> {
  /**
   Absolute tarball paths per pack directory.
   */
  const groups = await Promise.all(directories.map(async function tarballsUnder(directory,) {
    /**
     Tarballs under this pack directory.
     */
    const matches = await Array.fromAsync(glob(
      '**/*.tgz',
      { cwd: directory, },
    ),);
    if (matches.length === 0)
      throw new Error(`No .tgz file under ${directory}; nothing was checked`);
    return matches.map(function toTarball(match,) {
      return join(
        directory,
        match,
      );
    },);
  },),);
  return groups.flat();
}

//endregion Pack directory discovery
