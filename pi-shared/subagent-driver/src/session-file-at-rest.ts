/**
 The session file a run leaves behind, masked once the run is over, and a resumed session masked before Pi reads it.

 Pi writes every message it keeps through its own hooks, which this package's extension masks before Pi keeps them, so this step
 should find nothing to do for a new run. It exists for what no hook reaches: an entry an extension wrote, a compaction or branch
 summary Pi appended itself, and a session a run resumed from before this masking existed. Masking the file at rest is the one
 boundary every entry of it passes, whatever wrote it.

 The masked text goes to a file of its own beside the session and is renamed over it, and only while the path still names the file
 that was read: an entry another command appended in between is read and masked on the next turn, not dropped.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import {
  isAFileThisRunMayRewrite,
  type SessionFileThisRunMayRewrite,
} from './a-session-file-this-run-may-rewrite.ts';
import { textOfAnOrdinaryFile, } from './ordinary-file-opened-without-waiting.ts';
import {
  type FileWriterAnswer,
  replaceAFileWithItsMaskedText,
} from './replacing-a-file-only-if-it-is-the-one-that-was-read.ts';
import type { TextMasking, } from './secret-value-masking.ts';
import {
  type SessionTextForAFolder,
  sessionTextForTheFolder,
} from './the-folder-a-resumed-session-works-in.ts';
import {
  type DroppedFromASessionTail,
  wholeSessionTailOf,
} from './the-tail-of-a-session-a-run-resumes.ts';

//region Constants

/**
 The mode a session file has, and the one a copy of it keeps.
 */
const PRIVATE_FILE_MODE = 0o600;

//endregion Constants

//region What it found

/**
 What masking a session found: the three answers every place a value is kept has.
 */
export type MaskedSessionAtRest =
  | { readonly outcome: 'rewritten' }
  // The file was there and held no value, so nothing was written.
    | { readonly outcome: 'nothing-to-do' }
  // No ordinary file is at that path, which is what a session Pi never wrote is.
    | { readonly outcome: 'absent' }
  // The file still holds what Pi wrote, and this says why.
    | {
      readonly outcome: 'unmasked';
      readonly problem: string;
    };

//endregion What it found

//region Masking it

/**
 A file a caller named that this run never made, which no rewrite is allowed to touch.
 */
export class SessionFileNotThisRunsError extends Error {
  /**
   The file, for a reader who has to see which one it was.

   @param path - the file the caller named
   */
  constructor({ path, }: { readonly path: string },) {
    super(`the session file ${path} is not one this run made, so this run does not rewrite it`,);
    this.name = 'SessionFileNotThisRunsError';
  }
}

/**
 Masks every value of this machine's secret environment in a session file.

 @param sessionFile - the session file Pi wrote, which must be one this run made or its own Pi created

 @param mask - the masking

 @param writer - what the caller knows about the process that writes the file, which must be gone

 @returns that it was rewritten, that there was nothing to do, or why the file still holds what Pi wrote

 @example
 ```ts
 const masked = await maskTheSessionAtRest({ sessionFile, mask, },);
 ```
 */
export async function maskTheSessionAtRest({
  sessionFile,
  mask,
  writer,
}: {
  // The file is one this run may rewrite, and that is a type rather than a comment: the session a run was given to resume is another
  // run's file, and `sessionFileToMaskAtRest` refuses it before any caller gets here.
  readonly sessionFile: SessionFileThisRunMayRewrite;
  readonly mask: TextMasking;
  readonly writer: FileWriterAnswer;
},): Promise<MaskedSessionAtRest> {
  // A file this module did not hand out is refused here: the session a run was given to resume is another run's, and only the
  // decision in `sessionFileToMaskAtRest` can say that this run made the file it is about to rewrite.
  if (!isAFileThisRunMayRewrite({ file: sessionFile, },)) {
    throw new SessionFileNotThisRunsError({ path: sessionFile.path, },);
  }
  /**
   What replacing the file found.
   */
  const replaced = await replaceAFileWithItsMaskedText({
    path: sessionFile.path,
    maskText: mask.maskText,
    writer,
  },);
  if ('replaced' in replaced) {
    return { outcome: 'rewritten', };
  }
  if ('unchanged' in replaced) {
    return { outcome: 'nothing-to-do', };
  }
  return {
    outcome: 'unmasked',
    problem: `${('refused' in replaced) ? replaced.refused : replaced.problem}, so a value an entry of it holds still stands there`,
  };
}

//endregion Masking it

//region A session a run resumes

/**
 What masking a session a run resumes found.
 */
export type MaskedSessionToResume =
  | {
    readonly path: string;

    /**
     What the copy left behind because the file ended mid-turn, or nothing when it ended on a whole entry.
     */
    readonly dropped?: DroppedFromASessionTail;

    /**
     The folder the session named before the copy named the run's own, or nothing when it named that one already.
     */
    readonly movedFrom?: string;
  }
    | { readonly absent: true }
    | {
      readonly problem: string;
    };

/**
 Masks a session a run resumes into a copy of its own, and says where the copy is.

 The file it copies is another run's, and another Pi may be writing it: replacing it would drop what that writer appends. So it is read
 and left exactly as it is, and the masked text goes to a file of its own that Pi resumes instead. What the original still holds is a
 stated limit of this masking, not a window this code pretends to close.

 The copy is cut at the last whole entry the session holds, and what the cut left behind is answered with it: a session file a
 killed run leaves can end in the middle of a turn. Pi would repair the second shape of that itself, with a result reading "No result
 provided" (`@earendil-works/pi-ai` 1.8.0, `dist/api/transform-messages.js:138-210`), so the cut is this package's choice, and the
 reasons it buys and the text it costs are in `./the-tail-of-a-session-a-run-resumes.ts`.

 @param sessionFile - the session the run was told to resume

 @param copyFile - where the masked copy is written, which must not exist yet

 @param mask - the masking

 @param workingFolder - the folder the resuming run works in, which the copy names as the session's own; a caller that names none
 leaves the folder the session holds

 @returns the copy's path, that there is no such session, or why the copy could not be written

 @example
 ```ts
 const copy = await maskASessionIntoACopy({ sessionFile, copyFile, mask, workingFolder, },);
 ```
 */
export async function maskASessionIntoACopy({
  sessionFile,
  copyFile,
  mask,
  workingFolder,
}: {
  readonly sessionFile: string;
  readonly copyFile: string;
  readonly mask: TextMasking;
  readonly workingFolder?: string;
},): Promise<MaskedSessionToResume> {
  /**
   The file's text, or why there is none.
   */
  const read = await textOfAnOrdinaryFile({ path: sessionFile, },);
  if ('absent' in read) {
    return { absent: true, };
  }
  if ('cause' in read) {
    return { problem: read.cause, };
  }
  try {
    /**
     What stands of the session, which is every entry before the one the file ends in the middle of.
     */
    const tail = wholeSessionTailOf({ shown: read.text, },);
    /**
     The same entries under the folder the resuming run works in, because Pi works in the folder the session names.
     */
    const placed: SessionTextForAFolder = (workingFolder === undefined)
      ? { text: tail.text, }
      : sessionTextForTheFolder({
        text: tail.text,
        workingFolder,
      },);
    await writeFile(
      copyFile,
      mask.maskText(placed.text,),
      {
        mode: PRIVATE_FILE_MODE,
        flag: 'wx',
      },
    );
    return {
      path: copyFile,
      ...(tail.dropped === undefined ? {} : { dropped: tail.dropped, }),
      ...(placed.movedFrom === undefined ? {} : { movedFrom: placed.movedFrom, }),
    };
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    return {
      problem: `a copy of ${sessionFile} could not be written at ${copyFile}: ${error.name}`,
    };
  }
}

//endregion A session a run resumes
