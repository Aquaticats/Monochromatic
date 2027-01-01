/**
 Pauses, refusals and deadlines of the direct Amazon requests.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { AWS_CALL_DEADLINE_ENV, } from './config.ts';
import { AWS_RETRY_MS_ENV, } from './machine-settings.ts';
import type { AwsAnswerProtocol, } from './aws-request-types.ts';
import {
  refusalWords,
  type AwsRefusalWords,
} from './aws-refusal-parser.ts';
import { maskAwsText, } from './masking.ts';
import {
  AwsCallError,
  AwsNotSentError,
  AwsUncertainError,
  awsFailureOf,
  profileWords,
  type AwsSignInError,
} from './failure.ts';

//region Constants

/**
 Status the AWS CLI uses for a client error answer.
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
 Amazon's codes that prove a request was turned away before acting.

 Amazon's Common Errors page (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/CommonErrors.html)
 words `ThrottlingException` as "The request was denied due to request
 throttling.", and `TooManyRequestsException` carries the same words. EC2's
 error overview (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/errors-overview.html)
 names `RequestLimitExceeded` for throttled requests: "Amazon EC2 API requests
 are throttled to help maintain the performance of the service. If your requests
 have been throttled, you get the following error: Client.RequestLimitExceeded."
 `SlowDown` is S3's throttling code. No other server error of EC2's overview
 (ServiceUnavailable, InternalError, InternalFailure, ServerInternal,
 Unavailable) says it refused before acting, so those may have acted.
 */
const THROTTLING_CODES: ReadonlySet<string> = new Set([
  'RequestLimitExceeded',
  'SlowDown',
  'Throttling',
  'ThrottlingException',
  'TooManyRequestsException',
]);


//endregion Constants

//region Pauses


/**
 The pause before asking attempt `attempt + 1` after one refusal: one second,
 doubled each time, capped at twenty, or the first pause {@link AWS_RETRY_MS_ENV}
 names so a test does not spend its waits.

 @param attempt - the attempt that just failed, starting at one

 @returns milliseconds to wait

 @example
 ```ts
 awsRetryPauseMs(1); // 1000
 ```
 */
export function awsRetryPauseMs(attempt: number,): number {
  /**
   Text of the override variable.
   */
  const text = (process.env[AWS_RETRY_MS_ENV] ?? '').trim();
  /**
   Override value, or NaN when absent.
   */
  const configured = Number(text,);
  /**
   First pause this call starts from.
   */
  const first = ((text !== '') && Number.isInteger(configured,)
    && (configured >= 0))
    ? configured
    : RETRY_FIRST_PAUSE_MS;
  return Math.min(
    first * (2 ** (attempt - 1)),
    RETRY_MAX_PAUSE_MS,
  );
}


//endregion Pauses

//region Errors


/**
 The error a call past its deadline becomes, worded as `runner.ts` words it.

 @param what - the call, as messages name it

 @param deadlineMs - milliseconds the call had

 @returns the error to throw

 @example
 ```ts
 deadlineError({ deadlineMs: 30_000, what: 'ec2 describe-regions' });
 ```
 */
export function deadlineError({
  deadlineMs,
  what,
}: {
  readonly deadlineMs: number;
  readonly what: string;
},): AwsUncertainError {
  return new AwsUncertainError(
    `aws ${what} did not finish before its ${String(deadlineMs,)}ms deadline; set ${AWS_CALL_DEADLINE_ENV} to give it longer`,
  );
}

/**
 The error a failed connection or an answer whose body could not be read becomes.

 @param what - the call, as messages name it

 @param profile - profile every call names

 @param reason - what the failure said, before masking

 @returns the error to throw

 @example
 ```ts
 noAnswerError({ profile: 'mvm', reason: 'offline', what: 'ec2 describe-regions' });
 ```
 */
export function noAnswerError({
  profile,
  reason,
  what
}: {
  readonly profile: string;
  readonly reason: string;
  readonly what: string;
},): AwsUncertainError {
  return new AwsUncertainError(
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

 @example
 ```ts
 refusalError({ body: '<ErrorResponse/>', operation: 'DescribeRegions', profile: 'mvm', protocol: 'query', status: 400, what: 'ec2 describe-regions' });
 ```
 */
export function refusalError({
  body,
  headerCode,
  operation,
  profile,
  protocol,
  status,
  what,
}: {
  readonly body: string;
  readonly headerCode?: string;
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
    ...((headerCode === undefined) ? {} : { headerCode, }),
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

 @example
 ```ts
 isRetryableAnswer({ code: 'ThrottlingException', status: 400 });
 ```
 */
export function isRetryableAnswer({
  code,
  status,
}: {
  readonly code: string;
  readonly status: number;
},): boolean {
  return (status === TOO_MANY_REQUESTS_STATUS)
    || ((status >= FIRST_SERVER_ERROR_STATUS) && (status <= LAST_SERVER_ERROR_STATUS))
    || THROTTLING_CODES.has(code,);
}

/**
 The error a request becomes when its failure proves it never reached Amazon:
 no attempt called `fetch`.

 @param what - the call, as messages name it

 @param error - what stopped the request before `fetch`

 @returns a new {@link AwsNotSentError} with identifiers masked

 @example
 ```ts
 throw notSentError({ error, what: 'ec2 create-fleet in us-east-1' });
 ```
 */
export function notSentError({
  error,
  what,
}: {
  readonly error: unknown;
  readonly what: string;
},): AwsNotSentError {
  /**
   Safe words of the failure.
   */
  const words = (error instanceof AwsCallError)
    ? error.message
    : `aws ${what} could not be sent: ${maskAwsText(caughtValueText(error,),)}`;
  return new AwsNotSentError(words,);
}

/**
 Whether a refusal that ended a change may have acted anyway: a 5xx or 429
 status unless Amazon's code proves the request was turned away before acting.

 @param status - HTTP status of the refusal

 @param code - Amazon's code, empty when none was read

 @returns whether the change may have reached Amazon's work

 @example
 ```ts
 refusalMayHaveActed({ code: '', status: 500 }); // true
 refusalMayHaveActed({ code: 'ThrottlingException', status: 429 }); // false
 ```
 */
export function refusalMayHaveActed({
  code,
  status,
}: {
  readonly code: string;
  readonly status: number;
},): boolean {
  return ((status === TOO_MANY_REQUESTS_STATUS)
    || ((status >= FIRST_SERVER_ERROR_STATUS) && (status <= LAST_SERVER_ERROR_STATUS)))
    && (!THROTTLING_CODES.has(code,));
}


//endregion Errors
