/**
 Finding mvm's machines at Amazon, where each region answers for itself, and
 ending them.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  instancesOf,
  type AwsInstance,
} from './machine-answers.ts';
import {
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_REQUEST_TAG,
} from './machine-settings.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';

/**
 States of a machine that still stands: every state but `terminated`.
 */
const STANDING_STATES = 'pending,running,shutting-down,stopping,stopped';

/**
 The standing machines of one region that match a filter beside mvm's mark.

 @param filter - further filter, or omitted

 @param region - region asked

 @returns the machines
 */
async function describeStanding({
  filter,
  region,
}: {
  readonly filter?: string;
  readonly region: string;
},): Promise<readonly AwsInstance[]> {
  return instancesOf({
    answer: await runAws({
      args: [
        'ec2',
        'describe-instances',
        '--filters',
        `Name=tag:${AWS_MARK_TAG},Values=${AWS_MARK_VALUE}`,
        `Name=instance-state-name,Values=${STANDING_STATES}`,
        ...((filter === undefined) ? [] : [filter,]),
      ],
      region,
    },),
    region,
  },);
}

/**
 The standing machines of a region, all or those of one name.

 @param name - machine name without the mvm- prefix, or omitted for every one

 @param region - region asked

 @returns the machines

 @example
 ```ts
 const machines = await awsMachinesIn({ name: 'dev', region: 'us-east-1' });
 ```
 */
export async function awsMachinesIn({
  name,
  region,
}: {
  readonly name?: string;
  readonly region: string;
},): Promise<readonly AwsInstance[]> {
  return await describeStanding({
    ...((name === undefined) ? {} : { filter: `Name=tag:Name,Values=${VM_PREFIX}${name}`, }),
    region,
  },);
}

/**
 The standing machines one create request made.

 @param region - region asked

 @param requestWord - word of the create

 @returns the machines

 @example
 ```ts
 const strays = await awsMachinesOfRequest({ region: 'us-east-1', requestWord: '0a1b2c3d' });
 ```
 */
export async function awsMachinesOfRequest({
  region,
  requestWord,
}: {
  readonly region: string;
  readonly requestWord: string;
},): Promise<readonly AwsInstance[]> {
  return await describeStanding({
    filter: `Name=tag:${AWS_REQUEST_TAG},Values=${requestWord}`,
    region,
  },);
}

/**
 A region that did not answer.
 */
export type AwsUnreadRegion = {
  readonly region: string;
  readonly reason: Error;
};

/**
 The standing machines of several regions, all or those of one name.

 @param name - machine name, or omitted for every one

 @param regions - regions asked at once

 @returns the machines of the regions that answered, and those that did not

 @example
 ```ts
 const { found, unread } = await searchAwsRegions({ regions: ['us-east-1'] });
 ```
 */
export async function searchAwsRegions({
  name,
  regions,
}: {
  readonly name?: string;
  readonly regions: readonly string[];
},): Promise<{
  readonly found: readonly AwsInstance[];
  readonly unread: readonly AwsUnreadRegion[];
}> {
  /**
   How each region's listing ended.
   */
  const settled = await Promise.allSettled(regions.map(function oneRegion(region,) {
    return awsMachinesIn({
      ...((name === undefined) ? {} : { name, }),
      region,
    },);
  },),);
  return {
    found: settled.flatMap(function machinesOfOutcome(outcome,) {
      return (outcome.status === 'fulfilled') ? outcome.value : [];
    },),
    unread: settled.flatMap(function unreadOfOutcome(
      outcome,
      index,
    ): readonly AwsUnreadRegion[] {
      if (outcome.status === 'fulfilled')
        return [];
      /**
       Why the region did not answer.
       */
      const reason: unknown = outcome.reason;
      if (!Error.isError(reason,))
        throw reason;
      return [{
        reason,
        region: regions[index] ?? 'a region',
      },];
    },),
  };
}

/**
 Terminates machines of one region and returns only once Amazon says each is
 terminated.

 @param ids - Amazon's ids

 @param region - their region

 @throws {@link AwsCallError} when Amazon refuses, or does not say `terminated`
 in time

 @example
 ```ts
 await terminateAwsMachines({ ids: ['i-0'], region: 'us-east-1' });
 ```
 */
export async function terminateAwsMachines({
  ids,
  region,
}: {
  readonly ids: readonly string[];
  readonly region: string;
},): Promise<void> {
  await runAws({
    args: [
      'ec2',
      'terminate-instances',
      '--instance-ids',
      ...ids,
    ],
    region,
  },);
  await tellAws({
    args: [
      'ec2',
      'wait',
      'instance-terminated',
      '--instance-ids',
      ...ids,
    ],
    region,
  },);
}
