/**
 Reads the `--json` envelope an `agent-browser` command prints.

 Every answer is a JSON object with `success`, `data` and `error`; a command's payload is its
 `data`, and a caller checks that payload against the shape it expects. A text that does not parse,
 or an answer that does not carry the envelope, is reported as the unreadable marker rather than
 silently read as data: a null result has to come from an answer that was read.

 @module
 */

import {
  boolean,
  object,
  safeParse,
  unknown,
  type GenericSchema
} from 'valibot';

import type { BrowserCommandResult } from './browse-with-agent-browser.ts';

/**
 The marker a payload carries when its answer could not be read, so no caller takes it for data.
 */
export const UNREADABLE_TEXT: unique symbol = Symbol('sweep answer that is not JSON',);

/**
 How many characters of a command's own failure message the terminal gets.
 */
const FAILURE_TEXT_LIMIT = 300;

/**
 What one read of a command's answer gave.

 @internal
 */
export type JsonAnswer = {
  /**
   Whether the text parsed as the answer envelope the driver expects.
   */
  readonly readable: boolean;
  /**
   The answer's `data` payload, meaningless when {@link JsonAnswer.readable} is false.
   */
  readonly value: unknown;
  /**
   What the command said went wrong, empty when it answered; the record keeps this so a reader
   learns the browser's own reason rather than a bare "no answer".
   */
  readonly failure: string;
};

/**
 The envelope every `agent-browser --json` answer carries.
 */
const ANSWER_ENVELOPE = object({
  success: boolean(),
  data: unknown(),
  error: unknown(),
},);

/**
 Reads the JSON an `agent-browser --json` call printed.

 @param text - The command's standard output.

 @returns Whether it parsed, and the parsed value when it did.

 @example
 ```ts
 const parsed = readJson({ text: '{"success":true,"data":{},"error":null}' });
 ```
 */
export function readJson({ text, }: { readonly text: string; },): JsonAnswer {
  try {
    return {
      readable: true,
      value: JSON.parse(text,),
      failure: '',
    };
  }
  catch (error) {
    process.stderr
      .write(`the browser's answer could not be read as JSON: ${String(error,)}\n`,);
    return {
      readable: false,
      value: undefined,
      failure: `the answer was not JSON: ${String(error,)}`,
    };
  }
}

/**
 Reads one command's payload, naming the command when it failed or its answer did not parse.

 @param result - The command's answer.
 
 @param commandName - The name the report calls the command by.

 @returns Whether the payload could be read, and the `data` payload when it could.

 @example
 ```ts
 const payload = payloadOf({ result, commandName: 'console' });
 if (payload.readable) console.log(payload.value);
 ```
 */
export function payloadOf({
  result,
  commandName
}: {
  readonly result: BrowserCommandResult;
  readonly commandName: string;
}): JsonAnswer {
  if ((result.exitCode !== 0) || result.endedAtDeadline) {
    process.stderr
      .write(
      `\`agent-browser ${commandName}\` failed: ${result.stderr
        .trim()
        .slice(
          0,
          FAILURE_TEXT_LIMIT,
        )}\n`,
      );
    return {
      readable: false,
      value: undefined,
      failure: `the command ended with status ${String(result.exitCode,)}: ${result.stderr
        .trim()
        .slice(
          0,
          FAILURE_TEXT_LIMIT,
        )}`,
    };
  }
  /**
   The command's standard output, once parsed.
   */
  const parsed = readJson({ text: result.stdout, },);
  if (!parsed.readable) return parsed;
  /**
   The parsed text checked against the envelope every answer carries.
   */
  const envelope = safeParse(
    ANSWER_ENVELOPE,
    parsed.value,
  );
  if (!envelope.success) {
    process.stderr
      .write(
      `\`agent-browser ${commandName}\` answered no envelope: ${envelope.issues[0]
        ?.message
        ?? ''}\n`,
      );
    return {
      readable: false,
      value: undefined,
      failure: `the answer carried no envelope: ${envelope.issues[0]
        ?.message
        ?? ''}`,
    };
  }
  if (!envelope.output
    .success) {
    /**
     The browser's own reason, which a record keeps rather than a bare "no answer".
     */
    const reported = String(envelope.output
      .error,);
    process.stderr
      .write(`\`agent-browser ${commandName}\` answered an error: ${reported}\n`,);
    return {
      readable: false,
      value: envelope.output
        .error,
      failure: reported,
    };
  }
  return {
    readable: true,
    value: envelope.output
      .data,
    failure: '',
  };
}

/**
 Checks one payload against a schema, printing the first issue when it does not fit.

 @param payload - The `data` field of a command's answer.
 
 @param schema - The shape the payload must have.
 
 @param commandName - The name the report calls the command by.

 @returns The typed payload, or the unreadable marker.

 @example
 ```ts
 const answer = schemaOrMarker({ payload: data, schema: CONSOLE_ANSWER, commandName: 'console' });
 ```
 */
export function schemaOrMarker<T>({
  payload,
  schema,
  commandName
}: {
  readonly payload: unknown;
  readonly schema: GenericSchema<T>;
  readonly commandName: string;
}): T | typeof UNREADABLE_TEXT {
  /**
   The payload checked against the shape the caller expects.
   */
  const parsed = safeParse(
    schema,
    payload,
  );
  if (parsed.success) return parsed.output;
  process.stderr
    .write(
    `\`agent-browser ${commandName}\` answered an unexpected shape: ${parsed.issues[0]
      ?.message
      ?? ''}\n`,
    );
  return UNREADABLE_TEXT;
}
