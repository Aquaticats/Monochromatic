/**
 The file `--write-machine-name` names: its folder is checked and an older file
 removed before anything is rented, the machine's name is written beside it and
 renamed into place once `exec` can reach the machine, and it is removed once
 the machine is gone.

 @module
 */

import {
  constants,
  type Stats,
} from 'node:fs';
import {
  access,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';

//region Preflight

/**
 Reads one folder's metadata, saying an unreadable folder as the option needs.

 @param folder - folder whose metadata is read

 @returns the folder's metadata

 @throws Error when the folder cannot be read
 */
async function folderStatsOf(folder: string,): Promise<Stats> {
  try {
    return await stat(folder,);
  }
  catch (error: unknown) {
    throw new Error(
      `run-commit --write-machine-name needs a folder that exists, and '${folder}' cannot be read: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Resolves the machine-name file's path, checks its folder exists and is
 writable, and removes a file an earlier run left there.

 @param file - path the caller named

 @param root - folder a relative path starts in

 @returns the absolute path

 @throws Error when the folder does not exist, is not a folder or may not be written, or the older file cannot be removed

 @example
 ```ts
 const path = await prepareMachineNameFile({ file: 'machine-name.txt', root: process.cwd() });
 ```
 */
export async function prepareMachineNameFile({
  file,
  root,
}: {
  readonly file: string;
  readonly root: string;
},): Promise<string> {
  /**
   Absolute path of the file the run writes.
   */
  const path = resolve(
    root,
    file,
  );
  /**
   Folder that holds the file.
   */
  const folder = dirname(path,);
  /**
   Metadata of the folder.
   */
  const found = await folderStatsOf(folder,);
  if (!found.isDirectory())
    throw new Error(`run-commit --write-machine-name needs a folder that exists, and '${folder}' is not a folder`,);
  try {
    await access(
      folder,
      constants.W_OK | constants.X_OK,
    );
  }
  catch (error: unknown) {
    throw new Error(
      `run-commit --write-machine-name needs a folder it may write, and '${folder}' may not be written`,
      { cause: error, },
    );
  }
  try {
    await rm(
      path,
      { force: true, },
    );
  }
  catch (error: unknown) {
    throw new Error(
      `run-commit --write-machine-name could not remove the file left at '${path}': ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
  return path;
}

//endregion Preflight

//region Writing and removal

/**
 Publishes the machine's name at the file's path by a rename of a hidden file
 written beside it, so a reader sees either no file or the whole name.

 @param file - absolute path from {@link prepareMachineNameFile}, or absent

 @param name - machine name `mvm exec` takes, written without a trailing newline

 @example
 ```ts
 await writeMachineNameFile({ file: '/work/machine-name.txt', name: 'work-e01234567' });
 ```
 */
export async function writeMachineNameFile({
  file,
  name,
}: {
  readonly file?: string;
  readonly name: string;
},): Promise<void> {
  if (file === undefined)
    return;
  await writeCacheFileIntoPlace({
    destPath: file,
    async write(temporary,) {
      await writeFile(
        temporary,
        name,
        'utf8',
      );
    },
  },);
}

/**
 Removes the machine-name file once its machine is gone.

 @param file - absolute path from {@link prepareMachineNameFile}, or absent

 @example
 ```ts
 await removeMachineNameFile('/work/machine-name.txt');
 ```
 */
export async function removeMachineNameFile(file?: string,): Promise<void> {
  if (file === undefined)
    return;
  await rm(
    file,
    { force: true, },
  );
}

//endregion Writing and removal
