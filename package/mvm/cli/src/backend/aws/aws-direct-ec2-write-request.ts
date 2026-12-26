/**
 One signed EC2 Query change and its parsed accepted answer.

 @module
 */


import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { AWS_CALL_ATTEMPTS, } from './config.ts';
import { queryBody, } from './aws-direct-read-helpers.ts';
import {
  awsRetryPauseMs,
  sendAwsRequest,
} from './aws-request.ts';
import { parseEc2Answer, } from './ec2-answer.ts';
import { AwsUncertainError, } from './failure.ts';
import type { ChangeBounds, } from './aws-direct-ec2-write-params.ts';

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
      // The parser's words quote the body, which may hold identifiers; only the call is kept.
      if (Error.isError(error,)) {
        // The parse failure class is enough; the body is not logged.
      }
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
