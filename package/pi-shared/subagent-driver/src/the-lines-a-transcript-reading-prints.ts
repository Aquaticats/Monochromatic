/**
 The lines the two modes of `report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer` print: one per transcript read,
 the one a transcript that passed the mark ends the wait with, and the one the wait ends at its bound with.

 Each line states kinds, counts and figures and never a word of a message: a transcript holds every word a subagent read and wrote,
 so nothing of it reaches a command's output.

 @module
 */

import {
  type ContextReadWithAnAnswer,
  millionsShownOf,
  thousandsShownOf,
} from './the-context-a-claude-subagent-reads-with-an-answer.ts';

/**
 How the parts of a line are separated, so a reader can cut a line into the fields it holds.
 */
const FIELD_SEPARATOR = ' | ';

/**
 Builds the line one transcript's reading prints.

 @param read - what the transcript came to

 @returns the line: the name, the answers, the whole read in millions, the newest answer's read in thousands and the lines that are
 not JSON

 @example
 ```ts
 const line = transcriptLineOf({ read },);
 ```
 */
export function transcriptLineOf({ read, }: { readonly read: ContextReadWithAnAnswer },): string {
  return [
    read.name,
    `answers ${String(read.answers,)}`,
    `read in all ${millionsShownOf({ tokens: read.readTokens, },)} M`,
    `newest answer read ${thousandsShownOf({ tokens: read.newestAnswerTokens, },)} k`,
    `lines not json ${String(read.linesNotJson,)}`,
  ].join(FIELD_SEPARATOR,);
}

/**
 Builds the line a transcript that passed the mark ends the wait with.

 @param read - what the transcript came to

 @param markTokens - the mark the caller named, which the newest answer passed

 @returns the line: that the mark is passed, the transcript's name, its newest answer's read, its answers, the whole read and the
 mark

 @example
 ```ts
 const line = pastTheMarkLineOf({ read, markTokens: 250_000 },);
 ```
 */
export function pastTheMarkLineOf({
  read,
  markTokens,
}: {
  readonly read: ContextReadWithAnAnswer;
  readonly markTokens: number;
},): string {
  /**
   How many answers the line counts, in the number the count asks for.
   */
  const answers = `${String(read.answers,)} answer${((read.answers === 1) ? '' : 's')}`;
  return `PAST THE MARK: ${read.name} read ${thousandsShownOf({ tokens: read.newestAnswerTokens, },)} k tokens `
    + `with its newest answer, of ${answers}, ${millionsShownOf({ tokens: read.readTokens, },)} M in all, `
    + `mark ${String(markTokens,)}`;
}

/**
 Builds the line the wait ends at its bound with, when no transcript's newest answer passed the mark.

 @param markTokens - the mark the caller named

 @param boundSeconds - how long the caller let the wait take

 @returns the line: that no transcript passed, the mark, and the bound

 @example
 ```ts
 const line = nonePassedTheMarkLineOf({ markTokens: 250_000, boundSeconds: 3_600 },);
 ```
 */
export function nonePassedTheMarkLineOf({
  markTokens,
  boundSeconds,
}: {
  readonly markTokens: number;
  readonly boundSeconds: number;
},): string {
  /**
   How long the bound was, in the number of seconds it asks for.
   */
  const bound = `${String(boundSeconds,)} second${((boundSeconds === 1) ? '' : 's')}`;
  return `no transcript passed ${String(markTokens,)} tokens before the bound of ${bound}`;
}
