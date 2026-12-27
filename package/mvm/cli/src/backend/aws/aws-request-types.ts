/**
 Shared types of the direct HTTPS signing layer.

 @module
 */

import type { AwsCredentialsProvider, } from './aws-credentials.ts';

//region Types


/**
 Amazon services these requests go to.
 */
export type AwsDirectService =
  | 'ec2'
    | 'iam'
    | 'pricing'
    | 'scheduler'
    | 'servicequotas'
    | 'sts';

/**
 The answer protocol of the service: EC2 Query XML, JSON or REST-JSON.
 */
export type AwsAnswerProtocol = 'json' | 'query' | 'rest-json';

/**
 Whether any attempt of one change has called `fetch`, shared by every call
 that sends the same body or token.
 */
export type AwsChangeSendState = {
  sent: boolean;
};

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
  readonly method?: 'DELETE' | 'GET' | 'POST';
  readonly operation: string;
  /**
   Function that waits the given milliseconds; tests record its calls.
   */
  readonly pause?: (milliseconds: number,) => Promise<void>;
  /**
   Path under the service's regional root, `/` when omitted.
   */
  readonly path?: string;
  readonly protocol: AwsAnswerProtocol;
  /**
   Query string of the request, without its leading `?`.
   */
  readonly query?: string;
  /**
   Whether the request only reads, which alone may be asked again.
   */
  readonly read: boolean;
  readonly region: string;
  /**
   Whether a change may be asked again as it stands: it carries one client
   token across every attempt, or repeating it can change nothing else.
   */
  readonly retryWrite?: boolean;
  readonly sendState?: AwsChangeSendState;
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
