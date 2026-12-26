/**
 Files of `/proc`.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ABSENT,
  found,
  type Found,
} from './found.ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'sudo-request-notice', },);

/**
 Reads one file about a process.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the process

 @param file - name of the file in the folder of the process

 @returns its text; absent when the process has ended or the file may not be read

 @example
 ```ts
 await processFile({ procFolder: '/proc', process: 1, file: 'comm', },);
 ```
 */
export async function processFile({
  procFolder,
  process,
  file,
}: {
  readonly procFolder: string;
  readonly process: number;
  readonly file: string;
},): Promise<Found<string>> {
  try {
    return found(await readFile(
      join(
        procFolder,
        String(process,),
        file,
      ),
      'utf8',
    ),);
  }
  catch (error: unknown) {
    // A process may end between any two reads, and every caller has an answer for one that is gone.
    l.debug(`${file} of process ${String(process,)} cannot be read: ${caughtValueText(error,)}`,);
    return ABSENT;
  }
}
