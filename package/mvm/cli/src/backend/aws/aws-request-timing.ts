/**
 What one direct request waited for, summed per request and written to the debug
 log: waiting for a place in the line, being answered, pauses between attempts.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 A collector of one direct Amazon request's timings.

 @example
 ```ts
 const timer = createAwsRequestTiming({ region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions in us-east-1' });
 timer.attempt(1);
 ```
 */
export type AwsRequestTiming = {
  /**
   Records the attempt number of this request.

   @param attempt - attempt number, starting at one
   */
  readonly attempt: (attempt: number,) => void;
  /**
   Records how long this attempt waited for a place in the line.

   @param milliseconds - wait before the attempt started
   */
  readonly acquired: (milliseconds: number,) => void;
  /**
   Records the time the signing and sending took, ending here.
   */
  readonly fetched: () => void;
  /**
   Records the time reading the answer body took.

   @param milliseconds - body reading time
   */
  readonly body: (milliseconds: number,) => void;
  /**
   Records the answer body's size.

   @param bytes - characters of the body
   */
  readonly bytes: (bytes: number,) => void;
  /**
   Records one pause between attempts.

   @param milliseconds - pause length as it ran
   */
  readonly pause: (milliseconds: number,) => void;
  /**
   Writes this request's timings to the debug log.

   @param outcome - how the request ended
   */
  readonly log: (outcome: string,) => void;
};

/**
 Builds a timing collector for one direct Amazon request.

 @param region - region asked

 @param service - Amazon service

 @param what - the call, as messages name it

 @returns the collector

 @example
 ```ts
 const timer = createAwsRequestTiming({ region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export function createAwsRequestTiming({
  region,
  service,
  what,
}: {
  readonly region: string;
  readonly service: string;
  readonly what: string;
},): AwsRequestTiming {
  /**
   Values collected so far.
   */
  const state = {
    attempts: 0,
    bytes: 0,
    fetchMs: 0,
    fetchStartedAt: 0,
    lineWaitMs: 0,
    pauseCount: 0,
    pauseMs: 0,
    startedAt: performance.now(),
  };
  return {
    attempt: function recordAttempt(number: number,): void {
      state.attempts = number;
    },
    acquired: function recordAcquired(milliseconds: number,): void {
      state.lineWaitMs += milliseconds;
      state.fetchStartedAt = performance.now();
    },
    fetched: function recordFetched(): void {
      state.fetchMs += performance.now() - state.fetchStartedAt;
    },
    body: function recordBody(milliseconds: number,): void {
      state.fetchMs += milliseconds;
    },
    bytes: function recordBytes(count: number,): void {
      state.bytes = count;
    },
    pause: function recordPause(milliseconds: number,): void {
      state.pauseMs += milliseconds;
      state.pauseCount += 1;
    },
    log: function recordLog(outcome: string,): void {
      l.debug(`aws timing ${what}: region=${region} service=${service} outcome=${outcome} attempts=${String(state.attempts,)} pauses=${String(state.pauseCount,)} bytes=${String(state.bytes,)} lineWaitMs=${state.lineWaitMs
        .toFixed(1,)} fetchMs=${state.fetchMs
          .toFixed(1,)} pauseMs=${state.pauseMs
            .toFixed(1,)} totalMs=${(performance.now() - state.startedAt).toFixed(1,)}`,);
    },
  };
}
