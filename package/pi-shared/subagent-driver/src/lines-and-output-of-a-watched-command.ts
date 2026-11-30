/**
 What a watched command has printed, kept whole until the largest output a command may print, and the lines it wrote as they
 arrive.

 A command whose bound is progress is read line by line while it runs, and its output is kept beside that reading so a caller still
 answers with what the command printed. Both breaks Git writes end a line: a notice ends with a line feed, and the meters it writes
 while it works end theirs with a carriage return, so a reader that waited for the line feed alone would hold a meter's whole line
 until the next one, and would judge the add's work on a line that had long since moved.

 @module
 */

import { COMMAND_OUTPUT_BYTES, } from './run-command.ts';

//region Constants

/**
 A carriage return, which ends a line of Git's own meters.
 */
const CARRIAGE_RETURN = '\r';

/**
 A line feed, which ends a line of a notice.
 */
export const LINE_FEED = '\n';

/**
 The two-character pair Git ends a line with when it writes a whole line through a pipe.
 */
const CARRIAGE_RETURN_AND_LINE_FEED = '\r\n';

//endregion Constants

//region What a stream printed

/**
 The lines of a command's output, gathered so a caller reads them whole and nothing unbounded is held.
 */
export type GatheredOutput = {
  /**
   The text read so far, which stops growing at the largest output a command may print.
   */
  readonly text: string;

  /**
   Whether that limit was reached, so a reader is told the output was cut rather than shown a short answer.
   */
  readonly cut: boolean;
};

/**
 No output of a stream yet.
 */
export const NO_OUTPUT: GatheredOutput = {
  text: '',
  cut: false,
};

/**
 Adds one chunk to what a stream has printed.

 @param printed - what the stream printed before this chunk

 @param chunk - what arrived now

 @returns the text after it, and whether the limit is reached

 @example
 ```ts
 const after = withMore({ printed, chunk: 'Updating files: 1%\r', });
 ```
 */
export function withMore({
  printed,
  chunk,
}: {
  readonly printed: GatheredOutput;
  readonly chunk: string;
},): GatheredOutput {
  if (printed.cut) {
    return printed;
  }
  /**
   What the stream has printed once this chunk is added.
   */
  const whole = printed.text + chunk;
  if (whole.length > COMMAND_OUTPUT_BYTES) {
    return {
      text: whole.slice(
        0,
        COMMAND_OUTPUT_BYTES,
      ),
      cut: true,
    };
  }
  return {
    text: whole,
    cut: false,
  };
}

//endregion What a stream printed

//region The lines a stream finished

/**
 Splits what arrived of a stream into the lines it finished and the piece of the line still coming.

 @param pending - the piece of a line the chunk before this one left

 @param chunk - what arrived now

 @returns the lines this chunk finished, and the piece after the last break

 @example
 ```ts
 const { lines, rest } = linesAndRest({ pending: '', chunk: 'Updating files: 1%\rUpdating files: 2%\rUp', });
 ```
 */
export function linesAndRest({
  pending,
  chunk,
}: {
  readonly pending: string;
  readonly chunk: string;
},): {
  readonly lines: readonly string[];

  /**
   The piece of a line that has not ended yet.
   */
  readonly rest: string;
} {
  /**
   Every piece the text is cut into, first at the carriage returns and then at the line feeds: the two characters Git writes
   together cut the text in two places, and the empty piece between them is no line a reader counts.
   */
  const pieces = (pending + chunk)
    .split(CARRIAGE_RETURN,)
    .flatMap(function atLineFeeds(piece: string,) {
      return piece.split(LINE_FEED,);
    },);
  return {
    lines: pieces.slice(
      0,
      -1,
    ),
    rest: pieces.at(-1,) ?? '',
  };
}

//endregion The lines a stream finished
