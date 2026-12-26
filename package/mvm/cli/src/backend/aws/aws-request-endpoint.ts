/**
 Endpoints and content types of the direct Amazon reads.

 @module
 */

import type { AwsAnswerProtocol, AwsDirectService, } from './aws-request-types.ts';
import { AwsCallError, } from './failure.ts';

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

//region Endpoint


/**
 The URL one service and region answers at.

 @param service - Amazon service

 @param region - region asked

 @returns its URL

 @throws {@link AwsCallError} when {@link AWS_API_URL_ENV} names no local address
 */
export function urlOf(service: AwsDirectService, region: string,): string {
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
export function contentTypeOf(protocol: AwsAnswerProtocol,): string {
  return (protocol === 'query')
    ? 'application/x-www-form-urlencoded; charset=utf-8'
    : 'application/x-amz-json-1.1';
}


//endregion Endpoint
