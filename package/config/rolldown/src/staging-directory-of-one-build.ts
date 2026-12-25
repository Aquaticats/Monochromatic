/**
 Names the directory one build writes into before its files are renamed into the output directory, and removes what
 builds that were stopped left in theirs.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  readdir,
  rm,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Words appended to the output directory's own name to start the name of a staging directory.
 */
const STAGING_DIRECTORY_SUFFIX = '.building';

/**
 Signal that sends nothing and only reports whether a process is there.
 */
const ASKS_WHETHER_A_PROCESS_IS_THERE = 0;

/**
 What that question reports for a process that has ended.
 */
const NO_SUCH_PROCESS_CODES: ReadonlySet<string> = new Set(['ESRCH',],);

/**
 Base a process's number is written in.
 */
const DECIMAL = 10;

/**
 What the question reports for a process that is there and may not be signalled.
 */
const REFUSED_CODES: ReadonlySet<string> = new Set(['EPERM',],);

/**
 Start of the name of every staging directory of one output directory.

 The leading dot hides it from the file patterns that list built files.

 @param finalDirectory - Directory the build's files are reachable at when it settles

 @returns Words every such name begins with
 */
function stagingNameStart({ finalDirectory, }: {
  readonly finalDirectory: string;
},): string {
  return `.${basename(finalDirectory,)}${STAGING_DIRECTORY_SUFFIX}`;
}

/**
 A directory for one build to write into before its files are renamed into the output directory.

 It is the output directory's sibling, because a rename only replaces a name without a moment of
 absence inside one filesystem, and a sibling always shares one.
 Each call names another: the building process, then a part of its own.
 So no build clears or moves what another staged, neither a sibling config of the same run nor a second run of the same
 package at the same time.
 The process is named so that what a build left when it was stopped can be told from what a running one holds
 ({@link removeStagingOfEndedBuilds}).

 @param finalDirectory - Directory the build's files are reachable at when it settles

 @returns Sibling staging directory, hidden by its leading dot

 @example
 ```ts
 stagingDirectoryFor({ finalDirectory: '/repo/package/x/dist/final/node' });
 // '/repo/package/x/dist/final/.node.building-4711-<random UUID>'
 ```
 */
export function stagingDirectoryFor({ finalDirectory, }: {
  readonly finalDirectory: string;
},): string {
  return join(
    dirname(finalDirectory,),
    `${stagingNameStart({ finalDirectory, },)}-${String(process.pid,)}-${randomUUID()}`,
  );
}

/**
 Whether a process is still there.

 @param processId - Process asked about

 @returns Whether it is; a process of another user, which refuses the question, is

 @throws Error what the question raised, when it says neither
 */
function isProcessThere({ processId, }: {
  readonly processId: number;
},): boolean {
  try {
    process.kill(
      processId,
      ASKS_WHETHER_A_PROCESS_IS_THERE,
    );
    return true;
  }
  catch (error) {
    if (errorCodeIn({
      error,
      codes: NO_SUCH_PROCESS_CODES,
    },))
      return false;
    if (errorCodeIn({
      error,
      codes: REFUSED_CODES,
    },))
      return true;
    throw error;
  }
}

/**
 Remove what builds of this output directory left staged when they were stopped before they could move it.

 A staging directory whose process is still there belongs to a build that may be running, and stays.
 A process number is only known where it was given: a build in a container or virtual machine that shares the checkout
 can be taken for ended, and then fails on its rename as two builds in one folder did, which running it again mends.
 A name with no process in it is from before each build staged in a directory of its own.

 @param finalDirectory - Output directory whose staging siblings are read

 @example
 ```ts
 await removeStagingOfEndedBuilds({ finalDirectory: '/repo/package/x/dist/final/node' });
 ```
 */
export async function removeStagingOfEndedBuilds({ finalDirectory, }: {
  readonly finalDirectory: string;
},): Promise<void> {
  /**
   Directory the output directory and its staging siblings are in.
   */
  const parent = dirname(finalDirectory,);
  /**
   Start of every staging name of this output directory.
   */
  const start = stagingNameStart({ finalDirectory, },);
  /**
   Names of staging directories no running build holds.
   */
  const ended = (await readdir(parent,)).filter(function isLeftByAnEndedBuild(name: string,): boolean {
    if (name === start)
      return true;
    if (!name.startsWith(`${start}-`,))
      return false;
    /**
     Process that staged there, which the name goes on with.
     */
    const processId = Number.parseInt(
      name.slice(`${start}-`.length,),
      DECIMAL,
    );
    return !isProcessThere({ processId, },);
  },);
  await Promise.all(ended.map(async function removeOne(name: string,): Promise<void> {
    await rm(
      join(
        parent,
        name,
      ),
      {
        force: true,
        recursive: true,
      },
    );
  },),);
}
