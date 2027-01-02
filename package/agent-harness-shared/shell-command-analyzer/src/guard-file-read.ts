/**
 Reads the text of one file a guard judges, within a stated byte bound.

 A judgement reads a file's whole text,
 and an edit holds it twice:
 once as the text the file holds before the call
 and once as the text the call's edits leave.
 Nothing but the file's own size bounds that,
 so a file of hundreds of megabytes is held at two or three times its size
 before the guard decides anything,
 and a guardrail the kernel ends for the memory lets the call through unjudged.
 One bound therefore covers every file this analyzer reads,
 and a file larger than it is not read at all:
 nothing in it is judged,
 and the caller says so in a line naming the file, its size and the bound.

 Only a regular file is read.
 Opening a named pipe the plain way waits until somebody writes to it,
 and that wait holds one of the few threads Node keeps for files in the whole process:
 in the standing service that answers every agent's hooks,
 a handful of such commands would leave no thread to read any other file.

 @module
 */

import { constants, } from 'node:fs';
import { open, } from 'node:fs/promises';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants

/**
 Error code a missing file reports, which is not a failure for a file a call creates.
 */
const MISSING_FILE_CODE = 'ENOENT';

/**
 Most bytes of one file this analyzer reads.

 Set by the measurement that set this cluster's other bounded text read,
 `DELTA_MAX_BYTES` in
 `package/claude-code-plugin/source/src/handler/guardrail-poll-transcript-delta.ts`:
 262,144 bytes is the next power of two above the largest gap measured there,
 and one size for every bounded read keeps a hook call's largest text cost in one order of magnitude.

 This repository's own largest shell script is 35,142 bytes,
 measured on 2026-12-27 with
 `git ls-files '*.sh' '*.bash' '*.bats' '*.dash' '*.ksh' '*.zsh' '*.fish' '*.ps1' '*.psm1' -z | xargs -0 stat --format=%s | sort --numeric-sort | tail -1`,
 so every script this tree holds is still read whole and judged exactly as before.
 A shell file past a quarter of a megabyte is a generated artefact
 rather than one a line-by-line judgement serves.
 */
const GUARD_FILE_READ_MAX_BYTES = 262_144;

//endregion Constants

//region Types

/**
 What one read of a file a guard judges found.
 */
type GuardFileRead =
  | {
    /**
     The file's whole text, as the file held it.
     */
    readonly outcome: 'read-whole';
    /**
     Text of the file, decoded as UTF-8.
     */
    readonly text: string;
  }
    | {
    /**
     The file holds more than {@link GUARD_FILE_READ_MAX_BYTES}, so none of it was read.
     */
      readonly outcome: 'past-the-read-bound';
    /**
     Size of the file in bytes, never less than what the read saw.
     */
      readonly fileBytes: number;
    }
    | {
    /**
     The file does not exist, which is no failure for a file a call creates.
     */
      readonly outcome: 'missing';
    }
    | {
    /**
     The file exists and could not be read as text.
     */
      readonly outcome: 'unreadable';
    /**
     Value the filesystem call threw, for the caller's own diagnostic.
     */
      readonly cause: unknown;
    };

//endregion Types

//region Predicates

/**
 Reports whether a caught value carries the errno code of a missing file.
 
 @param error - value a filesystem call threw
 
 @returns whether the failure is that the file does not exist
 
 @example
 ```ts
 isMissingFile(Object.assign(new Error('x'), { code: 'ENOENT' })); // true
 isMissingFile({ code: 'ENOENT' }); // false
 ```
 */
function isMissingFile(error: unknown,): boolean {
  return hasErrorCode({
    error,
    code: MISSING_FILE_CODE,
  },);
}

//endregion Predicates

//region Reads

/**
 Reads at most {@link GUARD_FILE_READ_MAX_BYTES} of one file.
 
 The read asks for one byte more than the bound,
 so a file that grew while it was read is still reported as past the bound
 rather than judged from a partial text.
 
 @param path - absolute path of the file a judgement would read
 
 @returns what the read found, never a thrown value
 
 @example
 ```ts
 await readWithinTheBound({ path: '/repo/clean.sh' });
 ```
 */
async function readWithinTheBound({ path, }: { readonly path: string; },): Promise<GuardFileRead> {
  /**
   The file, opened without waiting for a pipe's writer, and closed when this block ends.
   */
  await using handle = await open(
    path,
    constants.O_RDONLY | constants.O_NONBLOCK,
  );
  /**
   What kind of file was opened.
   */
  const opened = await handle.stat();
  if (!opened.isFile())
    return {
      outcome: 'unreadable',
      cause: new Error(`${path} is not a regular file, so nothing in it is read`,),
    };
  /**
   Receives one byte more than the bound, which tells a whole read from a partial one.
   */
  const buffer = Buffer.alloc(
    GUARD_FILE_READ_MAX_BYTES + 1,
  );
  /**
   Bytes the read filled in, which is the file's own size while it is within the bound.
   */
  const { bytesRead, } = await handle.read(
    buffer,
    0,
    buffer.length,
    0,
  );
  if (bytesRead > GUARD_FILE_READ_MAX_BYTES) {
    /**
     Size of the file, which its own record answers more exactly than the read's cap does.
     */
    const { size, } = await handle.stat();
    return {
      outcome: 'past-the-read-bound',
      fileBytes: Math.max(
        size,
        bytesRead,
      ),
    };
  }
  return {
    outcome: 'read-whole',
    text: buffer
      .subarray(
      0,
      bytesRead,
      )
      .toString('utf8',),
  };
}

/**
 Reads the text of one file a guard judges.
 
 A file this read cannot open or read gives an answer rather than a throw,
 because a guard that throws fails every tool call it was asked to judge.
 
 @param path - absolute path of the file a judgement would read
 
 @returns the file's whole text, or which way reading it stopped
 
 @example
 ```ts
 await readGuardFileText({ path: '/repo/clean.sh' });
 ```
 */
async function readGuardFileText({ path, }: { readonly path: string; },): Promise<GuardFileRead> {
  try {
    return await readWithinTheBound({ path, },);
  }
  catch (error: unknown) {
    return (isMissingFile(error,))
      ? { outcome: 'missing', }
      : {
        outcome: 'unreadable',
        cause: error,
      };
  }
}

//endregion Reads

//region Words

/**
 Spells what a guard did with a file larger than {@link GUARD_FILE_READ_MAX_BYTES}.
 
 The sentence is the guard's own line,
 so a reader who meets an allowed call on such a file learns
 why nothing in it was judged and what the limit is.
 
 @param path - file the judgement would have read
 
 @param fileBytes - size of that file in bytes
 
 @returns one sentence naming the file, its size and the bound
 
 @example
 ```ts
 pastTheGuardReadBoundNote({ path: '/repo/big.sh', fileBytes: 900_000 });
 ```
 */
function pastTheGuardReadBoundNote({
  path,
  fileBytes,
}: {
  readonly path: string;
  readonly fileBytes: number;
},): string {
  return `judged nothing in ${path}: the file holds ${String(fileBytes,)} bytes, more than the ${String(GUARD_FILE_READ_MAX_BYTES,)}-byte bound on the text this guard reads of one file, so this call goes through unjudged`;
}

//endregion Words

export {
  GUARD_FILE_READ_MAX_BYTES,
  isMissingFile,
  pastTheGuardReadBoundNote,
  readGuardFileText,
};
export type { GuardFileRead, };
