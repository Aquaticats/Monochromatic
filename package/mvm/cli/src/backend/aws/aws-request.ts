/**
 Signed direct HTTPS requests to Amazon, with today's deadline, abort signal,
 refusal mapping and read retry.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  AWS_CALL_ATTEMPTS,
  awsCallDeadlineMs,
  awsProfile,
} from './config.ts';
import {
  awsCredentialsProvider,
  type AwsCredentials,
} from './aws-credentials.ts';
import { refusalWords, } from './aws-refusal-parser.ts';
import { createAwsRequestTiming, } from './aws-request-timing.ts';
import { createCallLine, } from './calls-in-line.ts';
import { maskAwsText, } from './masking.ts';
import {
  type AwsNotSentError,
  AwsSignInError,
  AwsUncertainError,
} from './failure.ts';
import type {
  AwsAnswerProtocol,
  AwsChangeSendState,
  AwsDirectService,
  AwsHttpAnswer,
  AwsRequestOptions,
} from './aws-request-types.ts';
import { urlOf, } from './aws-request-endpoint.ts';
import { signedFetch, } from './aws-request-signed-fetch.ts';
import {
  awsRetryPauseMs,
  deadlineError,
  isRetryableAnswer,
  noAnswerError,
  notSentError,
  refusalError,
  refusalMayHaveActed,
} from './aws-request-errors.ts';

export type {
  AwsAnswerProtocol,
  AwsChangeSendState,
  AwsDirectService,
  AwsHttpAnswer,
  AwsRequestOptions,
} from './aws-request-types.ts';
export { AWS_API_URL_ENV, } from './aws-request-endpoint.ts';
export { awsRetryPauseMs, } from './aws-request-errors.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Direct reads that may be signed and sent at once.

 Derived from the memory budget the `aws` program line keeps (`runner.ts`):
 six programs take about 650 MiB. The trial of 2026-12-26 read all 23 enabled
 regions of its account at once in one process at 259,412 KiB peak, well under
 that budget, and each page's tree is converted and dropped now, so 24 admits
 one more than that account's regions and leaves room to spare.
 */
export const AWS_DIRECT_READS_AT_ONCE = 24;

/**
 The line every signed request stands in.
 */
const inDirectLine = createCallLine(AWS_DIRECT_READS_AT_ONCE,);

//region Request

/**
 Waits for the given milliseconds when no test pause is handed in.

 @param milliseconds - how long to wait
 */
async function realPause(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 Sends one signed request to Amazon and returns its 2xx body.

 A read that gets no answer, a throttling code or a 5xx status is asked again,
 up to {@link AWS_CALL_ATTEMPTS} attempts, after a pause that doubles from one
 second to twenty. Any other refusal, and every refusal of a write, ends at
 once.

 @param options - service, region, operation, body, read flag and bounds

 @returns the status and body of the 2xx answer

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsNotSentError} when no attempt reached `fetch` and the change may use `aws`

 @throws {@link AwsCallError} when Amazon refuses, the deadline passes or no answer arrives

 @throws {@link AwsUncertainError} when a change's answer was lost, unreadable or a refusal may have acted

 @example
 ```ts
 const answer = await sendAwsRequest({ body: 'Action=DescribeRegions&Version=2016-11-15', operation: 'DescribeRegions', protocol: 'query', read: true, region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export async function sendAwsRequest(
  options: AwsRequestOptions,
): Promise<AwsHttpAnswer> {
  /**
   Bound inputs of this call.
   */
  const {
    body,
    credentials = awsCredentialsProvider(),
    method = 'POST',
    operation,
    pause,
    path,
    protocol,
    query,
    read,
    region,
    retryWrite,
    sendState: sharedSendState,
    service,
    signal,
    target,
    what,
  } = options;
  /**
   Whether any attempt of this change has called `fetch`, shared by every
   call that sends the same body or token.
   */
  const sendState: AwsChangeSendState = sharedSendState ?? { sent: false, };
  /**
   Profile every call names, as error messages name it.
   */
  const profile = awsProfile();
  /**
   Milliseconds this whole call may take, pauses included.
   */
  const deadlineMs = awsCallDeadlineMs();
  /**
   Moment the deadline passes.
   */
  const deadlineAt = Date.now() + deadlineMs;
  /**
   Waits the given milliseconds; the real wait unless a test hands one in.
   */
  const pauseFor = pause ?? realPause;
  /**
   Timings of this request, written to the debug log at its end.
   */
  const timer = createAwsRequestTiming({
    region,
    service,
    what,
  },);
  /**
   Whether the caller's signal has aborted; read through a call so a check
   before an await does not narrow the check after one.

   @returns whether the caller aborted
   */
  function callerAborted(): boolean {
    return signal?.aborted === true;
  }
  /**
   Failure of a request that ended before Amazon answered. It is marked as
   never sent only when the deadline ended it before any attempt called
   `fetch`: a caller who stopped the change wants nobody to send it, so the
   `aws` program must not take it over.

   @returns error to throw
   */
  function endedBeforeItsAnswer(): AwsUncertainError | AwsNotSentError {
    /**
     Failure naming the deadline.
     */
    const failure = deadlineError({
      deadlineMs,
      what,
    },);
    return (sendState.sent || callerAborted()) ? failure : notSentError({
      error: failure,
      what,
    },);
  }
  /**
   Attempts allowed: one for a change without a safe repeat,
   {@link AWS_CALL_ATTEMPTS} for a read or a change that may safely be asked again.
   */
  const mostAttempts = (read || (retryWrite === true)) ? AWS_CALL_ATTEMPTS : 1;
  /**
   Waits before a read is asked again.

   @param attempt - the attempt that just failed, starting at one

   @param why - what it failed with, as the log line says it

   @throws {@link AwsCallError} when the deadline would pass during the pause
   */
  async function pauseBeforeAnother({
    attempt,
    why,
  }: {
    readonly attempt: number;
    readonly why: string;
  },): Promise<void> {
    /**
     Pause before the next attempt.
     */
    const pauseMs = awsRetryPauseMs(attempt,);
    if ((Date.now() + pauseMs) >= deadlineAt) {
      timer.log('deadline',);
      throw deadlineError({
        deadlineMs,
        what,
      },);
    }
    l.debug(`aws ${what} ${why}; asking again after ${String(pauseMs,)}ms`,);
    /**
     Moment the pause starts.
     */
    const pauseStarted = performance.now();
    await pauseFor(pauseMs,);
    timer.pause(performance.now() - pauseStarted,);
  }
  /**
   URL this request goes to.
   */
  const url = urlOf({
    ...((path === undefined) ? {} : { path, }),
    ...((query === undefined) ? {} : { query, }),
    region,
    service,
  },);
  /**
   Credentials one attempt signs with, or a failure marked as never sent when
   no attempt of this change has called `fetch`.

   @returns credentials for this attempt

   @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

   @throws {@link AwsCallError} when credentials could not be read
   */
  async function credentialsForAttempt(): Promise<AwsCredentials> {
    try {
      return await credentials.get();
    }
    catch (error: unknown) {
      l.debug(`aws ${what}: credentials could not be read: ${maskAwsText(caughtValueText(error,),)}`,);
      if ((!sendState.sent) && (!callerAborted())
        && (!(error instanceof AwsSignInError)))
        throw notSentError({
          error,
          what,
        },);
      throw error;
    }
  }
  for (let attempt = 1; ; attempt += 1) {
    if (callerAborted() || (Date.now() >= deadlineAt)) {
      timer.log('deadline',);
      throw endedBeforeItsAnswer();
    }
    timer.attempt(attempt,);
    // One export-credentials call is shared by every request that starts together.
    /**
     Credentials this attempt signs with.
     */
    // oxlint-disable-next-line no-await-in-loop -- credentials are read before each attempt
    const credentialsNow = await credentialsForAttempt();
    /**
     Milliseconds left before the deadline.
     */
    const remainingMs = deadlineAt - Date.now();
    if (callerAborted() || (remainingMs <= 0)) {
      timer.log('deadline',);
      throw endedBeforeItsAnswer();
    }
    /**
     Signal the deadline gives this attempt.
     */
    const timeoutSignal = AbortSignal.timeout(Math.max(
      1,
      remainingMs,
    ),);
    /**
     Signal that ends this attempt: the deadline and the caller's own.
     */
    const attemptSignal = (signal === undefined)
      ? timeoutSignal
      : AbortSignal.any([
        timeoutSignal,
        signal,
      ],);
    /**
     Moment this attempt starts waiting for a place in the line.
     */
    const beforeLine = performance.now();
    /**
     Outcome of signing and sending this attempt.
     */
    // oxlint-disable-next-line no-await-in-loop -- one signed request per attempt
    const [fetchOutcome] = await Promise.allSettled([
      inDirectLine(async function sendAttempt() {
        timer.acquired(performance.now() - beforeLine,);
        /**
         Outcome of this signed send.
         */
        const [sent] = await Promise.allSettled([
          signedFetch({
            body,
            credentials: credentialsNow,
            method,
            protocol,
            region,
            sendState,
            service,
            signal: attemptSignal,
            ...((target === undefined) ? {} : { target, }),
            url,
          },),
        ],);
        timer.fetched();
        if (sent.status === 'rejected')
          throw sent.reason;
        return sent.value;
      },),
    ],);
    if (fetchOutcome.status === 'rejected') {
      if (timeoutSignal.aborted || callerAborted()) {
        timer.log('deadline',);
        throw endedBeforeItsAnswer();
      }
      /**
       Failure words before masking.
       */
      const reason = caughtValueText(fetchOutcome.reason,);
      l.debug(`aws ${what} got no answer: ${maskAwsText(reason,)}`,);
      if (!sendState.sent)
        throw notSentError({
          error: fetchOutcome.reason,
          what,
        },);
      // A connection that drops is asked again for a read, as the `aws` program does.
      if (attempt < mostAttempts) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts
        await pauseBeforeAnother({
          attempt,
          why: 'got no answer',
        },);
        continue;
      }
      timer.log('no-answer',);
      throw noAnswerError({
        profile,
        reason,
        what,
      },);
    }
    /**
     Response of this attempt.
     */
    const response = fetchOutcome.value;
    /**
     Moment the body reading starts.
     */
    const bodyStarted = performance.now();
    /**
     Outcome of reading this answer's body.
     */
    // oxlint-disable-next-line no-await-in-loop -- the body of this attempt
    const [bodyOutcome] = await Promise.allSettled([
      response.text(),
    ],);
    timer.body(performance.now() - bodyStarted,);
    if (bodyOutcome.status === 'rejected') {
      if (timeoutSignal.aborted || callerAborted()) {
        timer.log('deadline',);
        throw deadlineError({
          deadlineMs,
          what,
        },);
      }
      /**
       Failure words before masking.
       */
      const reason = caughtValueText(bodyOutcome.reason,);
      l.debug(`aws ${what} answered a body that could not be read: ${maskAwsText(reason,)}`,);
      // A connection that drops is asked again for a read, as the `aws` program does.
      if (attempt < mostAttempts) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts
        await pauseBeforeAnother({
          attempt,
          why: 'answered a body that could not be read',
        },);
        continue;
      }
      timer.log('no-answer',);
      throw noAnswerError({
        profile,
        reason,
        what,
      },);
    }
    /**
     Body of this answer.
     */
    const text = bodyOutcome.value;
    timer.bytes(text.length,);
    if (response.ok) {
      timer.log('ok',);
      return {
        status: response.status,
        text,
      };
    }
    /**
     Error-type header a REST-JSON service sends, empty when absent.
     */
    const headerCode = response.headers
      .get('x-amzn-errortype',)
      ?? undefined;
    /**
     Code of this refusal, read before deciding whether to ask again.
     */
    const { code, } = refusalWords({
      body: text,
      ...((headerCode === undefined) ? {} : { headerCode, }),
      protocol,
      status: response.status,
    });
    if ((attempt < mostAttempts) && isRetryableAnswer({
      code,
      status: response.status,
    },)) {
      // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts
      await pauseBeforeAnother({
        attempt,
        why: `answered HTTP ${String(response.status,)} (${code})`,
      },);
      continue;
    }
    timer.log(`http-${String(response.status,)}`,);
    /**
     Refusal this attempt ended with.
     */
    const refusal = refusalError({
      body: text,
      ...((headerCode === undefined) ? {} : { headerCode, }),
      operation,
      profile,
      protocol,
      status: response.status,
      what,
    },);
    if ((!read) && (!(refusal instanceof AwsSignInError))
      && refusalMayHaveActed({
        code,
        status: response.status,
      },))
      throw new AwsUncertainError(refusal.message,);
    throw refusal;
  }
}

//endregion Request
