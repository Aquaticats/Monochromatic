/**
 One signed HTTPS request to Amazon through `aws4fetch`, with the deadline and
 abort signal every `aws` call of today has, Amazon's refusals turned into the
 same `AwsCallError` and `AwsSignInError` lines `failure.ts` gives, and a
 growing pause for throttling and 5xx answers, only to reads.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { AwsV4Signer, } from 'aws4fetch';

import {
  AWS_CALL_ATTEMPTS,
  AWS_CALL_DEADLINE_ENV,
  awsCallDeadlineMs,
  awsProfile,
} from './config.ts';
import {
  awsCredentialsProvider,
  type AwsCredentialsProvider,
} from './aws-credentials.ts';
import {
  refusalWords,
  type AwsRefusalWords,
} from './aws-refusal-parser.ts';
import {
  AwsCallError,
  AwsSignInError,
  awsFailureOf,
  profileWords,
} from './failure.ts';
import { maskAwsText, } from './masking.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming a local test server that stands in for Amazon's
 API roots: `http://127.0.0.1:<port>` or `http://localhost:<port>`.
 */
export const AWS_API_URL_ENV = 'MVM_AWS_API_URL';

/**
 One local API root, without a trailing slash.
 */
const LOCAL_API_ROOT = /^http:\/\/(127\.0\.0\.1|localhost):\d+$/;

/**
 Exit status the AWS CLI gives Amazon's refusal (`awscli/constants.py`,
 `CLIENT_ERROR_RC`).
 */
const CLI_REFUSAL_STATUS = 254;

/**
 First pause before asking a read again, in milliseconds. The installed
 botocore backoff uses a throttling base scale of one second and doubles it
 (`botocore/retries/standard.py`, `ExponentialBackoff`).
 */
const RETRY_FIRST_PAUSE_MS = 1_000;

/**
 Longest pause between two attempts, in milliseconds, taken from botocore's
 `_MAX_BACKOFF` of twenty seconds.
 */
const RETRY_MAX_PAUSE_MS = 20_000;

/**
 HTTP status asking again later.
 */
const TOO_MANY_REQUESTS_STATUS = 429;

/**
 First server-error status.
 */
const FIRST_SERVER_ERROR_STATUS = 500;

/**
 Last server-error status.
 */
const LAST_SERVER_ERROR_STATUS = 599;

/**
 Amazon's codes that mean the request came too fast.
 */
const THROTTLING_CODES: ReadonlySet<string> = new Set([
  'RequestLimitExceeded',
  'SlowDown',
  'Throttling',
  'ThrottlingException',
  'TooManyRequestsException',
]);

//endregion Constants

//region Types

/**
 Amazon services these requests go to.
 */
export type AwsDirectService = 'ec2' | 'pricing' | 'servicequotas';

/**
 The answer protocol of the service: EC2 Query XML or JSON.
 */
export type AwsAnswerProtocol = 'json' | 'query';

/**
 What one signed request needs.

 @example
 ```ts
 const answer = await sendAwsRequest({ body: 'Action=DescribeRegions&Version=2016-11-15', operation: 'DescribeRegions', protocol: 'query', read: true, region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export type AwsRequestOptions = {
  readonly body: string;
  readonly credentials?: AwsCredentialsProvider;
  readonly operation: string;
  /**
   Function that waits the given milliseconds; tests record its calls.
   */
  readonly pause?: (milliseconds: number,) => Promise<void>;
  readonly protocol: AwsAnswerProtocol;
  /**
   Whether the request only reads, which alone may be asked again.
   */
  readonly read: boolean;
  readonly region: string;
  readonly service: AwsDirectService;
  readonly signal?: AbortSignal;
  /**
   `x-amz-target` of a JSON service operation.
   */
  readonly target?: string;
  readonly what: string;
};

/**
 A 2xx answer of Amazon.

 @example
 ```ts
 const answer: AwsHttpAnswer = { status: 200, text: '{}' };
 ```
 */
export type AwsHttpAnswer = {
  readonly status: number;
  readonly text: string;
};

//endregion Types

//region Pauses

/**
 The pause before asking attempt `attempt + 1` after one refusal: one second,
 doubled each time, capped at twenty.

 @param attempt - the attempt that just failed, starting at one

 @returns milliseconds to wait

 @example
 ```ts
 awsRetryPauseMs(1); // 1000
 ```
 */
export function awsRetryPauseMs(attempt: number,): number {
  return Math.min(
    RETRY_FIRST_PAUSE_MS * (2 ** (attempt - 1)),
    RETRY_MAX_PAUSE_MS,
  );
}

//endregion Pauses

//region Endpoint

/**
 The URL one service and region answers at.

 @param service - Amazon service

 @param region - region asked

 @returns its URL

 @throws {@link AwsCallError} when {@link AWS_API_URL_ENV} names no local address
 */
function urlOf(service: AwsDirectService, region: string,): string {
  /**
   Local test root from the environment, empty when unset.
   */
  const localRoot = (process.env[AWS_API_URL_ENV] ?? '')
    .trim();
  if (localRoot !== '') {
    if (!LOCAL_API_ROOT.test(localRoot,)) {
      throw new AwsCallError(
        `${AWS_API_URL_ENV} may name only http://127.0.0.1:<port> or http://localhost:<port>`,
      );
    }
    return `${localRoot.replace(
      /\/$/,
      '',
    )}/${service}/${region}`;
  }
  switch (service) {
    case 'ec2':
      return `https://ec2.${region}.amazonaws.com/`;
    case 'servicequotas':
      return `https://servicequotas.${region}.amazonaws.com/`;
    case 'pricing':
      return `https://api.pricing.${region}.amazonaws.com/`;
  }
}

/**
 Content type of one protocol.

 @param protocol - answer protocol

 @returns its content type
 */
function contentTypeOf(protocol: AwsAnswerProtocol,): string {
  return (protocol === 'query')
    ? 'application/x-www-form-urlencoded; charset=utf-8'
    : 'application/x-amz-json-1.1';
}

//endregion Endpoint

//region Errors

/**
 The error a call past its deadline becomes, worded as `runner.ts` words it.

 @param what - the call, as messages name it

 @param deadlineMs - milliseconds the call had

 @returns the error to throw
 */
function deadlineError(what: string, deadlineMs: number,): AwsCallError {
  return new AwsCallError(
    `aws ${what} did not finish before its ${String(deadlineMs,)}ms deadline; set ${AWS_CALL_DEADLINE_ENV} to give it longer`,
  );
}

/**
 The error a failed connection or an answer whose body could not be read becomes.

 @param what - the call, as messages name it

 @param profile - profile every call names

 @param reason - what the failure said, before masking

 @returns the error to throw
 */
function noAnswerError({ profile, reason, what }: {
  readonly profile: string;
  readonly reason: string;
  readonly what: string;
},): AwsCallError {
  return new AwsCallError(
    `aws ${what} got no answer: ${maskAwsText(reason,)}; check the sign-in with \`aws sso login${profileWords(profile)}\`, check what the account may do at package/mvm/cli/src/backend/aws/permissions/README.md, and run the command again`,
  );
}

/**
 Turns one refusal answer into today's error: the CLI's own words with
 Amazon's code and message, masked, through {@link awsFailureOf}.

 @param status - HTTP status of the answer

 @param operation - AWS operation name (`DescribeRegions`)

 @param protocol - answer protocol

 @param body - refusal body

 @param profile - profile every call names

 @param what - the call, as messages name it

 @returns the sign-in error or the call error today gives
 */
function refusalError({
  body,
  operation,
  profile,
  protocol,
  status,
  what,
}: {
  readonly body: string;
  readonly operation: string;
  readonly profile: string;
  readonly protocol: AwsAnswerProtocol;
  readonly status: number;
  readonly what: string;
},): AwsCallError | AwsSignInError {
  /**
   Code and message read from the body.
   */
  const refusal: AwsRefusalWords = refusalWords({
    body,
    protocol,
    status,
  });
  /**
   Words AWS CLI prints for the same refusal before its own prefix.
   */
  const said = `An error occurred (${refusal.code}) when calling the ${operation} operation: ${refusal.message}`;
  return awsFailureOf({
    profile,
    said,
    status: CLI_REFUSAL_STATUS,
    what,
  },);
}

/**
 Whether an answer asks for another try: a throttling code or a 5xx status.

 @param status - HTTP status

 @param code - Amazon's error code, empty when none was read

 @returns whether a read may be asked again
 */
function isRetryableAnswer(status: number, code: string,): boolean {
  return (status === TOO_MANY_REQUESTS_STATUS)
    || ((status >= FIRST_SERVER_ERROR_STATUS) && (status <= LAST_SERVER_ERROR_STATUS))
    || THROTTLING_CODES.has(code,);
}

//endregion Errors

//region Request

/**
 Sends one signed request to Amazon and returns its 2xx body.

 A read whose answer carries a throttling code or a 5xx status is asked again,
 up to {@link AWS_CALL_ATTEMPTS} attempts, after a pause that doubles from one
 second to twenty. Any other refusal, and every refusal of a write, ends at
 once.

 @param options - service, region, operation, body, read flag and bounds

 @returns the status and body of the 2xx answer

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses, the deadline passes or no answer arrives

 @example
 ```ts
 const answer = await sendAwsRequest({ body: 'Action=DescribeRegions&Version=2016-11-15', operation: 'DescribeRegions', protocol: 'query', read: true, region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export async function sendAwsRequest({
  body,
  credentials = awsCredentialsProvider(),
  operation,
  pause,
  protocol,
  read,
  region,
  service,
  signal,
  target,
  what,
}: AwsRequestOptions,): Promise<AwsHttpAnswer> {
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
  const pauseFor = pause ?? (async function realPause(milliseconds: number,): Promise<void> {
    await wait(milliseconds,);
  });
  /**
   Whether the caller's signal has aborted; read through a call so a check
   before an await does not narrow the check after one.

   @returns whether the caller aborted
   */
  const callerAborted = (): boolean => signal?.aborted === true;
  /**
   Attempts allowed: one for a write, {@link AWS_CALL_ATTEMPTS} for a read.
   */
  const mostAttempts = read ? AWS_CALL_ATTEMPTS : 1;
  /**
   URL this request goes to.
   */
  const url = urlOf(
    service,
    region,
  );
  for (let attempt = 1; ; attempt += 1) {
    if (callerAborted() || (Date.now() >= deadlineAt))
      throw deadlineError(
        what,
        deadlineMs,
      );
    // One export-credentials call is shared by every request that starts together.
    // oxlint-disable-next-line no-await-in-loop -- credentials are read before this attempt
    const credentialsNow = await credentials.get();
    /**
     Milliseconds left before the deadline.
     */
    const remainingMs = deadlineAt - Date.now();
    if (callerAborted() || (remainingMs <= 0))
      throw deadlineError(
        what,
        deadlineMs,
      );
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
     What this attempt answers, or why it got nothing.
     */
    let response: Response;
    try {
      // `aws4fetch` signs with WebCrypto, whose promise this wait is.
      // oxlint-disable-next-line no-await-in-loop -- one signed request per attempt
      const signed = await new AwsV4Signer({
        accessKeyId: credentialsNow.accessKeyId,
        body,
        headers: {
          'content-type': contentTypeOf(protocol,),
          ...((target === undefined) ? {} : { 'x-amz-target': target, }),
        },
        method: 'POST',
        region,
        secretAccessKey: credentialsNow.secretAccessKey,
        service,
        sessionToken: credentialsNow.sessionToken,
        url,
      },)
        .sign();
      // oxlint-disable-next-line no-await-in-loop -- one request per attempt
      response = await fetch(signed.url, {
        body: signed.body as string,
        headers: signed.headers,
        method: signed.method,
        signal: attemptSignal,
      },);
    }
    catch (error: unknown) {
      if (timeoutSignal.aborted || callerAborted())
        throw deadlineError(
          what,
          deadlineMs,
        );
      /**
       Failure words before masking.
       */
      const reason = caughtValueText(error,);
      l.debug(`aws ${what} got no answer: ${maskAwsText(reason,)}`,);
      throw noAnswerError({
        profile,
        reason,
        what,
      },);
    }
    /**
     Body of this answer.
     */
    let text: string;
    try {
      // oxlint-disable-next-line no-await-in-loop -- the body of this attempt
      text = await response.text();
    }
    catch (error: unknown) {
      if (timeoutSignal.aborted || callerAborted())
        throw deadlineError(
          what,
          deadlineMs,
        );
      /**
       Failure words before masking.
       */
      const reason = caughtValueText(error,);
      l.debug(`aws ${what} answered a body that could not be read: ${maskAwsText(reason,)}`,);
      throw noAnswerError({
        profile,
        reason,
        what,
      },);
    }
    if (response.ok)
      return {
        status: response.status,
        text,
      };
    /**
     Code of this refusal, read before deciding whether to ask again.
     */
    const { code, } = refusalWords({
      body: text,
      protocol,
      status: response.status,
    });
    if (read && (attempt < mostAttempts) && isRetryableAnswer(response.status, code,)) {
      /**
       Pause before the next attempt.
       */
      const pauseMs = awsRetryPauseMs(attempt,);
      if ((Date.now() + pauseMs) >= deadlineAt)
        throw deadlineError(
          what,
          deadlineMs,
        );
      l.debug(`aws ${what} answered HTTP ${String(response.status,)} (${code}); asking again after ${String(pauseMs,)}ms`,);
      // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts
      await pauseFor(pauseMs,);
      continue;
    }
    throw refusalError({
      body: text,
      operation,
      profile,
      protocol,
      status: response.status,
      what,
    },);
  }
}

//endregion Request
