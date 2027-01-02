/**
 Runs one bounded POSIX shell script on the Mac for the UTM base: the drive
 check, the build script and starting the base are all one such call.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runOnHost, } from '../hosts/index.ts';

//region Host script

/**
 Runs one bounded POSIX shell script on the Mac.

 @param alias - SSH alias of the Mac

 @param script - script text

 @param deadlineMs - milliseconds the call may take

 @returns what the script printed

 @throws Error when the script ended nonzero

 @example
 ```ts
 const printed = await runMacScript({ alias: 'm1', script: 'printf YES' });
 ```
 */
export async function runMacScript({
  alias,
  deadlineMs = 600_000,
  script,
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly script: string;
},): Promise<string> {
  /**
   Answer of the call.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`script on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  return answer.stdout;
}

//endregion Host script
