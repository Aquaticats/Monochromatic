// Reading one downloaded share log for the last check, with a marker for its absence.

import {
  readFile,
} from 'node:fs/promises';

//region Reading one log

/**
 The text a missing log file leaves, a symbol so no real log can equal it.

 Used where a share's log artifact is absent: the check job must name that share missing instead of reading empty text.
 */
export const NO_LOG_TEXT: unique symbol = Symbol('missing share log file text');

/**
 Read one share's log, or a missing share's reason.

 @param path - the log file path

 @returns the log text, or no text when absent

 @example
 ```ts
 await optionalLogOf('/work/suite-logs/suite-share-0/step10-suite.log');
 ```
 */
export async function optionalLogOf(path: string,): Promise<string | typeof NO_LOG_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    console.log(`zfs add suite: no log at ${path}: ${String(error,)}`);
    return NO_LOG_TEXT;
  }
}

//endregion Reading one log
