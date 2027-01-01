/**
 Validation entry for a cast before it is handed to the player.
 
 The player parses untrusted cast text safely as terminal text, but it has no
 resource cap for hostile sizes, dimensions or event counts. This module
 checks the whole JSONL file first, rejecting malformed input and every value
 above the measured limits, so only a small well-formed cast reaches the
 player.
 
 @module
 */

import {
  CastTooLargeError,
  MalformedCastError,
} from './cast-errors.ts';
import {
  checkEvent,
} from './cast-events.ts';
import {
  isRecord,
  parseJsonLine,
  readHeaderSize,
} from './cast-header.ts';
import {
  ASCIICAST_VERSION_2,
  ASCIICAST_VERSION_3,
  MAX_CAST_BYTES,
  MAX_CAST_EVENTS,
} from './cast-limits.ts';

/**
 A cast text that passed every bound and shape check.
 */
export type ValidatedCast = {
  /**
   Original cast text to pass to the player.
   */
  readonly text: string;
  /**
   Header terminal width in columns.
   */
  readonly cols: number;
  /**
   Header terminal height in rows.
   */
  readonly rows: number;
  /**
   Number of events in the cast.
   */
  readonly eventCount: number;
};

/**
 Validity-checks a cast text and reports its header size and event count.
 
 The header may be asciicast version 3 (`term.cols` and `term.rows`) or version
 2 (`width` and `height`). After the header, blank lines and comment lines
 starting with `#` are ignored; every other non-empty line must parse as a
 `[time, code, data]` event. Exit code `x` and unknown codes are accepted and
 passed through; a resize event is also bounded.
 
 @param text - complete cast file text
 
 @returns validated cast text and its header facts
 
 @throws Error when the text is not a well-formed asciicast or exceeds a cap
 
 @example
 ```ts
 const cast = validateCastText('{"version":3,"term":{"cols":20,"rows":4}}\n[0,"o","hi"]\n');
 ```
 */
export function validateCastText(text: string,): ValidatedCast {
  /**
   UTF-8 encoded bytes of the cast text.
   */
  const encoded = new TextEncoder().encode(text,);
  /**
   UTF-8 byte length of the cast text.
   */
  const { byteLength, } = encoded;
  if (byteLength > MAX_CAST_BYTES) {
    throw new CastTooLargeError({
      detail: `the file is ${byteLength} bytes, over the ${MAX_CAST_BYTES}-byte limit`,
    },);
  }
  /**
   Lines of the JSONL cast, split on line feed.
   */
  const lines = text.split('\n',);
  /**
   First line with any trailing carriage return removed.
   */
  const firstRawLine = lines.at(0,);
  if ((firstRawLine === undefined) || (firstRawLine.length === 0)) {
    throw new MalformedCastError({ detail: 'the file has no header line', },);
  }
  /**
   First line without a trailing carriage return.
   */
  const firstLine = firstRawLine.endsWith('\r',) ? firstRawLine.slice(
    0,
    -1,
  ) : firstRawLine;
  if (firstLine.length === 0) {
    throw new MalformedCastError({ detail: 'the file has no header line', },);
  }
  /**
   Parsed header value from the first line.
   */
  const header = parseJsonLine({
    line: firstLine,
    lineNumber: 1,
  },);
  if (!isRecord(header,)) {
    throw new MalformedCastError({ detail: 'the header line is not a JSON object', },);
  }
  /**
   Asciicast format version declared by the header.
   */
  const { version, } = header;
  if ((version !== ASCIICAST_VERSION_3) && (version !== ASCIICAST_VERSION_2)) {
    throw new MalformedCastError({ detail: 'the header version is not 2 or 3', },);
  }
  /**
   Checked header terminal columns and rows.
   */
  const {
    cols,
    rows,
  } = readHeaderSize({
    header,
    version,
  },);
  /**
   Mutable event count as the lines are checked.
   */
  const eventState = { count: 0, };
  for (let lineIndex = 1; lineIndex < lines.length; lineIndex += 1) {
    /**
     Current line text, possibly absent for an index past the array.
     */
    const rawLine = lines[lineIndex];
    if (rawLine === undefined) {
      continue;
    }
    /**
     Line text without a trailing carriage return.
     */
    const line = rawLine.endsWith('\r',) ? rawLine.slice(
      0,
      -1,
    ) : rawLine;
    if ((line.length === 0) || line.startsWith('#',)) {
      continue;
    }
    if (eventState.count >= MAX_CAST_EVENTS) {
      throw new CastTooLargeError({
        detail: `the recording has more than ${MAX_CAST_EVENTS} events`,
      },);
    }
    /**
     One-based line number for diagnostics.
     */
    const lineNumber = lineIndex + 1;
    /**
     Parsed event value from this line.
     */
    const event = parseJsonLine({
      line,
      lineNumber,
    },);
    checkEvent({
      event,
      lineNumber,
    },);
    eventState.count += 1;
  }
  return {
    text,
    cols,
    rows,
    eventCount: eventState.count,
  };
}
