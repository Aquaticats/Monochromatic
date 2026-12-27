/**
 Direct Amazon EventBridge Scheduler calls over HTTPS: the one-time end
 schedules mvm makes, removes and lists.

 Scheduler is a REST-JSON service: a schedule is a path under `/schedules`,
 created with one client token across every attempt and deleted with one too.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type { AwsDirectReadOptions, } from './aws-direct-read-types.ts';
import {
  askJson,
  followPages,
} from './aws-direct-read-helpers.ts';
import { AWS_CALL_ATTEMPTS, } from './config.ts';
import {
  awsRetryPauseMs,
  sendAwsRequest,
  type AwsChangeSendState,
} from './aws-request.ts';
import {
  AwsCallError,
  AwsUncertainError,
} from './failure.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

/**
 Parses a JSON answer of a scheduler write, refusing text that is not JSON.

 @param text - response body

 @param what - the call, as messages name it

 @returns the parsed value

 @throws {@link AwsUncertainError} when Amazon accepted the request and its answer cannot be read
 */
function parseAccepted({
  text,
  what,
}: {
  readonly text: string;
  readonly what: string;
},): unknown {
  if (text.trim() === '')
    return {};
  try {
    return JSON.parse(text,);
  }
  catch (error: unknown) {
    // The parser's words quote the body, which may hold identifiers; only the class is logged.
    l.debug(`aws ${what}: accepted answer is not JSON: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
    throw new AwsUncertainError(`aws ${what} accepted the request and answered something that is not JSON`,);
  }
}

//endregion Helpers

//region Schedules

/**
 What `aws scheduler list-schedules --name-prefix <prefix> --output json` prints,
 every page followed.

 @param options - bounds, region, name prefix and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await listAwsSchedules({ namePrefix: 'mvm-', region: 'us-east-1' });
 ```
 */
export async function listAwsSchedules(
  options: AwsDirectReadOptions & {
    readonly namePrefix?: string;
    readonly region: string;
  },
): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `scheduler list-schedules in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Query parameters of this page.
       */
      const query = new URLSearchParams();
      if (options.namePrefix !== undefined)
        query.set(
          'NamePrefix',
          options.namePrefix,
        );
      if (request.token !== undefined)
        query.set(
          'NextToken',
          request.token,
        );
      return await askJson({
        method: 'GET',
        operation: 'ListSchedules',
        options,
        path: '/schedules',
        protocol: 'rest-json',
        query: query.toString(),
        region: options.region,
        service: 'scheduler',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Schedules',],
    what,
  },);
}

/**
 Creates one schedule, carrying one client token across every attempt.

 @param options - schedule name, expression, target and region

 @returns the schedule's Amazon name

 @throws {@link AwsCallError} when Amazon refuses

 @example
 ```ts
 await createAwsSchedule({ actionAfterCompletion: 'DELETE', flexibleTimeWindow: { Mode: 'OFF' }, name: 'mvm-dev-12345678', region: 'us-east-1', scheduleExpression: 'at(2026-12-26T12:00:00)', scheduleExpressionTimezone: 'UTC', target: { Arn: 'arn:aws:scheduler:::aws-sdk:ec2:terminateInstances', Input: '{}', RoleArn: 'arn:role' } });
 ```
 */
export async function createAwsSchedule(options: {
  readonly actionAfterCompletion: string;
  readonly flexibleTimeWindow: unknown;
  readonly name: string;
  readonly region: string;
  readonly scheduleExpression: string;
  readonly scheduleExpressionTimezone: string;
  readonly signal?: AbortSignal;
  readonly target: unknown;
},): Promise<string> {
  /**
   The call as messages name it.
   */
  const what = `scheduler create-schedule in ${options.region}`;
  /**
   One token for every attempt of this schedule.
   */
  const clientToken = randomUUID();
  /**
   Whether any attempt of this schedule has called `fetch`, kept across every
   send of this body.
   */
  const sendState: AwsChangeSendState = { sent: false, };
  /**
   Body sent unchanged while the token stands.
   */
  const body = JSON.stringify({
    ActionAfterCompletion: options.actionAfterCompletion,
    ClientToken: clientToken,
    FlexibleTimeWindow: options.flexibleTimeWindow,
    ScheduleExpression: options.scheduleExpression,
    ScheduleExpressionTimezone: options.scheduleExpressionTimezone,
    Target: options.target,
  },);
  for (let attempt = 1; attempt <= AWS_CALL_ATTEMPTS; attempt += 1) {
    /**
     Amazon's accepted answer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time with the same token
    const answer = await sendAwsRequest({
      body,
      method: 'POST',
      operation: 'CreateSchedule',
      path: `/schedules/${encodeURIComponent(options.name,)}`,
      protocol: 'rest-json',
      read: false,
      region: options.region,
      retryWrite: true,
      sendState,
      service: 'scheduler',
      ...((options.signal === undefined) ? {} : { signal: options.signal, }),
      what,
    },);
    try {
      /**
       Parsed answer.
       */
      const parsed = parseAccepted({
        text: answer.text,
        what,
      },);
      /**
       Schedule ARN Amazon answered.
       */
      const arn = isRecord(parsed,) && ((typeof parsed.ScheduleArn) === 'string')
        ? parsed.ScheduleArn
        : '';
      if (arn === '')
        throw new AwsUncertainError(`aws ${what} accepted the request and answered no ScheduleArn`,);
      return options.name;
    }
    catch (error: unknown) {
      if ((!(error instanceof AwsUncertainError)) || (attempt >= AWS_CALL_ATTEMPTS))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts of the same token
      await wait(awsRetryPauseMs(attempt,),);
    }
  }
  throw new AwsUncertainError(`aws ${what} accepted the request and answered no ScheduleArn`,);
}

/**
 Removes one schedule, carrying one client token across every attempt.

 @param options - schedule name and region

 @throws {@link AwsCallError} when Amazon refuses, including `ResourceNotFoundException` for one already gone

 @example
 ```ts
 await deleteAwsSchedule({ name: 'mvm-dev-12345678', region: 'us-east-1' });
 ```
 */
export async function deleteAwsSchedule(options: {
  readonly name: string;
  readonly region: string;
  readonly signal?: AbortSignal;
}): Promise<void> {
  /**
   The call as messages name it.
   */
  const what = `scheduler delete-schedule in ${options.region}`;
  /**
   One token for every attempt of this removal.
   */
  const query = new URLSearchParams({
    clientToken: randomUUID(),
  },);
  /**
   Whether any attempt of this removal has called `fetch`, kept across every
   send of this query.
   */
  const sendState: AwsChangeSendState = { sent: false, };
  for (let attempt = 1; attempt <= AWS_CALL_ATTEMPTS; attempt += 1) {
    /**
     Amazon's accepted answer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time with the same token
    const answer = await sendAwsRequest({
      body: '',
      method: 'DELETE',
      operation: 'DeleteSchedule',
      path: `/schedules/${encodeURIComponent(options.name,)}`,
      protocol: 'rest-json',
      query: query.toString(),
      read: false,
      region: options.region,
      retryWrite: true,
      sendState,
      service: 'scheduler',
      ...((options.signal === undefined) ? {} : { signal: options.signal, }),
      what,
    },);
    try {
      parseAccepted({
        text: answer.text,
        what,
      },);
      return;
    }
    catch (error: unknown) {
      if ((!(error instanceof AwsUncertainError)) || (attempt >= AWS_CALL_ATTEMPTS))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts of the same token
      await wait(awsRetryPauseMs(attempt,),);
    }
  }
  throw new AwsUncertainError(`aws ${what} accepted the request and answered unreadable text`,);
}

//endregion Schedules
