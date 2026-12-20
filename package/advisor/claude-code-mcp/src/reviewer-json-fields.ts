/**
 Reads fields from the JSON object `claude -p --output-format json` prints.

 The external JSON result omits fields freely,
 so absence travels as explicit domain sentinels rather than a nullish union.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import type { ReviewerUsage, } from './reviewer-types.ts';

//region Sentinels

/**
 Sentinel returned when standard output is not a JSON object.
 */
export const NOT_JSON_OBJECT: unique symbol = Symbol(
  'reviewer standard output was not a JSON object',
);

/**
 Sentinel returned when a JSON field is absent or has the wrong type.
 */
export const FIELD_VALUE_ABSENT: unique symbol = Symbol(
  'reviewer JSON field is absent or has the wrong type',
);

/**
 Sentinel returned when the JSON result reported no usage fields.
 */
export const USAGE_ABSENT: unique symbol = Symbol(
  'reviewer JSON result reported no usage fields',
);

//endregion Sentinels

//region Parsing

/**
 Parse non-empty trimmed standard output as a JSON object.

 @param stdoutText - standard output the reviewer printed

 @returns parsed JSON object or {@link NOT_JSON_OBJECT}

 @example
 ```ts
 parseJsonObject({ stdoutText: '{"result":"ok"}' });
 ```
 */
export function parseJsonObject(
  {
    stdoutText,
  }: {
    readonly stdoutText: string;
  },
): Readonly<Record<string, unknown>> | typeof NOT_JSON_OBJECT {
  /**
   Logger tagged for this parse.
   */
  const l = tagged({
    tag: parseJsonObject.name,
    l: diagnosticLogger,
  },);
  /**
   Trimmed standard output text.
   */
  const trimmed = stdoutText.trim();
  if (trimmed === '')
    return NOT_JSON_OBJECT;
  try {
    /**
     Parsed JSON value.
     */
    const value: unknown = JSON.parse(trimmed,);
    if (!isRecord(value,))
      return NOT_JSON_OBJECT;
    return value;
  }
  catch (error: unknown) {
    l.debug(`standard output was not valid JSON: ${caughtValueText(error,)}`,);
    return NOT_JSON_OBJECT;
  }
}

/**
 Read one string property from a parsed JSON object.

 @param record - parsed JSON object
 
 @param key - property name

 @returns string value or {@link FIELD_VALUE_ABSENT}

 @example
 ```ts
 readString({ record: { result: 'ok' }, key: 'result' });
 ```
 */
export function readString(
  {
    record,
    key,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly key: string;
  },
): string | typeof FIELD_VALUE_ABSENT {
  /**
   Value at the property name.
   */
  const value = record[key];
  return (typeof value) === 'string' ? value : FIELD_VALUE_ABSENT;
}

/**
 Read one finite numeric property from a parsed JSON object.

 @param record - parsed JSON object
 
 @param key - property name

 @returns finite number or {@link FIELD_VALUE_ABSENT}

 @example
 ```ts
 readNumber({ record: { duration_ms: 12 }, key: 'duration_ms' });
 ```
 */
export function readNumber(
  {
    record,
    key,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly key: string;
  },
): number | typeof FIELD_VALUE_ABSENT {
  /**
   Value at the property name.
   */
  const value = record[key];
  return ((typeof value) === 'number') && Number.isFinite(value,)
    ? value
    : FIELD_VALUE_ABSENT;
}

//endregion Parsing

//region Result parts

/**
 Read timing fields the run's JSON result reported.

 @param parsed - parsed JSON result

 @returns optional timing fields present on the attempt

 @example
 ```ts
 timingOf({ parsed: { duration_ms: 12, ttft_ms: 4 } });
 ```
 */
export function timingOf(
  {
    parsed,
  }: {
    readonly parsed: Readonly<Record<string, unknown>>;
  },
): {
  readonly reportedDurationMs?: number;
  readonly reportedApiDurationMs?: number;
  readonly reportedTtftMs?: number;
} {
  /**
   Reported total duration in milliseconds.
   */
  const reportedDurationMs = readNumber({
    record: parsed,
    key: 'duration_ms',
  },);
  /**
   Reported API duration in milliseconds.
   */
  const reportedApiDurationMs = readNumber({
    record: parsed,
    key: 'duration_api_ms',
  },);
  /**
   Reported time to first token in milliseconds.
   */
  const reportedTtftMs = readNumber({
    record: parsed,
    key: 'ttft_ms',
  },);
  return {
    ...(reportedDurationMs === FIELD_VALUE_ABSENT ? {} : { reportedDurationMs, }),
    ...(reportedApiDurationMs === FIELD_VALUE_ABSENT ? {} : { reportedApiDurationMs, }),
    ...(reportedTtftMs === FIELD_VALUE_ABSENT ? {} : { reportedTtftMs, }),
  };
}

/**
 Read token counts and total cost from a parsed JSON result.

 @param parsed - parsed JSON result

 @returns usage object with present fields or {@link USAGE_ABSENT}

 @example
 ```ts
 usageOf({ parsed: { usage: { input_tokens: 2 }, total_cost_usd: 0.1 } });
 ```
 */
export function usageOf(
  {
    parsed,
  }: {
    readonly parsed: Readonly<Record<string, unknown>>;
  },
): ReviewerUsage | typeof USAGE_ABSENT {
  /**
   Usage object from the result, when it is one.
   */
  const usageRecord = isRecord(parsed.usage,) ? parsed.usage : undefined;
  if (usageRecord === undefined)
    return USAGE_ABSENT;
  /**
   Output-token details object, when present.
   */
  const details = isRecord(usageRecord.output_tokens_details,)
    ? usageRecord.output_tokens_details
    : undefined;
  /**
   Non-cached input token count.
   */
  const inputTokens = readNumber({
    record: usageRecord,
    key: 'input_tokens',
  },);
  /**
   Cache-creation input token count.
   */
  const cacheCreationInputTokens = readNumber({
    record: usageRecord,
    key: 'cache_creation_input_tokens',
  },);
  /**
   Cache-read input token count.
   */
  const cacheReadInputTokens = readNumber({
    record: usageRecord,
    key: 'cache_read_input_tokens',
  },);
  /**
   Output token count including thinking.
   */
  const outputTokens = readNumber({
    record: usageRecord,
    key: 'output_tokens',
  },);
  /**
   Thinking token count inside the output count.
   */
  const thinkingTokens = details === undefined
    ? FIELD_VALUE_ABSENT
    : readNumber({
      record: details,
      key: 'thinking_tokens',
    },);
  /**
   Total cost in US dollars.
   */
  const totalCostUsd = readNumber({
    record: parsed,
    key: 'total_cost_usd',
  },);
  if ((inputTokens === FIELD_VALUE_ABSENT)
    && (cacheCreationInputTokens === FIELD_VALUE_ABSENT)
    && (cacheReadInputTokens === FIELD_VALUE_ABSENT)
    && (outputTokens === FIELD_VALUE_ABSENT)
    && (thinkingTokens === FIELD_VALUE_ABSENT)
    && (totalCostUsd === FIELD_VALUE_ABSENT))
    return USAGE_ABSENT;
  return {
    ...(inputTokens === FIELD_VALUE_ABSENT ? {} : { inputTokens, }),
    ...(cacheCreationInputTokens === FIELD_VALUE_ABSENT
      ? {}
      : { cacheCreationInputTokens, }),
    ...(cacheReadInputTokens === FIELD_VALUE_ABSENT ? {} : { cacheReadInputTokens, }),
    ...(outputTokens === FIELD_VALUE_ABSENT ? {} : { outputTokens, }),
    ...(thinkingTokens === FIELD_VALUE_ABSENT ? {} : { thinkingTokens, }),
    ...(totalCostUsd === FIELD_VALUE_ABSENT ? {} : { totalCostUsd, }),
  };
}

/**
 Read the single answering model name and its reported context window from `modelUsage`.

 @param parsed - parsed JSON result

 @returns reported model name, its context window when reported, or a problem description

 @example
 ```ts
 singleReportedModel({ parsed: { modelUsage: { 'claude-fable-5-2': { contextWindow: 1000000 } } } });
 ```
 */
export function singleReportedModel(
  {
    parsed,
  }: {
    readonly parsed: Readonly<Record<string, unknown>>;
  },
): {
  readonly name?: string;
  readonly problem?: string;
  readonly contextWindow?: number;
} {
  /**
   Model-usage object from the result.
   */
  const {modelUsage} = parsed;
  if (!isRecord(modelUsage,))
    return { problem: 'reviewer JSON result has no modelUsage object', };
  /**
   Model names modelUsage carried.
   */
  const names = Object.keys(modelUsage,);
  if (names.length === 0)
    return { problem: 'reviewer JSON result modelUsage named no answering model', };
  if (names.length > 1)
    return { problem: `reviewer JSON result modelUsage named ${String(names.length,)} models`, };
  /**
   Single reported model name.
   */
  const [name,] = names;
  if (name === undefined)
    return { problem: 'reviewer JSON result modelUsage named no answering model', };
  /**
   Usage entry the reported model's name keys, when it is an object.
   */
  const modelEntry = modelUsage[name];
  if (!isRecord(modelEntry,))
    return { name, };
  /**
   Context window the entry reported in tokens.
   */
  const contextWindow = readNumber({
    record: modelEntry,
    key: 'contextWindow',
  },);
  if ((contextWindow === FIELD_VALUE_ABSENT) || (contextWindow < 1))
    return { name, };
  return {
    name,
    contextWindow,
  };
}

//endregion Result parts

//region Reason text

/**
 Build a failure reason from the fields a JSON error result carried.

 @param apiError - optional API error field
 
 @param apiErrorType - optional API error type field
 
 @param apiErrorStatus - optional API error status field
 
 @param terminalReason - optional terminal reason field

 @returns diagnostic reason naming the present error fields

 @example
 ```ts
 describeErrorReason({ apiError: 'max_output_tokens' });
 ```
 */
export function describeErrorReason(
  {
    apiError,
    apiErrorType,
    apiErrorStatus,
    terminalReason,
  }: {
    readonly apiError?: string;
    readonly apiErrorType?: string;
    readonly apiErrorStatus?: unknown;
    readonly terminalReason?: string;
  },
): string {
  /**
   Non-empty reason fragments in fixed order.
   */
  const parts: string[] = [];
  if (apiError !== undefined)
    parts.push(`api_error ${apiError}`,);
  if (apiErrorType !== undefined)
    parts.push(`api_error_type ${apiErrorType}`,);
  if ((typeof apiErrorStatus) === 'number')
    parts.push(`api_error_status ${String(apiErrorStatus,)}`,);
  if (terminalReason !== undefined)
    parts.push(`terminal_reason ${terminalReason}`,);
  if (parts.length === 0)
    return 'is_error true';
  return parts.join('; ',);
}

/**
 Return optional result text when non-empty, otherwise a fallback reason.

 @param text - optional result text
 
 @param fallback - fallback reason

 @returns chosen reason

 @example
 ```ts
 reasonFrom({ fallback: 'api_error max_output_tokens' });
 ```
 */
export function reasonFrom(
  {
    text,
    fallback,
  }: {
    readonly text?: string;
    readonly fallback: string;
  },
): string {
  if ((text !== undefined) && (text.trim() !== ''))
    return text;
  return fallback;
}

/**
 Describe how the process ended for an invalid-output diagnostic.

 @param exitCode - optional numeric exit code
 
 @param signal - optional signal name

 @returns plain exit description

 @example
 ```ts
 exitDescription({ exitCode: 1 });
 ```
 */
export function exitDescription(
  {
    exitCode,
    signal,
  }: {
    readonly exitCode?: number;
    readonly signal?: string;
  },
): string {
  if (exitCode !== undefined)
    return `exit code ${String(exitCode,)}`;
  if (signal !== undefined)
    return `signal ${signal}`;
  return 'no exit status';
}

//endregion Reason text
