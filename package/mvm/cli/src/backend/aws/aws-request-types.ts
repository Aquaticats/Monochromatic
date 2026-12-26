/**
 Shared types of the direct HTTPS signing layer.

 @module
 */

import type { AwsCredentialsProvider, } from './aws-credentials.ts';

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
