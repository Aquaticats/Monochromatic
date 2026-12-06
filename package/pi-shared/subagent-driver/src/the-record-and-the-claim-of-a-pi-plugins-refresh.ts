/**
 The record one refresh leaves in the main checkout, and the claim one refresh takes so twenty starts that meet after one merge build
 once.

 A record belongs to one commit: it says which commit the built files were brought to and what each of them held. The claim is an
 ordering and not a safety property, because two refreshes of the same sources write the same bytes
 (`./bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`, "Three things make that safe").

 @module
 */

import {
  createHash,
  randomBytes,
} from 'node:crypto';
import {
  mkdir,
  open,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  type BuiltFilesStamp,
  readsAsBuiltFilesStamp,
} from './built-files-of-the-pi-plugins.ts';

//region Constants

/**
 The folder, below the main checkout, this refresh keeps its record and its claim in. `/.cache/` is ignored by Git.
 */
export const REFRESH_FOLDER_NAME = '.cache';

/**
 The file the record of the last refresh is kept in.
 */
export const STAMP_FILE_NAME = 'pi-plugin-built-files.json';

/**
 The file one refresh claims before it builds anything.
 */
export const CLAIM_FILE_NAME = 'pi-plugin-built-files.claim';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code the operating system gives a file another process holds exclusively, which is the claim being somebody else's.
 */
const ALREADY_HELD_CODE = 'EEXIST';

/**
 Bytes of a random name that keep two writes of the record apart.
 */
const TEMPORARY_NAME_BYTES = 8;

/**
 How long a start waits for another start's refresh before it goes ahead on the files that are there. Seventeen packages built six
 at a time took 3.03 s on 2026-11-30 under this machine's load, so twenty times that is a refresh that will not finish.
 */
export const CLAIM_WAIT_SECONDS = 60;

//endregion Constants

//region The record

/**
 The path the record of the last refresh is kept at.

 @param mainCheckout - the checkout the record belongs to

 @param file - the record's own file name, which a second record of the same checkout keeps under one of its own

 @returns the file's path

 @example
 ```ts
 const path = stampFileIn({ mainCheckout: '/repo', },);
 ```
 */
export function stampFileIn({
  mainCheckout,
  file = STAMP_FILE_NAME,
}: {
  readonly mainCheckout: string
  readonly file?: string
},): string {
  return join(
    mainCheckout,
    REFRESH_FOLDER_NAME,
    file,
  );
}

/**
 What the checkout's record says, or why it says nothing.

 @param mainCheckout - the checkout the record belongs to

 @param file - the record's own file name, which a second record of the same checkout keeps under one of its own

 @returns the record, or the complaint of a record that is there and cannot be read

 @example
 ```ts
 const answer = await stampIn({ mainCheckout: '/repo', },);
 ```
 */
export async function stampIn({
  mainCheckout,
  file = STAMP_FILE_NAME,
}: {
  readonly mainCheckout: string
  readonly file?: string
},): Promise<{
  readonly stamp?: BuiltFilesStamp;
  readonly unreadable?: string;
}> {
  try {
    /**
     What the record file holds, when it holds a record at all.
     */
    const read = readsAsBuiltFilesStamp({
      text: await readFile(
        stampFileIn({
          mainCheckout,
          file,
        },),
        'utf8',
      ),
    },);
    return read.stamp === undefined ? {} : { stamp: read.stamp, };
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      return { unreadable: caughtValueText(error,), };
    }
    // A record that is not there is one this refresh makes again, which is the safe direction.
    return {};
  }
}

/**
 Writes the record of a refresh, by renaming a file of its own into place so a reader never opens half of one.

 @param mainCheckout - the checkout the record belongs to

 @param stamp - the record to keep

 @param file - the record's own file name, which a second record of the same checkout keeps under one of its own

 @example
 ```ts
 await keepTheStamp({ mainCheckout: '/repo', stamp: { head, refreshedAt, files: {}, },);
 ```
 */
export async function keepTheStamp({
  mainCheckout,
  stamp,
  file = STAMP_FILE_NAME,
}: {
  readonly mainCheckout: string;
  readonly stamp: BuiltFilesStamp;
  readonly file?: string;
},): Promise<void> {
  /**
   The folder the record and the claim live in.
   */
  const folder = join(
    mainCheckout,
    REFRESH_FOLDER_NAME,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   A name of this write's own, so two writes never share one.
   */
  const temporary = join(
    folder,
    `${file}.${randomBytes(TEMPORARY_NAME_BYTES,)
      .toString('hex',)}`,
  );
  await writeFile(
    temporary,
    `${JSON.stringify(
      stamp,
      null,
      2,
    )}\n`,
    'utf8',
  );
  await rename(
    temporary,
    stampFileIn({
      mainCheckout,
      file,
    },),
  );
}

//endregion The record

//region The claim

/**
 One start's right to refresh, which is given back by disposing it.

 The claim names the process that holds it and the instant it was taken, so a start that meets it can tell a working holder from one
 that ended without finishing.
 */
export type RefreshClaim = {
  /**
   The claim's file, which disposing removes.
   */
  readonly path: string;

  /**
   Removes the claim.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Claims the right to refresh, or says that another start holds it.

 @param mainCheckout - the checkout a refresh would build in

 @returns the claim to dispose, nothing when another start holds it, or the complaint of a claim that could not be made for another
 reason

 @example
 ```ts
 await using claim = (await claimTheRefresh({ mainCheckout: '/repo', },)).claim;
 ```
 */
export async function claimTheRefresh({ mainCheckout, }: { readonly mainCheckout: string },): Promise<{
  readonly claim?: RefreshClaim;
  readonly held?: true;
  readonly problem?: string;
}> {
  /**
   The folder the record and the claim live in.
   */
  const folder = join(
    mainCheckout,
    REFRESH_FOLDER_NAME,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The claim file, which one start creates and one removes.
   */
  const path = join(
    folder,
    CLAIM_FILE_NAME,
  );
  try {
    /**
     The claim held, which is the file this start created.
     */
    const held = await open(
      path,
      'wx',
    );
    await held.writeFile(
      `${JSON.stringify({
      pid: process.pid,
      startedAt: new Date().toISOString(),
    },)}\n`,
      'utf8',
    );
    await held.close();
    return {
      claim: {
        path,
        [Symbol.asyncDispose]: async function disposeTheClaim(): Promise<void> {
          await releaseTheClaim({ path, },);
        },
      },
    };
  }
  catch (error) {
    if (errorCodeOf(error,) === ALREADY_HELD_CODE) {
      return { held: true, };
    }
    return { problem: caughtValueText(error,), };
  }
}

/**
 Removes a claim file, which is how a claim's own holder and a start that takes over a dead one both end it.

 @param path - the claim file

 @example
 ```ts
 await releaseTheClaim({});
 ```
 */
async function releaseTheClaim({ path, }: { readonly path: string },): Promise<void> {
  await rm(
    path,
    { force: true, },
  );
}

/**
 Removes a claim whose holder has plainly ended, so one crash does not stop every later start from refreshing.

 A claim older than the wait bound is one whose holder died: a refresh it still held would have ended inside that bound, and taking it
 over costs the work twice at worst.

 @param mainCheckout - the checkout a refresh would build in

 @returns whether a claim was taken over, which a start that then loses the race to claim it does not need to know

 @example
 ```ts
 const taken = await removeAClaimNobodyHolds({ mainCheckout: '/repo', },);
 ```
 */
export async function removeAClaimNobodyHolds({ mainCheckout, }: { readonly mainCheckout: string },): Promise<boolean> {
  /**
   The claim file another start holds.
   */
  const path = join(
    mainCheckout,
    REFRESH_FOLDER_NAME,
    CLAIM_FILE_NAME,
  );
  try {
    /**
     What the file's own time says about its holder.
     */
    const held = await stat(path,);
    if ((Date.now() - held.mtimeMs) <= (CLAIM_WAIT_SECONDS * MILLISECONDS_PER_SECOND)) {
      return false;
    }
    await releaseTheClaim({ path, },);
    return true;
  }
  catch (error) {
    // A claim that is not there is one nobody holds, and there is nothing to take over.
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return false;
  }
}

//endregion The claim

//region The fingerprint of a built file

/**
 The fingerprint of a built file, or why it could not be read.

 @param path - the built file

 @returns its fingerprint, which is empty when the file is not there, or the complaint of a file that is there and cannot be read

 @example
 ```ts
 const answer = await fingerprintOf({ path: '/repo/package/x/dist/final/node/index.mjs', },);
 ```
 */
export async function fingerprintOf({ path, }: { readonly path: string },): Promise<{
  readonly fingerprint: string;
  readonly problem?: string;
}> {
  try {
    return { fingerprint: createHash('sha256',)
      .update(await readFile(path,),)
      .digest('hex',), };
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      return {
        fingerprint: '',
        problem: caughtValueText(error,),
      };
    }
    // A file that is not there yet is one this build makes, and its fingerprint differs from every other build's.
    return { fingerprint: '', };
  }
}

//endregion The fingerprint of a built file
