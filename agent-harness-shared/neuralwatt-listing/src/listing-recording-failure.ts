/**
 Failures and refusal wording for the Neuralwatt listing recording.

 @module
 */

import { NEURALWATT_LISTING_URL, } from './constants.ts';
import { WRITING_TASK, } from './listing-recording-emission.ts';

//region Failures

/**
 Characters one message folds to a single space: the whitespace ASCII defines,
 so a caught message stays on the one line a start prints.
 */
const WHITESPACE_CHARACTERS = new Set([
  ' ',
  '\n',
  '\r',
  '\t',
  '\f',
  '\v',
],);

/**
 The recording could not be written: the live read did not answer, or it mapped
 to no serviceable model.
 */
export class ListingRecordingError extends Error {
  /**
   Build one refusal.

   @param message - one sentence naming what did not answer
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ListingRecordingError';
  }
}

/**
 Which text a caught value carries, for the one line a failed build prints.
 This package keeps zero runtime dependencies, so the shared formatter of
 `@monochromatic-dev/caught-value-core` is not a dependency here and the two
 branches stand in its place.

 @param error - value the write threw

 @returns the thrown error's message, or the thrown value as text

 @example
 ```ts
 const line = caughtText(error);
 ```
 */
export function caughtText(error: unknown,): string {
  /* oxlint-disable-next-line no-restricted-syntax/prefer-caught-value-text -- this package declares zero runtime dependencies (`README.md`, "Pi dependency trust"), so the shared formatter is not importable here; one build failure is formatted, with no recursion and no unbounded input */
  return Error.isError(error,)
    ? error.message
    : String(error,);
}

/**
 Fold every whitespace run of one text to a single space, so a message built from
 a caught failure stays on one line.

 @param text - text a caught failure carried

 @returns the text with each whitespace run replaced by one space, trimmed
 */
function foldWhitespace(text: string,): string {
  return (function fold(): string {
    /**
     Pieces of the text between whitespace runs, empty ones dropped.
     */
    const pieces: string[] = [];
    /**
     The piece being collected.
     */
    let piece = '';
    for (const character of text) {
      if (WHITESPACE_CHARACTERS.has(character,)) {
        if (piece.length > 0)
          pieces.push(piece,);
        piece = '';
        continue;
      }
      piece += character;
    }
    if (piece.length > 0)
      pieces.push(piece,);
    return pieces.join(' ',);
  })();
}

/**
 The one line a failed build prints: no newline inside it, and it always names
 the task that writes the recording.

 @param error - value the write threw

 @returns the line, without its trailing newline

 @example
 ```ts
 process.stderr.write(`${recordingRefusalLine(error)}\n`);
 ```
 */
export function recordingRefusalLine(error: unknown,): string {
  return `The Neuralwatt listing recording could not be generated: ${foldWhitespace(caughtText(error,),)} Run \`${WRITING_TASK}\` again when the network reaches ${NEURALWATT_LISTING_URL}.`;
}

//endregion Failures
