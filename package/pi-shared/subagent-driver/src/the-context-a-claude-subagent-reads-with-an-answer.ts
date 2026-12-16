/**
 What one Claude Code transcript comes to: the name a line holds its file by, the whole read in millions, the newest answer's read
 in thousands, and the answers behind those three figures.

 It reads the transcript through `answersOfTranscript`, which looks at token counts alone and never at a message's text.

 @module
 */

import { basename, } from 'node:path';
import { answersOfTranscript, } from './a-claude-transcript-read-as-the-answers-it-holds.ts';

/**
 How much of a transcript's file name a line prints, enough to tell two owners' transcripts apart and short enough to stay one
 line beside the counts.
 */
export const TRANSCRIPT_NAME_CHARACTERS = 24;

/**
 A million, so a whole read is stated in one.
 */
const MILLION = 1_000_000;

/**
 A thousand, so the newest answer's read is stated in one.
 */
const THOUSAND = 1_000;

/**
 What one transcript's answers came to.
 */
export type ContextReadWithAnAnswer = {
  /**
   The transcript's path.
   */
  readonly file: string;

  /**
   The transcript's file name, cut to `TRANSCRIPT_NAME_CHARACTERS`, which is how a line names it.
   */
  readonly name: string;

  /**
   How many answers the transcript holds, one per message id.
   */
  readonly answers: number;

  /**
   The whole read: every answer's context, added up.
   */
  readonly readTokens: number;

  /**
   The context the newest answer read, which is what a mark is put to.
   */
  readonly newestAnswerTokens: number;

  /**
   How many of the transcript's lines were not JSON.
   */
  readonly linesNotJson: number;
};

/**
 Reads the name a line holds a transcript by.

 @param file - the transcript's path

 @returns its file name, cut to the width a line holds it in

 @example
 ```ts
 const name = nameShownOf({ file: '/sessions/a-merge-owner.jsonl' },);
 ```
 */
export function nameShownOf({ file, }: { readonly file: string },): string {
  return basename(file,)
    .slice(
    0,
    TRANSCRIPT_NAME_CHARACTERS,
    );
}

/**
 States a read in millions, to one decimal.

 @param tokens - the tokens read

 @returns the figure as a line prints it

 @example
 ```ts
 const shown = millionsShownOf({ tokens: 2_360_000_000 },); // '2360.0'
 ```
 */
export function millionsShownOf({ tokens, }: { readonly tokens: number },): string {
  return (tokens / MILLION)
    .toFixed(1,);
}

/**
 States a read in whole thousands.

 @param tokens - the tokens read

 @returns the figure as a line prints it

 @example
 ```ts
 const shown = thousandsShownOf({ tokens: 600_000 },); // '600'
 ```
 */
export function thousandsShownOf({ tokens, }: { readonly tokens: number },): string {
  return String(Math.round(tokens / THOUSAND,),);
}

/**
 Reads one transcript as its answers and the three figures a line states.

 @param file - the transcript

 @returns the name, the counts and the read of its newest answer

 @throws TranscriptUnreadableError when the transcript cannot be read, naming the file and the operating system's reason

 @example
 ```ts
 const read = await contextReadIn({ file: '/sessions/a-merge-owner.jsonl' },);
 ```
 */
export async function contextReadIn({ file, }: { readonly file: string },): Promise<ContextReadWithAnAnswer> {
  /**
   The transcript, as the answers it holds.
   */
  const read = await answersOfTranscript({ file, },);
  return {
    file,
    name: nameShownOf({ file, },),
    answers: read.answers
      .length,
    readTokens: read.answers
      .reduce(
      function added(
        sum,
        tokens,
      ) {
        return sum + tokens;
      },
      0,
      ),
    newestAnswerTokens: read.answers
      .at(-1,)
      ?? 0,
    linesNotJson: read.linesNotJson,
  };
}
