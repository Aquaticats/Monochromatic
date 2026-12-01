/**
 Which failed reads of the provider's state may be sent again, one read of it as a
 wait gets it, and the sentence counting the reads that failed.

 Every wait of this backend follows state that changes on its own: a project's
 listing, one instance, one image. A read the provider refuses as a wrong request
 says the caller asked wrongly, and no number of repeats mends a missing right or
 a signature the API will not accept. Every other failed read says nothing about
 the state the wait follows, so the wait reads again inside its own bound, keeps
 what the last answering read said, and says what failed when the bound ends it.

 The statuses here are one policy, not one per resource: the provider's own
 clients decide which answer means "ask again", and a wait over a listing, over
 one machine and over one image are all asking the same API the same question
 about different rows.

 The read a command resolves a machine by is not a wait, and it is sent again by
 these same statuses: `./resolving-reads.ts` states how many reads it may make and
 what its bound says, and every command that finds a machine by the listing reads
 it through that module's one function.

 @module
 */

import {
  OvhApiError,
  OvhUnreadableAnswerError,
} from './api.ts';

//region Constants

/**
 Status at which the server gave up waiting on a request it had received, which
 says nothing about the request itself.
 */
const STATUS_REQUEST_TIMEOUT = 408;

/**
 Status at which the provider says the caller sent too many requests and may send
 the same one later.
 */
const STATUS_TOO_MANY_REQUESTS = 429;

/**
 Status at which the provider says it cannot serve the request for now.
 */
const STATUS_SERVICE_UNAVAILABLE = 503;

/**
 Status at which a gateway gave up waiting for the provider to answer.
 */
const STATUS_GATEWAY_TIMEOUT = 504;

/**
 First status of the range in which the server failed to answer the question
 asked, whatever the reason.
 */
const SERVER_ERROR_FIRST = 500;

/**
 One past the last status of the server-error range, the exclusive bound of
 {@link SERVER_ERROR_FIRST}.
 */
const SERVER_ERROR_END = 600;

/**
 Statuses at which OVHcloud says it is busy with the request rather than that the
 request was wrong, so the same request may be sent again.

 The three the provider's own client repeats, and it repeats nothing else
 (`github.com/ovh/sdk-python`, `src/ovhcloud/_core/_retry.py`, `_RETRYABLE_STATUS`:
 "the server says it is overloaded or not available for now",
 and not that the request was wrong), plus the status at which the server gave up
 on a request it did receive.
 */
const REPEATABLE_STATUSES: ReadonlySet<number> = new Set([
  STATUS_REQUEST_TIMEOUT,
  STATUS_TOO_MANY_REQUESTS,
  STATUS_SERVICE_UNAVAILABLE,
  STATUS_GATEWAY_TIMEOUT,
],);

//endregion Constants

//region Which read may be sent again

/**
 Whether a status the provider answered says the same read may be sent again.

 A read a wait makes changes nothing and asks one question, so repeating it costs
 one request and risks nothing: the statuses here are the ones whose answer is not
 an answer about the request. Everything else is the provider saying the request
 itself is wrong (a missing right, a signature it will not accept, a project it
 does not hold), which no number of repeats mends.
 
 @param status - HTTP status the provider answered with
 
 @returns whether a read answered with that status may be repeated
 
 @example
 ```ts
 isRepeatableStatus({ status: 500 }); // true
 isRepeatableStatus({ status: 403 }); // false
 ```
 */
export function isRepeatableStatus({ status }: {
  readonly status: number;
},): boolean {
  return REPEATABLE_STATUSES.has(status,)
    || ((status >= SERVER_ERROR_FIRST) && (status < SERVER_ERROR_END));
}

//endregion Which read may be sent again

//region One read of the provider's state

/**
 One read of the provider's state as a wait got it: the state itself, or what the
 provider said instead of it.

 A read that gave no state is not an empty one: it says nothing about what the
 wait follows, so a wait keeps what it last read and this answer's words say why
 it could not read anything.
 */
export type AnsweredRead<T> = {
  /**
   Which of the two answers this read gave.
   */
  readonly kind: 'answer';
  /**
   The state this read read.
   */
  readonly value: T;
};

/**
 One read of the provider's state that gave no state, with what came back
 instead of it.
 */
export type FailedRead = {
  /**
   What the provider said, or what came back instead of the state.
   */
  readonly detail: string;
  /**
   Which of the two answers this read gave.
   */
  readonly kind: 'failed';
};

/**
 Which of the two answers one read gave.
 */
export type ReadAttempt<T> = AnsweredRead<T> | FailedRead;

/**
 Reads the provider's state once for a wait, telling a read that gave no answer
 from one that gave an answer of the wrong shape.

 The read itself is the resource reader of `./api-resources.ts`, so the shape
 checked is that reader's own: a listing that is not an array, or one resource
 that is not the body this backend reads, arrives here already as
 {@link OvhUnreadableAnswerError}. Only a failure repeating cannot mend is thrown,
 which is one that says the caller asked wrongly.
 
 @param read - one resource read, such as `() => getInstance({ instanceId })`
 
 @returns the state this read read, or the words the failure carries
 
 @throws {@link OvhApiError} when the provider answered a status that says the
 request itself is wrong
 
 @example
 ```ts
 const read = await readForWait({ read: () => listInstances() });
 ```
 */
export async function readForWait<T>({ read }: {
  readonly read: () => Promise<T>;
},): Promise<ReadAttempt<T>> {
  try {
    return {
      kind: 'answer',
      value: await read(),
    };
  }
  catch (error: unknown) {
    if (error instanceof OvhApiError) {
      if (isRepeatableStatus({ status: error.status, },)) {
        return {
          detail: error.message,
          kind: 'failed',
        };
      }
      throw error;
    }
    if (error instanceof OvhUnreadableAnswerError) {
      return {
        detail: error.message,
        kind: 'failed',
      };
    }
    throw error;
  }
}

//endregion One read of the provider's state

//region Saying the reads that failed

/**
 Says how many reads of one resource failed and with what, counting the same words
 once, so a provider that answers the same error every time is said once.
 
 @param readFailures - every read that gave no answer, in the words it gave
 
 @param subject - what was read, as a noun phrase the sentence can name, such as `the project's listing`
 
 @returns the sentence naming the count and the words each answer gave
 
 @example
 ```ts
 failedReadsSentence({ readFailures: ['OVHcloud GET ... answered 500: Internal server error'], subject: "the project's listing" });
 ```
 */
export function failedReadsSentence({
  readFailures,
  subject,
}: {
  readonly readFailures: readonly string[];
  readonly subject: string;
},): string {
  /**
   How many reads gave no answer.
   */
  const count = readFailures.length;
  /**
   How many times each answer was given, in the order first met.
   */
  const times = new Map<string, number>();
  for (const detail of readFailures) {
    times.set(
      detail,
      (times.get(detail,) ?? 0) + 1,
    );
  }
  if (times.size === 1) {
    /**
     The one answer every failed read gave.
     */
    const [detail,] = times.keys();
    return (count === 1)
      ? `one read of ${subject} failed, with ${String(detail,)}`
      : `${String(count,)} reads of ${subject} failed, each with ${String(detail,)}`;
  }
  /**
   One entry per distinct answer, each with how many reads gave it.
   */
  const causes: string[] = [];
  for (const [detail, met,] of times) {
    causes.push(`${detail} (${String(met,)} ${(met === 1) ? 'time' : 'times'})`,);
  }
  return `${String(count,)} reads of ${subject} failed: ${causes.join('; ',)}`;
}

//endregion Saying the reads that failed
