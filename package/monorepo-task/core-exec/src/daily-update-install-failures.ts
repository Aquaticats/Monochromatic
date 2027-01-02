/**
 The machine-readable answer a `chromapm install` gives for the rows it could not install, and putting those rows back in
 the lock alone.

 `chromapm install` ends a report with one JSON object line `{"chromapmInstall":{"failed":[{"id":...,"reason":...}]}}`
 when any row failed. The daily update reads that line rather than the prose report, and puts each failed tool's old lock
 row back while every tool that installed keeps its new row.

 @module
 */

import {
  createHash,
} from 'node:crypto';

import type { HeldTool, } from './daily-update-update-report.ts';

//region Constants

/**
 The field the report's JSON line keeps its answer under.
 */
const REPORT_FIELD = 'chromapmInstall';

/**
 The indent the lock's JSON text uses.
 */
const JSON_INDENT = 2;

/**
 Answer of {@link readInstallFailures} for output that ends with no readable JSON answer.
 A `unique symbol`; callers narrow with `=== NO_INSTALL_FAILURES`.
 */
export const NO_INSTALL_FAILURES: unique symbol = Symbol('the output ends with no readable install failure report',);

/**
 Answer of {@link putFailedRowsBackInLock} for failed rows that cannot be put back.
 A `unique symbol`; callers narrow with `=== LOCK_ROWS_NOT_PUT_BACK`.
 */
export const LOCK_ROWS_NOT_PUT_BACK: unique symbol = Symbol('a failed install row cannot return to its old lock version alone',);

//endregion Constants

//region Types

/**
 A value read out of JSON, narrowed as an object record.
 */
type JsonRecord = Record<string, unknown>;

/**
 What parsing text as JSON answered: the value, or that the text is not JSON.
 */
type JsonParseResult =
  | {
    readonly kind: 'json';
    readonly value: unknown;
  }
    | { readonly kind: 'not-json'; };

//endregion Types

//region Reading JSON

/**
 Whether a value read from JSON is an object record.

 @param value - the value to narrow

 @returns true when it is a record

 @example
 ```ts
 isRecord({ id: 'a', },); // true
 ```
 */
function isRecord(value: unknown,): value is JsonRecord {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Parses text as JSON, answering that it is not JSON when parsing fails.

 @param text - the text to parse

 @returns the parsed value, or that the text is not JSON

 @example
 ```ts
 parseJson('{"a":1}',); // { kind: 'json', value: { a: 1 } }
 ```
 */
function parseJson(text: string,): JsonParseResult {
  try {
    return {
      kind: 'json',
      value: JSON.parse(text,),
    };
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    return { kind: 'not-json', };
  }
}

//endregion Reading JSON

//region Reading the install answer

/**
 Reads the tools whose install failed out of the command's machine-readable JSON line.

 The line can stand before prose the command prints after its summary, such as the folders-list line, so every line is
 read from the end and the one JSON answer is taken wherever it stands.

 @param output - the command's standard output, or the recovered standard output of a Pants target

 @returns the failed tools, or {@link NO_INSTALL_FAILURES} when the output holds no readable JSON answer

 @example
 ```ts
 const failed = readInstallFailures('{"chromapmInstall":{"failed":[{"id":"node","reason":"no archive"}]}}\n',);
 ```
 */
export function readInstallFailures(output: string,): readonly HeldTool[] | typeof NO_INSTALL_FAILURES {
  for (const line of output.split('\n',)
    .toReversed()) {
    if (!line.startsWith('{',))
      continue;
    /**
     The parsed line.
     */
    const parsed = parseJson(line,);
    if ((parsed.kind === 'not-json')
      || (!isRecord(parsed.value,))
      || (!(REPORT_FIELD in parsed.value)))
      continue;
    /**
     The report's inner object.
     */
    const report = parsed.value[REPORT_FIELD];
    if ((!isRecord(report,)) || (!Array.isArray(report.failed,)))
      return NO_INSTALL_FAILURES;
    /**
     Failed rows read so far.
     */
    const failed: HeldTool[] = [];
    for (const entry of report.failed) {
      if ((!isRecord(entry,))
        || ((typeof entry.id) !== 'string')
        || ((typeof entry.reason) !== 'string'))
        return NO_INSTALL_FAILURES;
      failed.push({
        id: entry.id,
        reason: entry.reason,
        heldBy: 'install',
      },);
    }
    return failed;
  }
  return NO_INSTALL_FAILURES;
}

//endregion Reading the install answer

//region Putting failed rows back in the lock

/**
 Replaces the lock text's rows for the failed tools with the rows the old lock text held for them, alone, and recomputes
 the digest chromapm records.

 A failed tool the old lock held no row for loses the row the update added, since the old lock held none. Every other
 row stays as the new lock text holds it. The answer is {@link LOCK_ROWS_NOT_PUT_BACK} when either lock cannot be read
 or a failed id is not a row of the new lock, so the caller fails the step whole as before.

 @param currentText - the lock text after the update and install

 @param beforeText - the lock text before the group began

 @param failed - the tools whose install failed

 @returns the lock text with only the failed rows put back and its digest updated, or {@link LOCK_ROWS_NOT_PUT_BACK}

 @example
 ```ts
 const putBack = putFailedRowsBackInLock({ currentText: next, beforeText: before, failed, },);
 ```
 */
export function putFailedRowsBackInLock({
  currentText,
  beforeText,
  failed,
}: {
  readonly currentText: string;
  readonly beforeText: string;
  readonly failed: readonly HeldTool[];
},): string | typeof LOCK_ROWS_NOT_PUT_BACK {
  /**
   The current lock read as JSON.
   */
  const current = parseJson(currentText,);
  /**
   The old lock read as JSON.
   */
  const before = parseJson(beforeText,);
  if ((current.kind === 'not-json') || (before.kind === 'not-json'))
    return LOCK_ROWS_NOT_PUT_BACK;
  if ((!isRecord(current.value,)) || (!isRecord(before.value,)))
    return LOCK_ROWS_NOT_PUT_BACK;
  /**
   The lock read as JSON.
   */
  const currentLock = current.value;
  /**
   The lock's current tool rows.
   */
  const { tools, } = currentLock;
  /**
   The old lock's tool rows.
   */
  const { tools: beforeTools, } = before.value;
  if ((!isRecord(tools,)) || (!isRecord(beforeTools,)))
    return LOCK_ROWS_NOT_PUT_BACK;
  if (((typeof currentLock.schemaVersion) !== 'number')
    || ((typeof currentLock.generatedFrom) !== 'string'))
    return LOCK_ROWS_NOT_PUT_BACK;
  /**
   The ids whose install failed.
   */
  const failedIds = new Set(failed.map(function idOf(tool,) {
    return tool.id;
  },),);
  if (failedIds.size === 0)
    return LOCK_ROWS_NOT_PUT_BACK;
  for (const id of failedIds) {
    if (!Object.hasOwn(
      tools,
      id,
    ))
      return LOCK_ROWS_NOT_PUT_BACK;
  }
  // Every row of the lock failing is one fault of the whole install rather than some rows held back, so the step fails
  // as it did before and opens no issue per tool.
  /**
   How many rows the lock holds.
   */
  const toolCount = Object.keys(tools,)
    .length;
  if (failedIds.size === toolCount)
    return LOCK_ROWS_NOT_PUT_BACK;
  /**
   The lock's tool rows with each failed row put back or left out, in the new lock's order.
   */
  const nextTools: JsonRecord = {};
  for (const [id, row,] of Object.entries(tools,)) {
    if (!failedIds.has(id,)) {
      nextTools[id] = row;
      continue;
    }
    if (Object.hasOwn(
      beforeTools,
      id,
    ))
      nextTools[id] = beforeTools[id];
  }
  /**
   The lock body the digest covers, in the key order chromapm writes.
   */
  const body = {
    schemaVersion: currentLock.schemaVersion,
    generatedFrom: currentLock.generatedFrom,
    tools: nextTools,
  };
  currentLock.tools = nextTools;
  currentLock.digest = `sha256:${createHash('sha256',)
    .update(JSON.stringify(body,),)
    .digest('hex',)}`;
  return `${JSON.stringify(
    currentLock,
    undefined,
    JSON_INDENT,
  )}\n`;
}

//endregion Putting failed rows back in the lock
