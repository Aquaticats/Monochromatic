/**
 Reads the text a file holds before a tool call changes it.
 
 Judging a change needs the file as it stands:
 an edit's own new text says nothing about the violation an older line already
 holds,
 and a rewrite that keeps one is only a repair if the file really held it.
 A file that does not exist yet holds no text,
 and a file that cannot be read is treated the same way,
 so a change to it is judged against nothing rather than against a guess.
 A file larger than {@link GUARD_FILE_READ_MAX_BYTES} is not read at all,
 so the call that changes it goes through unjudged
 with one line naming the file, its size and the bound.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type GuardFileRead,
  readGuardFileText,
} from './guard-file-read.ts';

//region Logging

/**
 Logger root for the literal-`rm`-path guard.
 */
const parentLogger = tagged({ tag: 'literal-rm-paths', },);

//endregion Logging

//region Reads

/**
 Reads the text a file holds now, and reports when reading it stopped short.
 
 @param path - absolute path of the file a call changes
 
 @returns the file's whole text, or that it is missing, unreadable or past the read bound
 
 @example
 ```ts
 await textBeforeAFileChange({ path: '/repo/clean.sh', });
 ```
 */
async function textBeforeAFileChange({ path, }: { readonly path: string; },): Promise<GuardFileRead> {
  /**
   What reading the file found, which the caller judges against.
   */
  const read = await readGuardFileText({ path, },);
  if (read.outcome !== 'unreadable')
    return read;
  /**
   Function-tagged logger reporting a file whose earlier text is unknown.
   */
  const innerLogger = tagged({
    tag: textBeforeAFileChange.name,
    l: parentLogger,
  },);
  innerLogger.debug(
    `text before the change not read, judging against empty text: ${path}: ${caughtValueText(read.cause,)}`,
  );
  return read;
}

//endregion Reads

export { textBeforeAFileChange, };
