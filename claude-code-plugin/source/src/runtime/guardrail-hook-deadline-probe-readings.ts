/**
 Readings of the guardrail deadline probe's host output and workspace: parsing one stream-json
 line, and checking whether a path exists. @module
 */

import {
  access,
} from 'node:fs/promises';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

//region Probe readings

/**
 Sentinel returned when a line is not one JSON object.
 */
export const NOT_A_RECORD: unique symbol = Symbol('guardrail-hook-deadline-probe/line-is-not-a-json-object',);

/**
 Parses one JSON line into an object, or returns {@link NOT_A_RECORD}.

 @param line - line to parse

 @returns the parsed object, or the sentinel

 @example
 ```ts
 parseJsonObject('{"type":"result"}');
 ```
 */
export function parseJsonObject(line: string,): Readonly<Record<string, unknown>> | typeof NOT_A_RECORD {
  try {
    /**
     Parsed JSON value before its shape is checked.
     */
    const parsed: unknown = JSON.parse(line,);
    if (((typeof parsed) !== 'object') || (parsed === null)) return NOT_A_RECORD;
    return Object.fromEntries(Object.entries(parsed,),);
  } catch (error) {
    if (error instanceof SyntaxError) return NOT_A_RECORD;
    throw error;
  }
}

/**
 Reports whether a path exists.

 @param path - absolute path to check

 @returns whether access succeeded

 @example
 ```ts
 await pathExists('/tmp/guardrail-ran'); // false
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  } catch (error) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },))
      return false;
    throw error;
  }
}

//endregion Probe readings
