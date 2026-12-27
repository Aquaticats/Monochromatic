/**
 One signed EC2 Query change and its parsed accepted answer.

 @module
 */


import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AWS_CALL_ATTEMPTS, } from './config.ts';
import { queryBody, } from './aws-direct-read-helpers.ts';
import {
  awsRetryPauseMs,
  sendAwsRequest,
  type AwsChangeSendState,
} from './aws-request.ts';
import { parseEc2Answer, } from './ec2-answer.ts';
import { AwsUncertainError, } from './failure.ts';
import type { ChangeBounds, } from './aws-direct-ec2-write-params.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sends one EC2 Query change and parses its accepted answer.

 @param options - operation, parameters, retry permission and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await ec2Change({ action: 'DescribeRegions', bounds: { region: 'us-east-1' }, operation: 'DescribeRegions', params: [], retryWrite: false, what: 'ec2 describe-regions' });
 ```

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable
 */
export async function ec2Change(options: {
  readonly action: string;
  readonly bounds: ChangeBounds;
  readonly operation: Parameters<typeof parseEc2Answer>[0]['operation'];
  readonly params: readonly (readonly [
    string,
    string
  ])[];
  readonly parse?: boolean;
  readonly retryWrite: boolean;
  readonly what: string;
},): Promise<unknown> {
  /**
   Bound inputs of this change.
   */
  const {
    action,
    bounds,
    operation,
    params,
    parse = true,
    retryWrite,
    what,
  } = options;
  /**
   Form body sent unchanged over every attempt, one token included.
   */
  const body = queryBody({
    action,
    params,
  },);
  /**
   Whether any attempt of this change has called `fetch`, kept across every
   send of this body.
   */
  const sendState: AwsChangeSendState = { sent: false, };
  /**
   Attempts of an unreadable accepted answer: one token makes a repeat safe.
   */
  const mostAttempts = retryWrite ? AWS_CALL_ATTEMPTS : 1;
  for (let attempt = 1; attempt <= mostAttempts; attempt += 1) {
    /**
     Amazon's accepted answer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time
    const answer = await sendAwsRequest({
      body,
      operation,
      protocol: 'query',
      read: false,
      region: bounds.region,
      retryWrite,
      sendState,
      service: 'ec2',
      ...((bounds.signal === undefined) ? {} : { signal: bounds.signal, }),
      what,
    },);
    if (!parse)
      return {};
    try {
      return parseEc2Answer({
        operation,
        text: answer.text,
        what,
      },);
    }
    catch (error: unknown) {
      // The parser's words quote the body, which may hold identifiers; only the class is logged.
      l.debug(`aws ${what}: accepted answer could not be read: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
      if (attempt < mostAttempts) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts of the same token
        await wait(awsRetryPauseMs(attempt,),);
        continue;
      }
      throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
    }
  }
  throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
}

/**
 Runs the look for what an uncertain EC2 change made. A failed look keeps the
 original uncertain failure, so no caller takes the look's own error for the
 change's refusal or for a request that never left.

 @param look - the listing to ask

 @param originalError - uncertain failure the create ended with

 @param what - the create, as messages name it

 @returns the look's answer

 @throws the original uncertain failure when the look fails

 @example
 ```ts
 await ec2LookAfterUncertain({ look: async () => answer, originalError: error, what: 'ec2 create-image in us-east-1' });
 ```
 */
export async function ec2LookAfterUncertain({
  look,
  originalError,
  what,
}: {
  readonly look: () => Promise<unknown>;
  readonly originalError: unknown;
  readonly what: string;
},): Promise<unknown> {
  try {
    return await look();
  }
  catch (lookError: unknown) {
    l.debug(`aws ${what}: the look after an uncertain answer failed: ${Error.isError(lookError,) ? lookError.name : 'look failure'}`,);
    throw originalError;
  }
}
