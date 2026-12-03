/**
 Reads the four `agent-browser` answers a page load leaves: the measurement, the console, the page
 errors and the request log.

 Each answer is read through the envelope and the schema of `read-an-agent-browser-answer.ts`, so
 an answer that does not fit is reported by name on standard error and never read as data.

 @module
 */

import {
  array,
  object,
  optional,
  string,
  unknown
} from 'valibot';

import type { BrowserCommandResult } from './browse-with-agent-browser.ts';
import type { PageMetrics } from './page-metrics.ts';
import {
  payloadOf,
  schemaOrMarker,
  UNREADABLE_TEXT
} from './read-an-agent-browser-answer.ts';

/**
 How many characters of an error record the report keeps when the record carries no text.
 */
const ERROR_TEXT_LIMIT = 300;

/**
 How many characters of a failure's own message a measurement keeps.
 */
const FAILURE_TEXT_LIMIT = 400;

/**
 One console message the page printed, as `agent-browser console` keeps it.

 @internal
 */
export type ConsoleEntry = {
  /**
   The console method, such as `log` or `error`.
   */
  readonly level: string;
  /**
   The message text, which is what the report names.
   */
  readonly text: string;
};

/**
 One request the browser tracked, with the status it ended on when it ended.

 @internal
 */
export type TrackedRequest = {
  /**
   Absolute URL requested.
   */
  readonly url: string;
  /**
   HTTP method.
   */
  readonly method: string;
  /**
   What the browser asked for it as, such as `Document` or `Image`.
   */
  readonly resourceType: string;
  /**
   Response status, absent when the request never answered.
   */
  readonly status?: number;
};

/**
 The in-page probe's answer for one load, or what came back instead of one.

 @internal
 */
export type Measurement =
  | {
    readonly status: 'measured';
    readonly metrics: PageMetrics
  }
    | {
      readonly status: 'unreadable';
      readonly detail: string
    };

/**
 The shape of one console message.
 */
const CONSOLE_MESSAGE = object({
  type: string(),
  text: string(),
},);

/**
 The shape of a `network requests` answer.
 */
const REQUESTS_ANSWER = object({
  requests: array(object({
    url: string(),
    method: string(),
    resourceType: string(),
    status: optional(unknown(),),
  },),),
},);

/**
 The shape of an `eval` answer, whose `result` is the probe's measurement.
 */
const MEASURED_PAGE_ANSWER = object({ result: unknown(), },);

/**
 Reads the console messages of one load.

 @param result - The `console` command's answer.

 @returns One entry per message, empty when the answer could not be read.
 */
function consoleMessagesOf({ result, }: { readonly result: BrowserCommandResult; },): readonly ConsoleEntry[] {
  /**
   The command's payload, read before it is checked against its shape.
   */
  const payload = payloadOf({
    result,
    commandName: 'console',
  },);
  if (!payload.readable) return [];
  /**
   The payload as a list of console messages.
   */
  const answer = schemaOrMarker({
    payload: payload.value,
    schema: object({ messages: array(CONSOLE_MESSAGE,), },),
    commandName: 'console',
  },);
  if (answer === UNREADABLE_TEXT) return [];
  /**
   The messages as the record keeps them.
   */
  const entries: ConsoleEntry[] = [];
  for (const message of answer.messages) {
    entries.push({
      level: message.type,
      text: message.text,
    },);
  }
  return entries;
}

/**
 Reads the uncaught page errors of one load.

 @param result - The `errors` command's answer.

 @returns One text per error, empty when the answer could not be read.
 */
function pageErrorsOf({ result, }: { readonly result: BrowserCommandResult; },): readonly string[] {
  /**
   The command's payload, read before it is checked against its shape.
   */
  const payload = payloadOf({
    result,
    commandName: 'errors',
  },);
  if (!payload.readable) return [];
  /**
   The payload as a list of page errors.
   */
  const answer = schemaOrMarker({
    payload: payload.value,
    schema: object({ errors: array(unknown(),), },),
    commandName: 'errors',
  },);
  if (answer === UNREADABLE_TEXT) return [];
  return answer.errors
    .map(function asText(error,) {
      if (((typeof error) === 'object') && (error !== null)
        && Object.hasOwn(
          error,
          'text',
        )) {
      /**
       The error record's own text, when it holds one.
       */
        const {text} = (error as { readonly text: unknown; });
        if ((typeof text) === 'string') return text;
      }
      return JSON.stringify(error,)
        .slice(
        0,
        ERROR_TEXT_LIMIT,
        );
    },);
}

/**
 Reads the requests the browser tracked during one load.

 @param result - The `network requests` command's answer.

 @returns One record per request, empty when the answer could not be read.
 */
function trackedRequestsOf({ result, }: { readonly result: BrowserCommandResult; },): readonly TrackedRequest[] {
  /**
   The command's payload, read before it is checked against its shape.
   */
  const payload = payloadOf({
    result,
    commandName: 'network requests',
  },);
  if (!payload.readable) return [];
  /**
   The payload as a list of tracked requests.
   */
  const answer = schemaOrMarker({
    payload: payload.value,
    schema: REQUESTS_ANSWER,
    commandName: 'network requests',
  },);
  if (answer === UNREADABLE_TEXT) return [];
  /**
   The requests as the record keeps them, with a status only where the browser gave one.
   */
  const tracked: TrackedRequest[] = [];
  for (const request of answer.requests) {
    tracked.push({
      url: request.url,
      method: request.method,
      resourceType: request.resourceType,
      ...(typeof request.status) === 'number' ? { status: request.status, } : {},
    },);
  }
  return tracked;
}

/**
 Reads the probe's answer for one load.

 @param result - The `eval` command's answer.

 @returns The measurement, or why the answer held none.
 */
function measurementOf({ result, }: { readonly result: BrowserCommandResult; },): Measurement {
  /**
   The command's payload, read before it is checked against its shape.
   */
  const payload = payloadOf({
    result,
    commandName: 'eval',
  },);
  if (!payload.readable) {
    return {
      status: 'unreadable',
      detail: payload.failure === ''
        ? result.stderr
          .trim()
          .slice(
          0,
          FAILURE_TEXT_LIMIT,
          )
        : payload.failure
          .slice(
          0,
          FAILURE_TEXT_LIMIT,
          ),
    };
  }
  /**
   The payload as the probe's measurement.
   */
  const answer = schemaOrMarker({
    payload: payload.value,
    schema: MEASURED_PAGE_ANSWER,
    commandName: 'eval',
  },);
  if (answer === UNREADABLE_TEXT) {
    return {
      status: 'unreadable',
      detail: 'the probe answered no object',
    };
  }
  // The probe is this package's own code and declares this type, so its answer is taken as one
  // rather than re-checked field by field; the control run proves the shape end to end.
  return {
    status: 'measured',
    metrics: answer.result as PageMetrics,
  };
}

/**
 Everything the four answers of one load say.

 @internal
 */
export type LoadAnswers = {
  /**
   What the probe measured, or why nothing could be measured.
   */
  readonly measurement: Measurement;
  /**
   Console messages the page printed during the load.
   */
  readonly consoleMessages: readonly ConsoleEntry[];
  /**
   Uncaught page errors the browser reported during the load.
   */
  readonly pageErrors: readonly string[];
  /**
   Requests the browser tracked during the load.
   */
  readonly trackedRequests: readonly TrackedRequest[];
};

/**
 Reads the four answers a load leaves.

 @param answers - The `eval`, `console`, `errors` and `network requests` results, in that order.

 @returns What the four answers say, with an unreadable one left empty.
 */
export function readLoadAnswers({ answers }: {
  readonly answers: {
    readonly evaluation: BrowserCommandResult;
    readonly console: BrowserCommandResult;
    readonly errors: BrowserCommandResult;
    readonly requests: BrowserCommandResult;
  };
}): LoadAnswers {
  return {
    measurement: measurementOf({ result: answers.evaluation, },),
    consoleMessages: consoleMessagesOf({ result: answers.console, },),
    pageErrors: pageErrorsOf({ result: answers.errors, },),
    trackedRequests: trackedRequestsOf({ result: answers.requests, },),
  };
}
