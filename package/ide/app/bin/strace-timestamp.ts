// The timestamp column of one strace line, read for the inotify watch measurement.
// What: the leading seconds.fraction of a line, after the optional process number strace prints under
// `--follow-forks`, as milliseconds rounded the way the measurement compared them.
// Why: the watch-limit measurement counts watch calls before and after a key by their traced timestamps, and asks for
// a number on every matching line, so a line that states no timestamp reads as NaN exactly as the pattern did.
// Tested in strace-timestamp.test.ts.
import {
  isAsciiDigit,
  isWhitespace
} from './scan-characters.ts';

/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The timestamp one strace line states, in milliseconds.
 
 What: one pass over the line's start: an optional run of ASCII digits and whitespace (the process number), then a run
 of ASCII digits, a decimal point and a run of ASCII digits; the answer a `^(?:\d+\s+)?(\d+\.\d+)` match gave to the
 same line, rounded to whole milliseconds.
 
 Why: the measurement subtracts a traced call's time from the moment a key was sent, so only the line's leading
 timestamp is read and any other line states no time.
 
 
 @returns The stated time in milliseconds, or NaN when the line states none.
 
 @param line - one line of an `strace --timestamps=format:unix,precision:ms` output
 
 @internal
 */
export function straceLineMilliseconds(line: string): number {
  return (function readTimestamp(): number {
    /**
     The cursor value.
     */
    let cursor = 0;
    /**
     The digit end value.
     */
    let digitEnd = 0;
    while ((digitEnd < line.length) && isAsciiDigit(line[digitEnd] ?? '')) digitEnd++;
    if (digitEnd > 0) {
      /**
       The space end value.
       */
      let spaceEnd = digitEnd;
      while ((spaceEnd < line.length) && isWhitespace(line[spaceEnd] ?? '')) spaceEnd++;
      if (spaceEnd > digitEnd) cursor = spaceEnd;
    }
    /**
     The seconds start value.
     */
    const secondsStart = cursor;
    /**
     The end value.
     */
    let end = cursor;
    while ((end < line.length) && isAsciiDigit(line[end] ?? '')) end++;
    if ((end === secondsStart) || (line[end] !== '.')) return Number.NaN;
    /**
     The fraction start value.
     */
    const fractionStart = end + 1;
    end = fractionStart;
    while ((end < line.length) && isAsciiDigit(line[end] ?? '')) end++;
    if (end === fractionStart) return Number.NaN;
    return Math.round(Number(line.slice(
      secondsStart,
      end
    )) * MILLISECONDS_PER_SECOND);
  })();
}
