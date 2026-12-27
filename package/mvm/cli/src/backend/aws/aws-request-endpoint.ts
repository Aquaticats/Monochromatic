/**
 Endpoints and content types of the direct Amazon reads.

 @module
 */

import type {
  AwsAnswerProtocol,
  AwsDirectService,
} from './aws-request-types.ts';
import { AwsCallError, } from './failure.ts';

//region Constants

/**
 Environment variable naming a local test server that stands in for Amazon's
 API roots: `http://127.0.0.1:<port>` or `http://localhost:<port>`.
 */
export const AWS_API_URL_ENV: string = 'MVM_AWS_API_URL';

/**
 API host prefix of each direct service, or its whole global host for IAM and
 STS.

 Amazon's IAM User Guide, "Calling the IAM API using HTTP query requests",
 lists one global endpoint for each: `https://iam.amazonaws.com` and
 `https://sts.amazonaws.com` (page
 `https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_iam-query-requests.html`,
 read 2026-12-26). The IAM control plane stands in `us-east-1` (same guide,
 "Creating a VPC endpoint for IAM"); botocore's installed endpoint rules
 (`iam/2010-05-08/endpoint-rule-set-1.json` and
 `sts/2011-06-15/endpoint-rule-set-1.json`) sign both global endpoints with
 `signingRegion: us-east-1`, which is the region mvm asks them in.
 */
const SERVICE_HOSTS: Readonly<Record<AwsDirectService, string>> = {
  ec2: 'ec2',
  iam: 'iam.amazonaws.com',
  pricing: 'api.pricing',
  scheduler: 'scheduler',
  servicequotas: 'servicequotas',
  sts: 'sts.amazonaws.com',
};

/**
 Amazon services whose host is the same in every region.
 */
const GLOBAL_SERVICES: ReadonlySet<AwsDirectService> = new Set([
  'iam',
  'sts',
],);

//endregion Constants

//region Endpoint

/**
 Whether a parsed URL names a loopback root with a port and nothing else.

 @param parsed - URL read from {@link AWS_API_URL_ENV}

 @returns whether it may stand in for Amazon's API root
 */
function isLoopbackRoot(parsed: URL,): boolean {
  return (parsed.protocol === 'http:')
    && ((parsed.hostname === '127.0.0.1') || (parsed.hostname === 'localhost'))
    && (parsed.port !== '')
    && (parsed.pathname === '/')
    && (parsed.search === '')
    && (parsed.hash === '')
    && (parsed.username === '')
    && (parsed.password === '');
}

/**
 The URL one service and region answers at.

 @param region - region asked

 @param service - Amazon service

 @returns its URL

 @throws {@link AwsCallError} when {@link AWS_API_URL_ENV} names no local address

 @example
 ```ts
 urlOf({ region: 'us-east-1', service: 'ec2' });
 ```
 */
export function urlOf({
  path = '/',
  query,
  region,
  service,
}: {
  readonly path?: string;
  readonly query?: string;
  readonly region: string;
  readonly service: AwsDirectService;
},): string {
  /**
   Path and query of the request.
   */
  const suffix = ((query === undefined) || (query === ''))
    ? path
    : `${path}?${query}`;
  /**
   Local test root from the environment, empty when unset.
   */
  const localRoot = (process.env[AWS_API_URL_ENV] ?? '')
    .trim();
  if (localRoot !== '') {
    /**
     Root without a trailing slash.
     */
    const trimmed = localRoot.endsWith('/',) ? localRoot.slice(
      0,
      -1
    ) : localRoot;
    if (!URL.canParse(trimmed,))
      throw new AwsCallError(
        `${AWS_API_URL_ENV} may name only http://127.0.0.1:<port> or http://localhost:<port>`,
      );
    /**
     Parsed local test root.
     */
    const parsed = new URL(trimmed,);
    if (!isLoopbackRoot(parsed,)) {
      throw new AwsCallError(
        `${AWS_API_URL_ENV} may name only http://127.0.0.1:<port> or http://localhost:<port>`,
      );
    }
    return `${trimmed}/${service}/${region}${path === '/' ? '' : path}${((query === undefined) || (query === '')) ? '' : `?${query}`}`;
  }
  /**
   Host the service answers at: global for IAM and STS, regional for the rest.
   */
  const host = GLOBAL_SERVICES.has(service,)
    ? SERVICE_HOSTS[service]
    : `${SERVICE_HOSTS[service]}.${region}.amazonaws.com`;
  return `https://${host}${suffix === '/' ? '/' : suffix}`;
}

/**
 Content type of one protocol.

 @param protocol - answer protocol

 @returns its content type

 @example
 ```ts
 contentTypeOf('query');
 ```
 */
export function contentTypeOf(protocol: AwsAnswerProtocol,): string {
  if (protocol === 'query')
    return 'application/x-www-form-urlencoded; charset=utf-8';
  return (protocol === 'rest-json') ? 'application/json' : 'application/x-amz-json-1.1';
}

//endregion Endpoint
