/**
 Finding mvm's machines at Amazon, where each region answers for itself, and
 ending them.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  AWS_COMMAND_ENV,
  awsWaitDeadlineMs,
} from './config.ts';
import { AwsCallError, } from './failure.ts';
import {
  instancesOf,
  type AwsInstance,
} from './machine-answers.ts';
import {
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_REQUEST_TAG,
  awsRetryMs,
} from './machine-settings.ts';
import { readAws, } from './read-aws.ts';
import { tellAws, } from './runner.ts';
import { writeAws, } from './write-aws.ts';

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
    answer: await readAws({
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
 Every machine of one name Amazon still lists in a region, ended ones too, so a
 caller can read its state and StateReason after its connection broke.

 @param name - machine name without mvm's prefix

 @param region - region asked

 @param signal - abort signal bounding the read

 @returns the machines of the name, in Amazon's answer

 @example
 ```ts
 const machines = await awsMachinesOfNameIncludingEnded({ name: 'dev', region: 'us-east-1' });
 ```
 */
export async function awsMachinesOfNameIncludingEnded({
  name,
  region,
  signal,
}: {
  readonly name: string;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<readonly AwsInstance[]> {
  return instancesOf({
    answer: await readAws({
      args: [
        'ec2',
        'describe-instances',
        '--filters',
        `Name=tag:${AWS_MARK_TAG},Values=${AWS_MARK_VALUE}`,
        `Name=tag:Name,Values=${VM_PREFIX}${name}`,
      ],
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },),
    region,
  },);
}

/**
 Amazon's spot request status code for one machine, or empty text when Amazon
 lists no spot request for it.

 @param instanceId - Amazon's id of the machine

 @param region - region asked

 @param signal - abort signal bounding the read

 @returns the spot request's Status.Code, or empty text

 @example
 ```ts
 const code = await awsSpotStatusOfInstance({ instanceId: 'i-0', region: 'us-east-1' });
 ```
 */
export async function awsSpotStatusOfInstance({
  instanceId,
  region,
  signal,
}: {
  readonly instanceId: string;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<string> {
  /**
   Amazon's answer about the machine's spot request.
   */
  const answer = await readAws({
    args: [
      'ec2',
      'describe-spot-instance-requests',
      '--filters',
      `Name=instance-id,Values=${instanceId}`,
    ],
    region,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  /**
   The requests in that answer.
   */
  const requests = (isRecord(answer,) && Array.isArray(answer.SpotInstanceRequests,))
    ? answer.SpotInstanceRequests
    : [];
  for (const request of requests) {
    if ((!isRecord(request,)) || (!isRecord(request.Status,)))
      continue;
    /**
     Status record of this spot request.
     */
    const status = request.Status;
    /**
     Its code, when it names one.
     */
    const code = status.Code;
    if ((typeof code) === 'string')
      return code;
  }
  return '';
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
  /**
   Why the region did not answer.
   */
  readonly reason: string;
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
  /**
   Machines found so far.
   */
  const found: AwsInstance[] = [];
  /**
   Regions that did not answer.
   */
  const unread: AwsUnreadRegion[] = [];
  for (let index = 0; index < settled.length; index += 1) {
    /**
     Outcome of one region.
     */
    const outcome = settled[index];
    if (outcome === undefined)
      continue;
    if (outcome.status === 'fulfilled') {
      found.push(...outcome.value,);
      continue;
    }
    /**
     Why the region did not answer.
     */
    const reason: unknown = outcome.reason;
    if (!Error.isError(reason,))
      throw reason;
    unread.push({
      reason: caughtValueText(reason,),
      region: regions[index] ?? 'a region',
    },);
  }
  return {
    found,
    unread,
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
  await writeAws({
    args: [
      'ec2',
      'terminate-instances',
      '--instance-ids',
      ...ids,
    ],
    region,
  },);
  if (((process.env[AWS_COMMAND_ENV] ?? '') !== '')) {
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
    return;
  }
  /**
   When the wait for every machine to end gives up.
   */
  const deadline = Date.now() + awsWaitDeadlineMs();
  for (;;) {
    /**
     Machines as Amazon describes them by id.
     */
    const machines = instancesOf({
      // oxlint-disable-next-line no-await-in-loop -- one look at the state at a time
      answer: await readAws({
        args: [
          'ec2',
          'describe-instances',
          '--filters',
          `Name=instance-id,Values=${ids.join(',',)}`,
        ],
        region,
      },),
      region,
    },);
    /**
     The first machine not yet terminated.
     */
    const standing = machines.find(function notEnded(machine,) {
      return machine.state !== 'terminated';
    },);
    if (standing === undefined)
      return;
    /**
     Milliseconds the wait pauses before its next look.
     */
    const retryMs = awsRetryMs();
    if ((Date.now() + retryMs) >= deadline) {
      throw new AwsCallError(
        `aws ec2 wait instance-terminated in ${region} did not see ${standing.id} terminated (it is ${standing.state}) before its deadline`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks at the state
    await wait(retryMs,);
  }
}
