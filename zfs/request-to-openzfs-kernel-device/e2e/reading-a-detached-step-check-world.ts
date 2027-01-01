// Reading files and process questions for the detached-step check's world.
//
// What:  tells a missing path from another failure, reads one text file or empty text, reads whether a value is a
//        signal name, tells whether a process number still runs, and waits bounded for a marker file.

import { readFile, } from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

//region Constants

/**
 How long a check waits for a marker file the guest writes.
 */
const MARKER_LOOKS = 100;

/**
 Pause between two looks for a marker or a process.
 */
const LOOK_PAUSE_MS = 50;

//endregion Constants

//region Reading files and process questions

/**
 Whether a caught value says a path is not there.

 @param error - caught value

 @returns whether its code is `ENOENT`

 @example
 ```ts
 isMissingPathError(Object.assign(new Error('gone'), { code: 'ENOENT' })); // true
 ```
 */
function isMissingPathError(error: unknown,): boolean {
  return Error.isError(error,) && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Whether a value is a signal name Node can report.

 @param value - close event's second argument

 @returns whether it is a signal name

 @example
 ```ts
 isSignalName('SIGTERM'); // true
 ```
 */
export function isSignalName(value: unknown,): value is NodeJS.Signals {
  return (typeof value) === 'string';
}

/**
 Reads one text file, answering empty text when it is not there.

 @param path - file to read

 @returns its text, or empty text when absent

 @example
 ```ts
 await textFileOf('/no/such/file'); // ''
 ```
 */
export async function textFileOf(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (isMissingPathError(error,))
      return '';
    throw error;
  }
}

/**
 Whether a process number still names a running process.

 @param pid - process number to check

 @returns whether it is alive

 @example
 ```ts
 isProcessAlive(process.pid); // true
 ```
 */
export function isProcessAlive(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ESRCH'))
      return false;
    throw error;
  }
}

/**
 Waits for a marker file to hold text, bounded by {@link MARKER_LOOKS} looks.

 @param marker - file path the guest writes once it starts

 @returns whether the marker appeared in time

 @example
 ```ts
 await markerAppeared('/tmp/marker'); // false while nothing wrote it
 ```
 */
export async function markerAppeared(marker: string,): Promise<boolean> {
  for (let looked = 0; looked < MARKER_LOOKS; looked += 1) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time for the marker
    if ((await textFileOf(marker,)).length > 0)
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one look at a time for the marker
    await delay(LOOK_PAUSE_MS,);
  }
  return false;
}

//endregion Reading files and process questions
