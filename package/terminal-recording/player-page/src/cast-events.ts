/**
 Checking one asciicast event array.
 
 @module
 */

import {
  CastTooLargeError,
  MalformedCastError,
} from './cast-errors.ts';
import {
  MAX_CAST_COLUMNS,
  MAX_CAST_ROWS,
  MINIMUM_EVENT_TIME,
} from './cast-limits.ts';

/**
 Number of fields in one asciicast event array.
 */
const EVENT_FIELD_COUNT: number = 2 + 1;

/**
 Reports whether one string holds only decimal digits.
 
 @param text - candidate numeric text
 
 @returns true for a non-empty run of `0` to `9`
 */
function isDecimalDigits(text: string,): boolean {
  if (text.length === 0) {
    return false;
  }
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Checks one terminal dimension of a resize event against its measured cap.
 
 @param value - parsed dimension value
 
 @param kind - whether the dimension counts columns or rows
 
 @param limit - measured cap for that dimension
 
 @throws Error when the dimension exceeds its limit
 */
function checkResizeDimension({
  value,
  kind,
  limit,
}: {
  readonly value: number;
  readonly kind: 'columns' | 'rows';
  readonly limit: number;
},): void {
  if (value > limit) {
    throw new CastTooLargeError({
      detail: `a resize event sets ${value} ${kind}, over the limit of ${limit}`,
    },);
  }
}

/**
 Checks the terminal size named by a resize event's `cols`x`rows` text.
 
 @param data - resize event data string
 
 @throws Error when the resize text is not `cols`x`rows` or exceeds a cap
 */
function checkResizeEvent(data: unknown,): void {
  if ((typeof data) !== 'string') {
    throw new MalformedCastError({ detail: 'a resize event\'s data is not a colsxrows string', },);
  }
  /**
   Two pieces of a resize event split on `x`.
   */
  const parts = data.split('x',);
  if (parts.length !== 2) {
    throw new MalformedCastError({ detail: 'a resize event\'s data is not colsxrows', },);
  }
  /**
   Column count text before `x`.
   */
  const colsText = parts.at(0,);
  /**
   Row count text after `x`.
   */
  const rowsText = parts.at(1,);
  if ((colsText === undefined) || (rowsText === undefined)
    || (!isDecimalDigits(colsText,))
    || (!isDecimalDigits(rowsText,))) {
    throw new MalformedCastError({ detail: 'a resize event\'s data is not colsxrows', },);
  }
  /**
   Parsed column count of the resize event.
   */
  const cols = Number(colsText,);
  /**
   Parsed row count of the resize event.
   */
  const rows = Number(rowsText,);
  checkResizeDimension({
    value: cols,
    kind: 'columns',
    limit: MAX_CAST_COLUMNS,
  },);
  checkResizeDimension({
    value: rows,
    kind: 'rows',
    limit: MAX_CAST_ROWS,
  },);
}

/**
 Checks one parsed event array for shape, time and known data.
 
 Exit code `x` and unknown event codes are accepted and passed through;
 codes `o` and `i` need text data and `r` needs a bounded
 `cols`x`rows` size.
 
 @param event - parsed event value
 
 @param lineNumber - one-based line number for diagnostics
 
 @throws Error when the event is not a valid asciicast event
 
 @internal
 */
export function checkEvent({
  event,
  lineNumber,
}: {
  readonly event: unknown;
  readonly lineNumber: number;
},): void {
  if ((!Array.isArray(event,)) || (event.length !== EVENT_FIELD_COUNT)) {
    throw new MalformedCastError({
      detail: `line ${lineNumber} is not a [time, code, data] event`,
    },);
  }
  /**
   Event time in seconds.
   */
  const time: unknown = event[0];
  /**
   Event code character.
   */
  const code: unknown = event[1];
  /**
   Event data value.
   */
  const data: unknown = event[2];
  if ((typeof time) !== 'number') {
    throw new MalformedCastError({ detail: `line ${lineNumber} has a non-numeric time`, },);
  }
  if ((!Number.isFinite(time,)) || (time < MINIMUM_EVENT_TIME)) {
    throw new MalformedCastError({ detail: `line ${lineNumber} has an invalid time`, },);
  }
  if (((typeof code) !== 'string') || (code.length === 0)) {
    throw new MalformedCastError({ detail: `line ${lineNumber} has a non-text event code`, },);
  }
  if (code === 'r') {
    checkResizeEvent(data,);
    return;
  }
  if (((code === 'o') || (code === 'i')) && ((typeof data) !== 'string')) {
    throw new MalformedCastError({
      detail: `line ${lineNumber} has non-text ${code} event data`,
    },);
  }
}
