// Staging a built package, verifying its objects name the requested kernel, and replacing the installed
// objects atomically after every check has passed.

import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  missingMarkerObjects,
} from './kernel.ts';
import {
  OBJECT_DIR,
  OBJECT_FILE_MODE,
  OBJECT_NAMES,
  TEMPORARY_DIRECTORY_PREFIX,
  TEMPORARY_ROOT,
} from './limit.ts';

/**
 Creates an empty staging directory outside the installed object folder.

 @param temporaryRoot - the folder to create it under

 @returns the staging directory's path

 @example
 ```ts
 createStageDirectory();
 ```
 */
export async function createStageDirectory({
  temporaryRoot = TEMPORARY_ROOT,
}: Readonly<{
  temporaryRoot?: string;
}> = {},): Promise<string> {
  return await mkdtemp(join(
    temporaryRoot,
    TEMPORARY_DIRECTORY_PREFIX,
  ),);
}

/**
 The folder inside an extracted package that holds the kernel programs.

 @param stageDir - the extraction directory

 @returns the path to `usr/lib/opensnitchd/ebpf` inside it

 @example
 ```ts
 stagedObjectDirectory();
 ```
 */
export function stagedObjectDirectory({
  stageDir,
}: Readonly<{
  stageDir: string;
}>): string {
  return join(
    stageDir,
    OBJECT_DIR.slice(1,),
  );
}

/**
 The staged object names that are missing or do not name the requested kernel.

 @param stageDir - the extraction directory

 @param release - the kernel release the objects must name

 @returns the object names that failed the check

 @example
 ```ts
 missingStagedObjects();
 ```
 */
export async function missingStagedObjects({
  stageDir,
  release,
}: Readonly<{
  stageDir: string;
  release: string;
}>): Promise<readonly string[]> {
  return await missingMarkerObjects({
    objectDir: stagedObjectDirectory({
      stageDir,
    },),
    release,
  },);
}

/**
 The temporary replacement path for one installed object.

 @param objectDir - the installed object folder

 @param name - the object file name

 @returns its temporary path beside the installed file
 */
function replacementPath({
  objectDir,
  name,
}: Readonly<{
  objectDir: string;
  name: string;
}>): string {
  return join(
    objectDir,
    `.${name}.rebuild-new`,
  );
}

/**
 Replaces every installed object with the staged one, keeping the old bytes in memory so a failed rename
 puts the previous program back.

 @param stageDir - the extraction directory

 @param objectDir - the installed object folder

 @throws when a staged object is absent or a replacement fails

 @example
 ```ts
 installStagedObjects();
 ```
 */
export async function installStagedObjects({
  stageDir,
  objectDir = OBJECT_DIR,
}: Readonly<{
  stageDir: string;
  objectDir?: string;
}>): Promise<void> {
  /**
   The folder inside the extracted package holding the objects.
   */
  const stagedDir = stagedObjectDirectory({
    stageDir,
  },);
  await mkdir(
    objectDir,
    {
      recursive: true,
    },
  );
  /**
   The old bytes of every installed object, kept to put back if a replacement fails halfway.
   */
  const previous = new Map<string, Uint8Array>();
  await Promise.all(OBJECT_NAMES.map(async function keepsOld(name: string,) {
    try {
      previous.set(
        name,
        await readFile(join(
          objectDir,
          name,
        ),),
      );
    }
    catch (_error) {
      // A missing old object has nothing to put back.
    }
  },),);
  try {
    await Promise.all(OBJECT_NAMES.map(async function stages(name: string,) {
      /**
       The temporary replacement path beside the installed object.
       */
      const temporaryPath = replacementPath({
        objectDir,
        name,
      },);
      await copyFile(
        join(
          stagedDir,
          name,
        ),
        temporaryPath,
      );
      await chmod(
        temporaryPath,
        OBJECT_FILE_MODE,
      );
    },),);
    await Promise.all(OBJECT_NAMES.map(async function replaces(name: string,) {
      await rename(
        replacementPath({
          objectDir,
          name,
        },),
        join(
          objectDir,
          name,
        ),
      );
    },),);
  }
  catch (error) {
    await Promise.all(OBJECT_NAMES.map(async function removesTemporary(name: string,) {
      try {
        await rm(
          replacementPath({
            objectDir,
            name,
          },),
          {
            force: true,
          },
        );
      }
      catch (_innerError) {
        // The temporary file is already gone or cannot be removed.
      }
    },),);
    await Promise.all(Array.from(previous.entries(),)
      .map(async function restores([name, bytes,]: readonly [
        string,
        Uint8Array,
      ],) {
        try {
          await writeFile(
            join(
              objectDir,
              name,
            ),
            bytes,
          );
        }
        catch (_innerError) {
        // The temporary file is already gone or cannot be removed.
        }
      },),);
    throw error;
  }
}
