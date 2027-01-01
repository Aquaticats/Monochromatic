/**
 Lets a case keep a stand-in's answer back until the case has done what it came
 to do meanwhile: send a signal, start a second command. A hold that ended
 after a time would be over before that on a slow computer.

 @module
 */

import {
  access,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { LAST_RESORT_MS, } from './fixture.test-limits-values.ts';

/**
 File in a stand-in's state folder whose presence releases every hold.
 */
const RELEASE_FILE = 'holds-released';

/**
 Milliseconds between two looks for that file.
 */
const LOOK_MS = 20;

/**
 Waits in a stand-in until the case releases its holds. A stand-in the case
 ends with a signal never comes back from this wait.

 @param stateDirectory - stand-in's state folder

 @example
 ```ts
 await heldUntilReleased(stateDirectory,);
 ```
 */
export async function heldUntilReleased(stateDirectory: string,): Promise<void> {
  /**
   When a hold nothing releases gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one look at a time
      await access(join(
        stateDirectory,
        RELEASE_FILE,
      ),);
      return;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(LOOK_MS,);
  }
}

/**
 Releases every hold of one stand-in's state folder, for good.

 @param stateDirectory - stand-in's state folder

 @example
 ```ts
 await releaseStandIns(state,);
 ```
 */
export async function releaseStandIns(stateDirectory: string,): Promise<void> {
  await writeFile(
    join(
      stateDirectory,
      RELEASE_FILE,
    ),
    '',
  );
}
