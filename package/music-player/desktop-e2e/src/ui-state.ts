/**
 The app's `ui_state` log lines: extraction from a log line and decoding into a typed record.
 
 The app writes one `ui_state {json}` line at each observable change. The JSON mirrors the app's Rust record; here the
 JSON `null` of an absent index or title becomes a sentinel value (`NO_INDEX`, the empty string), so no field is a
 nullish union.
 
 @example
 ```ts
 import { parseUiStateLine, } from './ui-state.ts';
 
 const states = parseUiStateLine('INFO ui_state {"seq":1}',);
 ```
 
 @packageDocumentation
 */

import {
  tagged,
  logger
} from '@monochromatic-dev/logger-core/ts';

import { stripAnsi, } from './ansi.ts';
import {
  decodeUiState,
  NO_INDEX,
  type UiState,
} from './ui-state-decode.ts';

/**
 Value of an index field that points at nothing.
 
 @internal
 */
export { NO_INDEX, } from './ui-state-decode.ts';

/**
 One observable state of the app, as it logged it.
 
 @internal
 */
export type { UiState, } from './ui-state-decode.ts';

/**
 A state line whose JSON does not have the shape of a state.
 
 @internal
 */
export { UiStateShapeError, } from './ui-state-decode.ts';

/**
 Decodes the JSON value of a state line into a state.
 
 @internal
 */
export { decodeUiState, } from './ui-state-decode.ts';

/**
 Marker that starts the JSON object of a state line.
 */
const STATE_MARKER = 'ui_state {';

/**
 Cuts the JSON object out of a log line: from the first `ui_state {` to the last closing brace of the line.
 
 @param line - one log line, with or without color sequences
 
 @returns the JSON text, or the empty string when the line holds no state
 
 @example
 ```ts
 stateJsonOf('INFO ui_state {"seq":1}',); // '{"seq":1}'
 ```
 */
export function stateJsonOf(line: string,): string {
  /**
   The line without color sequences.
   */
  const plain = stripAnsi(line,);

  /**
   Where the marker starts, or -1.
   */
  const marker = plain.indexOf(STATE_MARKER,);
  if (marker === (-1))
    return '';

  /**
   Where the JSON object starts: the brace that ends the marker.
   */
  const start = (marker + STATE_MARKER.length) - 1;

  /**
   Where the last brace of the line is.
   */
  const end = plain.lastIndexOf('}',);
  return end < start ? '' : plain.slice(
    start,
    end + 1,
  );
}

/**
 Reads the state a log line carries.
 
 A line that is cut short is skipped and logged.
 
 @param line - one log line
 
 @returns a list of the one state the line carries, or an empty list for any other line
 
 @throws UiStateShapeError when the line carries JSON that is not a state
 
 @example
 ```ts
 parseUiStateLine('INFO unrelated',); // []
 ```
 */
export function parseUiStateLine(line: string,): readonly UiState[] {
  /**
   Tagged logger naming the line reader.
   */
  const rl = tagged({
    tag: parseUiStateLine.name,
    l: logger,
  },);

  /**
   JSON text of the line.
   */
  const json = stateJsonOf(line,);
  if (json === '')
    return [];
  try {
    return [decodeUiState(JSON.parse(json,),),];
  }
  catch (error: unknown) {
    // A line cut short is skipped; a state of the wrong shape means the app changed its contract, which must be loud.
    if (error instanceof SyntaxError) {
      rl.debug(`skipped a state line that is not JSON: ${error.message}`,);
      return [];
    }
    throw error;
  }
}

/**
 Writes an index field the way the app's JSON does: `null` for no index, else the number.
 
 @param index - an index field of a state
 
 @returns the text for result lines
 
 @example
 ```ts
 indexText(NO_INDEX,); // 'null'
 ```
 */
export function indexText(index: number,): string {
  return index === NO_INDEX ? 'null' : String(index,);
}
