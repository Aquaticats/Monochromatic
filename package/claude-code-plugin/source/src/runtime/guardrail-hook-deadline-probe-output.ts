/**
 Reads path existence and JSON lines from the guardrail hook-deadline probe's host output.

 @module
 */

import type { execFile, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import { promisify, } from 'node:util';

/**
 Sentinel returned when a line is not one JSON object.
 */
export const NOT_A_RECORD: unique symbol = Symbol('guardrail-hook-deadline-probe/line-is-not-a-json-object',);

/**
 Promisified `execFile`, typed through Node's own adapter contract, for `mkfifo`.
 */
export const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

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
 await pathExists('/workspace/guardrail-ran');
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  } catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return false;
    }
    throw error;
  }
}
