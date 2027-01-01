/**
 The mark of the computer a provider record was written on, so a record copied
 from another computer is never acted on here: another computer's process numbers
 and start times mean nothing on this one.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { hostname, } from 'node:os';

/**
 Reads this computer's stable mark, from `/etc/machine-id` or the host name when
 that file cannot be read.

 @returns a non-empty mark naming this computer

 @example
 ```ts
 const mark = await computerMark();
 ```
 */
export async function computerMark(): Promise<string> {
  try {
    /**
     Text of the machine id file.
     */
    const text = await readFile(
      '/etc/machine-id',
      'utf8',
    );
    /**
     Trimmed machine id.
     */
    const id = text.trim();
    if (id !== '')
      return id;
  }
  catch (error: unknown) {
    // A platform without /etc/machine-id falls back to the host name below.
    if (!(Error.isError(error,)))
      throw error;
  }
  return hostname();
}
