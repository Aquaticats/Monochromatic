/**
 Direct changes of the Amazon scheduler's one-time schedules.

 @module
 */


import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { onlyOptions, } from './read-aws-options.ts';
import {
  createAwsSchedule,
  deleteAwsSchedule,
} from './aws-direct-scheduler.ts';
import {
  jsonOption,
  NOT_UNDERSTOOD,
  requiredWord,
  type DirectWrite,
} from './write-aws-arguments.ts';

/**
 The direct change of one scheduler operation, or why there is none.

 @param args - words after `scheduler`

 @param region - region asked

 @param signal - abort signal that ends the change

 @returns the change, or that it is not translated

 @example
 ```ts
 schedulerWriteOf({ args: ['delete-schedule'], region: 'us-east-1' });
 ```
 */
export function schedulerWriteOf({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): DirectWrite {
  /**
   Operation word and its arguments.
   */
  const [
    operation,
    ...rest
  ] = args;
  if (operation === 'create-schedule') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--name',
        },
        {
          max: 1,
          min: 1,
          name: '--schedule-expression',
        },
        {
          max: 1,
          min: 1,
          name: '--schedule-expression-timezone',
        },
        {
          max: 1,
          min: 1,
          name: '--flexible-time-window',
        },
        {
          max: 1,
          min: 1,
          name: '--action-after-completion',
        },
        {
          max: 1,
          min: 1,
          name: '--target',
        },
      ],
    },))
      return { kind: 'not-understood', };
/**
 name of this change.
 */
    const name = requiredWord({
      args: rest,
      option: '--name',
    },);
/**
 expression of this change.
 */
    const expression = requiredWord({
      args: rest,
      option: '--schedule-expression',
    },);
/**
 timezone of this change.
 */
    const timezone = requiredWord({
      args: rest,
      option: '--schedule-expression-timezone',
    },);
/**
 window of this change.
 */
    const window = jsonOption({
      args: rest,
      option: '--flexible-time-window',
    },);
/**
 action of this change.
 */
    const action = requiredWord({
      args: rest,
      option: '--action-after-completion',
    },);
/**
 target of this change.
 */
    const target = jsonOption({
      args: rest,
      option: '--target',
    },);
    if ((name === NOT_UNDERSTOOD) || (expression === NOT_UNDERSTOOD)
      || (timezone === NOT_UNDERSTOOD)
      || (window === NOT_UNDERSTOOD)
      || (action === NOT_UNDERSTOOD)
      || (target === NOT_UNDERSTOOD)
      || (!isRecord(target,)))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsSchedule({
          actionAfterCompletion: action,
          flexibleTimeWindow: window,
          name,
          region,
          scheduleExpression: expression,
          scheduleExpressionTimezone: timezone,
          ...((signal === undefined) ? {} : { signal, }),
          target,
        },);
      },
    };
  }
  if (operation === 'delete-schedule') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--name',
      },],
    },))
      return { kind: 'not-understood', };
/**
 name of this change.
 */
    const name = requiredWord({
      args: rest,
      option: '--name',
    },);
    if (name === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        await deleteAwsSchedule({
          name,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
        return {};
      },
    };
  }
  return { kind: 'not-known', };
}
