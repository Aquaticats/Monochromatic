/**
 Classifies one reviewer run's JSON output from the fields real runs printed.

 Field names and values come from the real runs recorded in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/`:
 a successful answer carries `is_error: false`, a string `result`, a
 `modelUsage` object keyed by the reported model name, `usage` counts,
 `duration_ms`, `duration_api_ms`, `ttft_ms` and `total_cost_usd`;
 a size refusal carries either `terminal_reason: blocking_limit` with
 `api_error: prompt_too_long` before sending or `terminal_reason:
 prompt_too_long`, `api_error_status: 400` and `api_error_type:
 invalid_request_error` from the API, as both shapes in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`
 record;
 an output-limit cut carries `is_error: true`, `terminal_reason: api_error`
 and `api_error: max_output_tokens`;
 a plan-limit refusal carries `is_error: true`, `terminal_reason: api_error`,
 `api_error: usage_limit_reached`, `api_error_status: 429` and
 `api_error_type: rate_limit_error`, as "The plan-limit refusal" of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`
 records;
 and a rate-limit refusal carries `is_error: true`, `terminal_reason:
 api_error` and an API error `result`.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  describeErrorReason,
  exitDescription,
  FIELD_VALUE_ABSENT,
  NOT_JSON_OBJECT,
  parseJsonObject,
  readNumber,
  readString,
  reasonFrom,
  singleReportedModel,
  timingOf,
  usageOf,
  USAGE_ABSENT,
} from './reviewer-json-fields.ts';
import type { ReviewerAttempt, } from './reviewer-types.ts';

//region Result type

/**
 One interpreted reviewer output: classified attempt and optional answer text.
 */
export type InterpretedReviewerOutput = {
  /**
   Classified attempt with tokens and time.
   */
  readonly attempt: ReviewerAttempt;
  /**
   Answer text when the outcome is `answered`.
   */
  readonly answer?: string;
};

//endregion Result type

//region Constants

/**
 Terminal reason a run reports when the input exceeds its limit.

 Measured on a nine-megabyte standard input in the probe record.
 */
const INPUT_TOO_LARGE_TERMINAL_REASON = 'blocking_limit';

/**
 Terminal reason the API refusal shape carries after a request is sent.

 Measured in shape two of the size-refusal record on 2026-12-20.
 */
const API_PROMPT_TOO_LONG_TERMINAL_REASON = 'prompt_too_long';

/**
 API error status the API refusal shape carries.

 Measured in shape two of the size-refusal record on 2026-12-20.
 */
const API_PROMPT_TOO_LONG_STATUS = 400;

/**
 API error type the API refusal shape carries.

 Measured in shape two of the size-refusal record on 2026-12-20.
 */
const API_PROMPT_TOO_LONG_ERROR_TYPE = 'invalid_request_error';

/**
 API error name a run reports when the output limit cut the answer.

 Measured in question five of the reviewer probe record.
 */
const OUTPUT_LIMIT_API_ERROR = 'max_output_tokens';

/**
 Stop reason a provider normally uses when the output limit cut the answer.
 */
const OUTPUT_LIMIT_STOP_REASON = 'max_tokens';

/**
 Terminal reason a plan-limit refusal carries.

 Measured in "The plan-limit refusal" of the reviewer measurements record.
 */
const PLAN_LIMIT_TERMINAL_REASON = 'api_error';

/**
 API error name a plan-limit refusal carries.

 Measured in "The plan-limit refusal" of the reviewer measurements record.
 */
const PLAN_LIMIT_API_ERROR = 'usage_limit_reached';

/**
 API error status a plan-limit refusal carries.

 Measured in "The plan-limit refusal" of the reviewer measurements record.
 */
const PLAN_LIMIT_STATUS = 429;

/**
 API error type a plan-limit refusal carries.

 Measured in "The plan-limit refusal" of the reviewer measurements record.
 */
const PLAN_LIMIT_ERROR_TYPE = 'rate_limit_error';

//endregion Constants

//region Public API

/**
 Interpret one reviewer process's standard output.

 @param stdoutText - standard output text
 
 @param model - requested model identifier
 
 @param durationMs - wall-clock attempt duration
 
 @param exitCode - optional numeric exit code
 
 @param signal - optional termination signal name

 @returns classified attempt carrying parsed tokens, timing and answer text

 @example
 ```ts
 interpretReviewerOutput({
   stdoutText: '{"is_error":false,"result":"ok","modelUsage":{"claude-fable-5-2":{}}}',
   model: 'fable',
   durationMs: 10,
 });
 ```
 */
export function interpretReviewerOutput(
  {
    stdoutText,
    model,
    durationMs,
    exitCode,
    signal,
  }: {
    readonly stdoutText: string;
    readonly model: string;
    readonly durationMs: number;
    readonly exitCode?: number;
    readonly signal?: string;
  },
): InterpretedReviewerOutput {
  /**
   Logger tagged for this classification.
   */
  const l = tagged({
    tag: interpretReviewerOutput.name,
    l: diagnosticLogger,
  },);
  /**
   Base attempt fields shared by every outcome.
   */
  const attemptBase = {
    model,
    durationMs,
    ...(exitCode === undefined ? {} : { exitCode, }),
    ...(signal === undefined ? {} : { signal, }),
  };
  /**
   Parsed JSON object or the not-JSON sentinel.
   */
  const parsed = parseJsonObject({ stdoutText, },);
  if (parsed === NOT_JSON_OBJECT) {
    /**
     Diagnostics for non-JSON standard output.
     */
    const reason = `reviewer standard output was not the expected JSON (${exitDescription({
      ...(exitCode === undefined ? {} : { exitCode, }),
      ...(signal === undefined ? {} : { signal, }),
    })})`;
    l.debug(`model ${model}: ${reason}`,);
    return {
      attempt: {
        ...attemptBase,
        outcome: 'invalid-json',
        reason,
      },
    };
  }
  /**
   Token counts and cost the result reported.
   */
  const usage = usageOf({ parsed, },);
  /**
   Reported timing fields from the result.
   */
  const timing = timingOf({ parsed, },);
  /**
   Reported answering model name or its problem.
   */
  const reportedModel = singleReportedModel({ parsed, },);
  /**
   Attempt fields measured from the result.
   */
  const measured = {
    ...attemptBase,
    ...timing,
    ...(usage === USAGE_ABSENT ? {} : { usage, }),
    ...(reportedModel.name === undefined ? {} : { reportedModel: reportedModel.name, }),
    ...(reportedModel.contextWindow === undefined ? {} : { contextWindow: reportedModel.contextWindow, }),
  };
  /**
   Result text field when present.
   */
  const resultText = readString({
    record: parsed,
    key: 'result',
  },);
  /**
   Terminal reason field when present.
   */
  const terminalReason = readString({
    record: parsed,
    key: 'terminal_reason',
  },);
  /**
   API error field when present.
   */
  const apiError = readString({
    record: parsed,
    key: 'api_error',
  },);
  /**
   Stop reason field when present.
   */
  const stopReason = readString({
    record: parsed,
    key: 'stop_reason',
  },);
  /**
   API error type field when present.
   */
  const apiErrorType = readString({
    record: parsed,
    key: 'api_error_type',
  },);
  /**
   API error status field when present.
   */
  const apiErrorStatus = readNumber({
    record: parsed,
    key: 'api_error_status',
  },);
  /**
   Result text passed only when present.
   */
  const optionalResultText = resultText === FIELD_VALUE_ABSENT ? {} : { text: resultText, };
  /**
   Whether the API refused the sent request for its size, as shape two records.
   */
  const isApiPromptTooLongRefusal = (parsed.is_error === true)
    && (terminalReason === API_PROMPT_TOO_LONG_TERMINAL_REASON)
    && (apiErrorStatus === API_PROMPT_TOO_LONG_STATUS)
    && (apiErrorType === API_PROMPT_TOO_LONG_ERROR_TYPE);

  if ((terminalReason === INPUT_TOO_LARGE_TERMINAL_REASON) || isApiPromptTooLongRefusal) {
    /**
     Terminal reason this size refusal carries.
     */
    const sizeRefusalTerminalReason = terminalReason === INPUT_TOO_LARGE_TERMINAL_REASON
      ? INPUT_TOO_LARGE_TERMINAL_REASON
      : API_PROMPT_TOO_LONG_TERMINAL_REASON;
    /**
     Size refusal reason from the result.
     */
    const reason = reasonFrom({
      ...optionalResultText,
      fallback: `terminal_reason ${sizeRefusalTerminalReason}`,
    },);
    l.debug(`model ${model}: input too large`,);
    return {
      attempt: {
        ...measured,
        outcome: 'input-too-large',
        reason,
      },
    };
  }

  if ((apiError === OUTPUT_LIMIT_API_ERROR) || (stopReason === OUTPUT_LIMIT_STOP_REASON)) {
    /**
     Output-limit reason from the result.
     */
    const reason = reasonFrom({
      ...optionalResultText,
      fallback: apiError === FIELD_VALUE_ABSENT
        ? `stop_reason ${OUTPUT_LIMIT_STOP_REASON}`
        : `api_error ${apiError}`,
    },);
    l.debug(`model ${model}: answer cut at the output limit`,);
    return {
      attempt: {
        ...measured,
        outcome: 'cut-at-output-limit',
        reason,
      },
    };
  }

  /**
   Whether the run refused the model for its plan usage limit, as the
   measured refusal shape.
   */
  const isPlanLimitRefusal = (parsed.is_error === true)
    && (terminalReason === PLAN_LIMIT_TERMINAL_REASON)
    && (apiError === PLAN_LIMIT_API_ERROR)
    && (apiErrorStatus === PLAN_LIMIT_STATUS)
    && (apiErrorType === PLAN_LIMIT_ERROR_TYPE);

  if (isPlanLimitRefusal) {
    /**
     Plan-limit reason naming the model and no reset time, since reset times
     the harness gives are unreliable.
     */
    const reason = `the plan's usage limit for model ${model} is reached`;
    l.debug(`model ${model}: plan usage limit reached`,);
    return {
      attempt: {
        ...measured,
        outcome: 'plan-limit-reached',
        reason,
      },
    };
  }

  if (parsed.is_error === true) {
    /**
     Error result reason from the result fields.
     */
    const reason = reasonFrom({
      ...optionalResultText,
      fallback: describeErrorReason({
        ...(apiError === FIELD_VALUE_ABSENT ? {} : { apiError, }),
        ...(terminalReason === FIELD_VALUE_ABSENT ? {} : { terminalReason, }),
        ...(apiErrorType === FIELD_VALUE_ABSENT ? {} : { apiErrorType, }),
        apiErrorStatus: parsed.api_error_status,
      },),
    },);
    l.debug(`model ${model}: error result`,);
    return {
      attempt: {
        ...measured,
        outcome: 'error-result',
        reason,
      },
    };
  }

  if (resultText === FIELD_VALUE_ABSENT) {
    /**
     Missing result field diagnostic.
     */
    const reason = 'reviewer JSON result has no string result field';
    l.debug(`model ${model}: ${reason}`,);
    return {
      attempt: {
        ...measured,
        outcome: 'invalid-json',
        reason,
      },
    };
  }

  if (resultText.trim() === '') {
    /**
     Empty answer diagnostic.
     */
    const reason = 'the reviewer returned an empty answer';
    l.debug(`model ${model}: empty answer`,);
    return {
      attempt: {
        ...measured,
        outcome: 'empty-answer',
        reason,
      },
    };
  }

  if (reportedModel.name === undefined) {
    /**
     Missing or non-unique modelUsage diagnostic.
     */
    const reason = reportedModel.problem ?? 'reviewer JSON result named no answering model';
    l.debug(`model ${model}: ${reason}`,);
    return {
      attempt: {
        ...measured,
        outcome: 'invalid-json',
        reason,
      },
    };
  }

  l.debug(`model ${model}: answered as ${reportedModel.name}`,);
  return {
    attempt: {
      ...measured,
      outcome: 'answered',
    },
    answer: resultText,
  };
}

//endregion Public API
