/**
 Reading asciicast-v3 recordings.

 asciinema writes the header on the first line as one JSON object and each
 event on its own line as a JSON array `[time, code, data]`. The parser keeps
 the header's named fields and every event so the comparison and the
 private-data scan read the same document.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { CastFormatError, } from './errors.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

/**
 The only asciicast format version this recorder reads and writes.

 asciinema 3.2.1 writes version 3 by default; version 2 lacks the exit event
 this recorder needs.
 */
const ASCIICAST_VERSION = 3;

/**
 One event of an asciicast-v3 file.

 `code` is `o` for output, `i` for input, `x` for the exit status asciinema
 records after the recorded command ends.
 */
export type CastEvent = {
  readonly time: number;
  readonly code: string;
  readonly data: string;
};

/**
 Terminal size and type captured in the cast header's `term` field.
 */
export type CastHeaderTerm = {
  readonly cols?: number;
  readonly rows?: number;
  readonly type?: string;
};

/**
 The asciicast-v3 header fields this repository relies on.
 */
export type CastHeader = {
  readonly version: number;
  readonly term?: CastHeaderTerm;
  readonly timestamp?: number;
  readonly command?: string;
  readonly title?: string;
  readonly env?: Readonly<Record<string, string>>;
};

/**
 A parsed asciicast-v3 recording.
 */
export type Cast = {
  readonly header: CastHeader;
  readonly events: readonly CastEvent[];
};

/**
 Reads the term object of a header.

 @param value - raw header `term` field

 @returns the checked terminal size and type

 @throws CastFormatError when a field has the wrong type
 */
function headerTermOf(value: unknown,): CastHeaderTerm {
  if (!isUnknownRecord(value,))
    throw new CastFormatError('cast header "term" must be an object',);
  /**
   Column count from the cast header.
   */
  const { cols, } = value;
  /**
   Row count from the cast header.
   */
  const { rows, } = value;
  /**
   Terminal type name from the cast header.
   */
  const { type, } = value;
  if ((cols !== undefined) && ((typeof cols) !== 'number'))
    throw new CastFormatError('cast header "term.cols" must be a number',);
  if ((rows !== undefined) && ((typeof rows) !== 'number'))
    throw new CastFormatError('cast header "term.rows" must be a number',);
  if ((type !== undefined) && ((typeof type) !== 'string'))
    throw new CastFormatError('cast header "term.type" must be a string',);
  return {
    ...cols === undefined ? {} : { cols, },
    ...rows === undefined ? {} : { rows, },
    ...type === undefined ? {} : { type, },
  };
}

/**
 Reads the captured environment object of a header.

 @param value - raw header `env` field

 @returns captured variables as strings in key order

 @throws CastFormatError when a value is not a string
 */
function headerEnvOf(value: unknown,): Readonly<Record<string, string>> {
  if (!isUnknownRecord(value,))
    throw new CastFormatError('cast header "env" must be an object',);
  /**
   Captured environment pairs collected in key order.
   */
  const entries: [
    string,
    string
  ][] = [];
  for (const [key, item,] of Object.entries(value,)) {
    if ((typeof item) !== 'string')
      throw new CastFormatError(`cast header "env.${key}" must be a string`,);
    entries.push([
      key,
      item,
    ],);
  }
  entries.sort(function byKey(
    left: readonly [
      string,
      string
    ],
    right: readonly [
      string,
      string
    ],
  ): number {
    return left[0]
      .localeCompare(right[0],);
  },);
  return Object.fromEntries(entries,);
}

/**
 Reads one event line.

 @param value - parsed JSON value of the line
 
 @param lineNumber - one-based line number

 @returns the checked event

 @throws CastFormatError when the value is not a `[time, code, data]` array
 */
function eventOf({
  value,
  lineNumber,
}: {
  readonly value: unknown;
  readonly lineNumber: number;
},): CastEvent {
  if (!Array.isArray(value))
    throw new CastFormatError(`cast line ${String(lineNumber,)} is not an event array`,);
  /**
   Event array values narrowed to unknown entries.
   */
  const items: readonly unknown[] = value;
  /**
   Event time in seconds.
   */
  const [time, code, data,] = items;
  if ((typeof time) !== 'number')
    throw new CastFormatError(`cast line ${String(lineNumber,)} has a non-numeric time`,);
  if ((typeof code) !== 'string')
    throw new CastFormatError(`cast line ${String(lineNumber,)} has a non-string event code`,);
  if ((typeof data) !== 'string')
    throw new CastFormatError(`cast line ${String(lineNumber,)} has non-string event data`,);
  return {
    time,
    code,
    data,
  };
}

/**
 Parses one JSON text, reporting the cast context in the error.

 @param text - JSON text to parse
 
 @param what - what the text stands for in the error

 @returns the parsed JSON value

 @throws CastFormatError when the text is not valid JSON
 */
function parseCastJson({
  text,
  what,
}: {
  readonly text: string;
  readonly what: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new CastFormatError(
      `${what} is not JSON: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Parses an asciicast-v3 text.

 @param text - whole `.cast` file contents

 @returns the header and events

 @throws CastFormatError when the text is not a version 3 cast

 @example
 ```ts
 const cast = parseCast(castText);
 expect(cast.header.version).toBe(3);
 ```
 */
export function parseCast(text: string,): Cast {
  /**
   Lines of the cast file.
   */
  const lines = text.split('\n',);
  /**
   First line holding the JSON header.
   */
  const [firstLine] = lines;
  if ((firstLine === undefined) || (firstLine.trim()
    .length
    === 0))
    throw new CastFormatError('cast is empty; expected an asciicast-v3 header',);
  /**
   Parsed JSON value of the header line.
   */
  const rawHeader = parseCastJson({
    text: firstLine,
    what: 'cast header',
  },);
  if (!isUnknownRecord(rawHeader,))
    throw new CastFormatError('cast header must be a JSON object',);
  if (rawHeader.version !== ASCIICAST_VERSION) {
    throw new CastFormatError(
      `cast header version must be ${String(ASCIICAST_VERSION,)}, found ${String(rawHeader.version,)}`,
    );
  }
  /**
   Wall-clock recording timestamp from the header.
   */
  const { timestamp, } = rawHeader;
  if ((timestamp !== undefined) && ((typeof timestamp) !== 'number'))
    throw new CastFormatError('cast header "timestamp" must be a number',);
  /**
   Recorded command string from the header.
   */
  const { command, } = rawHeader;
  if ((command !== undefined) && ((typeof command) !== 'string'))
    throw new CastFormatError('cast header "command" must be a string',);
  /**
   Recording title from the header.
   */
  const { title, } = rawHeader;
  if ((title !== undefined) && ((typeof title) !== 'string'))
    throw new CastFormatError('cast header "title" must be a string',);
  /**
   Checked cast header fields.
   */
  const header: CastHeader = {
    version: ASCIICAST_VERSION,
    ...rawHeader.term === undefined ? {} : { term: headerTermOf(rawHeader.term,), },
    ...timestamp === undefined ? {} : { timestamp, },
    ...command === undefined ? {} : { command, },
    ...title === undefined ? {} : { title, },
    ...rawHeader.env === undefined ? {} : { env: headerEnvOf(rawHeader.env,), },
  };
  /**
   Parsed events in file order.
   */
  const events: CastEvent[] = [];
  for (let index = 1; index < lines.length; index += 1) {
    /**
     One event line from the cast file.
     */
    const line = lines[index];
    if ((line === undefined) || (line.length === 0))
      continue;
    /**
     Parsed JSON value of the event line.
     */
    const parsed = parseCastJson({
      text: line,
      what: `cast line ${String(index + 1,)}`,
    },);
    events.push(eventOf({
      value: parsed,
      lineNumber: index + 1,
    },),);
  }
  return {
    header,
    events,
  };
}

/**
 Concatenated output text of a cast.

 Only `o` events carry what the recorded terminal showed; input events are
 omitted because the shell echoes typed keys into the output stream.

 @param cast - parsed recording

 @returns the whole recorded output text

 @example
 ```ts
 const text = outputTextOf(parseCast(castText));
 ```
 */
export function outputTextOf(cast: Cast,): string {
  return cast.events
    .filter(function isOutput(event,): boolean {
      return event.code === 'o';
    },)
    .map(function dataOf(event,): string {
      return event.data;
    },)
    .join('',);
}

/**
 Exit status asciinema recorded in the cast's `x` event.

 @param cast - parsed recording

 @returns the status text, or `<none>` when the cast holds no exit event

 @example
 ```ts
 const status = exitStatusOf(parseCast(castText));
 ```
 */
export function exitStatusOf(cast: Cast,): string {
  /**
   Last exit event in the cast, when one was recorded.
   */
  const exitEvent = cast.events
    .findLast(function isExit(event,): boolean {
      return event.code === 'x';
    },);
  return exitEvent === undefined ? '<none>' : exitEvent.data;
}
