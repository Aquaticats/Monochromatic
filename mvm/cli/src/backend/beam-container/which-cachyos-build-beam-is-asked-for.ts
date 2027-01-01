/**
 Which build of the plain CachyOS image a create on this computer asks Beam for,
 so that no image older than {@link STORED_IMAGE_LIFETIME_MS} is used.

 Beam answers a Containerfile it has seen with the image it already holds, and
 names no time for it. So each new image gets a Containerfile of its own, told
 apart by the time mvm first asked for it, and this computer remembers that time.

 The folder holds one numbered folder for each image ever asked for; the highest
 number is the current one. A number is taken by renaming a whole folder into
 place, which fails when another command took it first, so two creates at the
 same moment ask Beam for one image without a lock. The record says when the
 image was asked for, never that a build ended well: every create still asks
 Beam, which builds what a failed or killed build left unmade. The age is counted
 from the first ask, so it is never less than the image's real age.

 Older folders stay: each holds the ID of an image that stays at Beam.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { STORED_IMAGE_LIFETIME_MS, } from '../stored-cloud-images/index.ts';

//region Constants

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 File in a numbered folder saying what was asked for and what Beam answered.
 */
const RECORD_NAME = 'ask.json';

/**
 What reading a record gives when it cannot be used.
 */
const NO_RECORD: unique symbol = Symbol('no usable record of a CachyOS image build at Beam',);

//endregion Constants

//region Shapes

/**
 One image a create asks Beam for.

 @example
 ```ts
 const ask: BeamImageAsk = { folder: '/home/me/.cache/mvm/asks/1', askedAtMs: Date.now(), imageId: '' };
 ```
 */
export type BeamImageAsk = {
  /**
   Numbered folder of this image, where its Containerfile and record stand.
   */
  readonly folder: string;
  /**
   When mvm first asked Beam for it, in milliseconds since the Unix epoch.
   */
  readonly askedAtMs: number;
  /**
   Beam's ID of it, or empty text when no answer of Beam's was recorded yet.
   */
  readonly imageId: string;
};

//endregion Shapes

//region Records

/**
 Writes a numbered folder's record whole, by a rename.

 @param folder - folder the record stands in

 @param askedAtMs - when the image was first asked for

 @param seenAtMs - latest time this computer's clock was seen with this image

 @param imageId - Beam's ID, or empty text before Beam answered

 @example
 ```ts
 await writeRecord({ folder, askedAtMs: Date.now(), seenAtMs: Date.now(), imageId: '' });
 ```
 */
async function writeRecord({
  askedAtMs,
  folder,
  imageId,
  seenAtMs,
}: {
  readonly folder: string;
  readonly askedAtMs: number;
  readonly seenAtMs: number;
  readonly imageId: string;
},): Promise<void> {
  /**
   Name the whole record is written under before it moves into place.
   */
  const staged = join(
    folder,
    `.${RECORD_NAME}-${randomUUID()}`,
  );
  await writeFile(
    staged,
    JSON.stringify({
      askedAtMs,
      imageId,
      seenAtMs,
    },),
  );
  await rename(
    staged,
    join(
      folder,
      RECORD_NAME,
    ),
  );
}

/**
 Reads a numbered folder's record and says whether a create may use its image.

 The clock is read after the record, so a record another create wrote a moment
 ago is never from the future. A time in the record that is later than the clock
 means the clock was set back or the record is wrong, and the image's age is
 then unknown.

 @param folder - numbered folder

 @returns the ask while its image may be used, or {@link NO_RECORD}

 @example
 ```ts
 const ask = await usableAsk('/home/me/.cache/mvm/asks/1');
 ```
 */
async function usableAsk(folder: string,): Promise<BeamImageAsk | typeof NO_RECORD> {
  /**
   Logger of this read.
   */
  const rl = tagged({
    tag: usableAsk.name,
    l,
  },);
  try {
    /**
     Parsed record.
     */
    const record: unknown = JSON.parse(await readFile(
      join(
        folder,
        RECORD_NAME,
      ),
      'utf8',
    ),);
    if (isRecord(record,)) {
      /**
       The three fields a whole record holds.
       */
      const {
        askedAtMs,
        imageId,
        seenAtMs,
      } = record;
      /**
       Time the age is counted at.
       */
      const nowMs = Date.now();
      if (((typeof askedAtMs) === 'number')
        && ((typeof seenAtMs) === 'number')
        && ((typeof imageId) === 'string')
        && (askedAtMs <= nowMs)
        && (seenAtMs <= nowMs)
        && ((nowMs - askedAtMs) < STORED_IMAGE_LIFETIME_MS)) {
        return {
          askedAtMs,
          folder,
          imageId,
        };
      }
    }
    rl.debug(`the record in ${folder} names no image that may be used now`,);
  }
  catch (error) {
    rl.debug(`the record in ${folder} cannot be read: ${caughtValueText(error,)}`,);
  }
  return NO_RECORD;
}

//endregion Records

//region Asks

/**
 Takes one number for a new image, unless another command holds it already.

 @param askFolder - folder of all numbered folders

 @param number - number to take

 @returns the new ask, or {@link NO_RECORD} when the number is taken

 @throws Error when the folder cannot be written

 @example
 ```ts
 const ask = await takeNumber({ askFolder, number: 2 });
 ```
 */
async function takeNumber({
  askFolder,
  number,
}: {
  readonly askFolder: string;
  readonly number: number;
},): Promise<BeamImageAsk | typeof NO_RECORD> {
  /**
   Folder made whole before it takes the number.
   */
  const staged = join(
    askFolder,
    `.staged-${randomUUID()}`,
  );
  /**
   Time of this ask.
   */
  const askedAtMs = Date.now();
  await mkdir(staged,);
  await writeRecord({
    askedAtMs,
    folder: staged,
    imageId: '',
    seenAtMs: askedAtMs,
  },);
  /**
   Where the folder stands once the number is this command's.
   */
  const folder = join(
    askFolder,
    String(number,),
  );
  try {
    await rename(
      staged,
      folder,
    );
  }
  catch (error) {
    // Linux answers ENOTEMPTY for a folder that holds files, other systems EEXIST.
    if ((!hasErrorCode({
      code: 'ENOTEMPTY',
      error,
    },)) && (!hasErrorCode({
      code: 'EEXIST',
      error,
    },)))
      throw error;
    tagged({
      tag: takeNumber.name,
      l,
    },)
      .debug(`another command took image ${String(number,)} first: ${caughtValueText(error,)}`,);
    await rm(
      staged,
      {
        force: true,
        recursive: true,
      },
    );
    return NO_RECORD;
  }
  return {
    askedAtMs,
    folder,
    imageId: '',
  };
}

/**
 The image a create asks Beam for now: the one already asked for while it is
 under {@link STORED_IMAGE_LIFETIME_MS} old, and a new one otherwise.

 @param askFolder - folder of all numbered folders, made when missing

 @returns the ask

 @throws Error when the folder cannot be read or written

 @example
 ```ts
 const ask = await currentBeamImageAsk({ askFolder });
 ```
 */
export async function currentBeamImageAsk({ askFolder, }: { readonly askFolder: string; },): Promise<BeamImageAsk> {
  await mkdir(
    askFolder,
    { recursive: true, },
  );
  for (;;) {
    /**
     Highest number taken so far, zero when none is.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look after another command took a number
    const highest = (await readdir(askFolder,)).reduce(
      function higher(
        soFar,
        name,
      ) {
        /**
         The name as a number.
         */
        const number = Number(name,);
        return (Number.isSafeInteger(number,) && (number > soFar)) ? number : soFar;
      },
      0,
    );
    if (highest > 0) {
      /**
       The image the highest number stands for, when it may be used.
       */
      // oxlint-disable-next-line no-await-in-loop -- as the listing before it
      const current = await usableAsk(join(
        askFolder,
        String(highest,),
      ),);
      if (current !== NO_RECORD)
        return current;
    }
    /**
     A new image under the next number, unless another command took it.
     */
    // oxlint-disable-next-line no-await-in-loop -- one take for each look
    const taken = await takeNumber({
      askFolder,
      number: highest + 1,
    },);
    if (taken !== NO_RECORD)
      return taken;
  }
}

/**
 Remembers Beam's answer to an ask and the clock's time now.

 @param ask - what was asked for

 @param imageId - ID Beam answered

 @throws Error when the record cannot be written

 @example
 ```ts
 await recordBeamImageAnswer({ ask, imageId: 'i-1' });
 ```
 */
export async function recordBeamImageAnswer({
  ask,
  imageId,
}: {
  readonly ask: BeamImageAsk;
  readonly imageId: string;
},): Promise<void> {
  await writeRecord({
    askedAtMs: ask.askedAtMs,
    folder: ask.folder,
    imageId,
    seenAtMs: Date.now(),
  },);
}

//endregion Asks
