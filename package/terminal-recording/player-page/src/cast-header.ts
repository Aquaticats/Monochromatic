/**
 Parsing and checking an asciicast header.
 
 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  CastTooLargeError,
  MalformedCastError,
} from './cast-errors.ts';
import {
  ASCIICAST_VERSION_3,
  MAX_CAST_COLUMNS,
  MAX_CAST_ROWS,
  MINIMUM_TERMINAL_SIZE,
} from './cast-limits.ts';

/**
 Reports whether an unknown value is a non-array record.
 
 @param value - value to narrow
 
 @returns true when value is a non-null, non-array object
 
 @internal
 */
export function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Parses one JSON line into an unknown value.
 
 @param line - line text
 
 @param lineNumber - one-based line number for diagnostics
 
 @returns parsed JSON value
 
 @throws Error when the line is not valid JSON
 
 @internal
 */
export function parseJsonLine({
  line,
  lineNumber,
}: {
  readonly line: string;
  readonly lineNumber: number;
},): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    throw new MalformedCastError({
      detail: `line ${lineNumber} is not valid JSON: ${caughtValueText(error,)}`,
      cause: error,
    },);
  }
}

/**
 Reads one terminal dimension as a positive integer.
 
 @param value - raw header field value
 
 @param name - field name used in the error message
 
 @returns positive integer dimension
 
 @throws Error when value is not a positive integer
 */
function readTerminalDimension({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): number {
  if ((typeof value) !== 'number') {
    throw new MalformedCastError({ detail: `the header's ${name} is missing or not a number`, },);
  }
  if ((!Number.isInteger(value,)) || (value < MINIMUM_TERMINAL_SIZE)) {
    throw new MalformedCastError({ detail: `the header's ${name} is not a positive integer`, },);
  }
  return value;
}

/**
 Checks one terminal dimension against its measured cap.
 
 @param value - dimension value
 
 @param kind - whether the dimension counts columns or rows
 
 @param limit - measured cap for that dimension
 
 @returns the dimension unchanged when within the limit
 
 @throws Error when the dimension exceeds its limit
 */
function checkTerminalDimension({
  value,
  kind,
  limit,
}: {
  readonly value: number;
  readonly kind: 'columns' | 'rows';
  readonly limit: number;
},): number {
  if (value > limit) {
    throw new CastTooLargeError({
      detail: `the terminal has ${value} ${kind}, over the limit of ${limit}`,
    },);
  }
  return value;
}

/**
 Reads the header's initial terminal size for the given asciicast version.
 
 @param header - parsed header record
 
 @param version - asciicast version already recognized as 2 or 3
 
 @returns checked column and row counts
 
 @throws Error when the version's size fields are absent or invalid, or exceed a cap
 
 @internal
 */
export function readHeaderSize({
  header,
  version,
}: {
  readonly header: Readonly<Record<string, unknown>>;
  readonly version: number;
},): {
  readonly cols: number;
  readonly rows: number;
} {
  if (version === ASCIICAST_VERSION_3) {
    /**
     Terminal description object of an asciicast v3 header.
     */
    const { term, } = header;
    if (!isRecord(term,)) {
      throw new MalformedCastError({ detail: 'the version 3 header has no term object', },);
    }
    /**
     Checked column count from the header.
     */
    const cols = checkTerminalDimension({
      value: readTerminalDimension({
        value: term.cols,
        name: 'columns',
      },),
      kind: 'columns',
      limit: MAX_CAST_COLUMNS,
    },);
    /**
     Checked row count from the header.
     */
    const rows = checkTerminalDimension({
      value: readTerminalDimension({
        value: term.rows,
        name: 'rows',
      },),
      kind: 'rows',
      limit: MAX_CAST_ROWS,
    },);
    return {
      cols,
      rows,
    };
  }
  /**
   Checked column count from an asciicast v2 header.
   */
  const cols = checkTerminalDimension({
    value: readTerminalDimension({
      value: header.width,
      name: 'columns',
    },),
    kind: 'columns',
    limit: MAX_CAST_COLUMNS,
  },);
  /**
   Checked row count from an asciicast v2 header.
   */
  const rows = checkTerminalDimension({
    value: readTerminalDimension({
      value: header.height,
      name: 'rows',
    },),
    kind: 'rows',
    limit: MAX_CAST_ROWS,
  },);
  return {
    cols,
    rows,
  };
}
