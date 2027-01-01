/**
 Types shared by the direct Amazon reads.

 @module
 */

import type { AwsCredentialsProvider, } from './aws-credentials.ts';

//region Types


/**
 Bounds and dependencies every direct read shares.
 */
export type AwsDirectReadOptions = {
  /**
   Credentials provider, or the shared one when omitted.
   */
  readonly credentials?: AwsCredentialsProvider;
  /**
   Function that waits the given milliseconds; tests record its calls.
   */
  readonly pause?: (milliseconds: number,) => Promise<void>;
  /**
   Abort signal that ends the read.
   */
  readonly signal?: AbortSignal;
};

/**
 One filter of an EC2 instance listing: its name and values.

 @example
 ```ts
 const filter: AwsInstanceFilter = { name: 'instance-state-name', values: ['running'] };
 ```
 */
export type AwsInstanceFilter = {
  readonly name: string;
  readonly values: readonly string[];
};

/**
 One filter of a price list query.

 @example
 ```ts
 const filter: AwsPriceFilter = { field: 'regionCode', value: 'us-east-1' };
 ```
 */
export type AwsPriceFilter = {
  readonly field: string;
  /**
   Filter type; `TERM_MATCH` when omitted.
   */
  readonly type?: string;
  readonly value: string;
};


//endregion Types
