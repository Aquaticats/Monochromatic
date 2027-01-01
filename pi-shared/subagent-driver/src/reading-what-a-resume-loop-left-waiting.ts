/**
 Reads what the resume loop's newest line about a cut round says, when its last pass left one waiting.

 `whether-a-held-batch-may-start-this-pass.ts` re-exports `waitingRoundsOf` at the path callers knew.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 The words the resume loop's line about a cut round holds, which are its own: a time, then the pool's count, then how many of the
 cut rounds it kept.
 */
const CUT_LINE_LEAD = ' the pool cut ';

/**
 The words before the two counts a cut round's line keeps.
 */
const KEPT_LEAD = ' keeps ';

/**
 The words between the two counts.
 */
const OF_LEAD = ' of ';

/**
 The words after the second count.
 */
const ROUNDS_TAIL = ' round';

/**
 What one of the resume loop's lines says about a cut round.
 */
type CutRoundLine = {
  /**
   The time the line was written, as it wrote it.
   */
  readonly writtenAt: string;

  /**
   How many cut rounds the loop kept.
   */
  readonly kept: number;

  /**
   How many cut rounds there were.
   */
  readonly ofRounds: number;
};

/**
 Reads the first number at the start of one text.

 @param text - the text to read

 @returns the number and where it ends, or nothing when the text begins with no number

 @example
 ```ts
 const read = numberAt({ text: '12 round(s)' },);
 ```
 */
function numberAt({ text, }: { readonly text: string },): {
  readonly number?: number;
  readonly end: number;
} {
  /**
   Where the digits end, which is the first place a character is no digit, or the text's length when every character is one.
   */
  const firstNoDigit = text
    .split('',)
    .findIndex(function isNoDigit(character,) {
      return (character < '0') || (character > '9');
    },);
  /**
   The end of the digits.
   */
  const end = (firstNoDigit === (-1)) ? text.length : firstNoDigit;
  if (end === 0) {
    return { end, };
  }
  return {
    number: Number(text.slice(
      0,
      end,
    ),),
    end,
  };
}

/**
 Reads what one line of the resume loop's log says about a cut round, from the words the loop itself writes.

 @param line - one line of the log

 @returns what it says, or nothing when it is no line about a cut round

 @example
 ```ts
 const read = readOfCutRoundLine({ line: '2026-12-01T21:04:00Z the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop' },);
 ```
 */
function readOfCutRoundLine({ line, }: { readonly line: string },): { readonly cut?: CutRoundLine } {
  /**
   Where the line's own words about a cut begin.
   */
  const cut = line.indexOf(CUT_LINE_LEAD,);
  if (cut <= 0) {
    return {};
  }
  /**
   Where the counted rounds begin.
   */
  const kept = line.indexOf(
    KEPT_LEAD,
    cut,
  );
  if (kept === (-1)) {
    return {};
  }
  /**
   How many rounds the loop kept, as the line writes it.
   */
  const keptCount = numberAt({ text: line.slice(kept + KEPT_LEAD.length,), },);
  if (keptCount.number === undefined) {
    return {};
  }
  /**
   Where the kept count ends, and where the two numbers' words begin.
   */
  const afterKept = kept + KEPT_LEAD.length
    + keptCount.end;
  if (!line.startsWith(
    OF_LEAD,
    afterKept,
  )) {
    return {};
  }
  /**
   How many cut rounds there were, as the line writes it.
   */
  const ofCount = numberAt({ text: line.slice(afterKept + OF_LEAD.length,), },);
  if (ofCount.number === undefined) {
    return {};
  }
  if (!line.startsWith(
    ROUNDS_TAIL,
    afterKept + OF_LEAD.length
      + ofCount.end,
  )) {
    return {};
  }
  return {
    cut: {
      writtenAt: line.slice(
        0,
        cut,
      ),
      kept: keptCount.number,
      ofRounds: ofCount.number,
    },
  };
}

/**
 Reads what the resume loop's newest line about a cut round says, when its last pass left one waiting.

 @param lines - the log's lines

 @param nowSeconds - the clock the line's age is read from

 @param lineAgeSeconds - how old the line may be and still speak for the loop's last pass

 @returns how many cut rounds the loop kept waiting, and the words a reader is given when it kept none

 @example
 ```ts
 const waiting = waitingRoundsOf({ lines: ['2026-12-01T16:04:01-05:00 the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop',], nowSeconds: Date.parse('2026-12-01T21:04:30Z') / 1_000, lineAgeSeconds: 420 },);
 ```
 */
export function waitingRoundsOf({
  lines,
  nowSeconds,
  lineAgeSeconds,
}: {
  readonly lines: readonly string[];
  readonly nowSeconds: number;
  readonly lineAgeSeconds: number;
},): {
  readonly waiting: number;
  readonly said: string;
} {
  /**
   What the last pass said, when it said anything about a cut round.
   */
  const kept = 'the resume loop wrote no line about a cut round in its last pass';
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    /**
     The line at this place, which this reads from the newest one back.
     */
    const line = lines[index] ?? '';
    /**
     What the line says, when it is a line about a cut round.
     */
    const { cut: read, } = readOfCutRoundLine({ line, },);
    if (read === undefined) {
      continue;
    }
    /**
     How long ago the line was written, in seconds.
     */
    const age = nowSeconds - (new Date(read.writtenAt,).getTime() / MILLISECONDS_PER_SECOND);
    if (age > lineAgeSeconds) {
      return {
        waiting: 0,
        said: kept,
      };
    }
    return {
      waiting: read.ofRounds - read.kept,
      said: `the resume loop's last pass kept ${String(read.kept,)} of ${String(read.ofRounds,)} cut round(s)`,
    };
  }
  return {
    waiting: 0,
    said: kept,
  };
}
