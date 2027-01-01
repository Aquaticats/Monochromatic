/**
 Ending what a failed AWS create made and setting the end of one it made: stray
 machines from a lost answer, launch templates, and the scheduler's one-time end.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  AwsCallError,
  AwsUncertainError,
} from './failure.ts';
import { deleteLaunchTemplate, } from './fleet-request.ts';
import { createEndSchedule, } from './machine-end.ts';
import { awsRetryMs, } from './machine-settings.ts';
import {
  awsMachinesOfRequest,
  terminateAwsMachines,
} from './machines-found.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest a create waits for Amazon to know everywhere a role it made a moment
 ago. IAM answers from copies that lag behind a change.
 */
export const ROLE_KNOWN_DEADLINE_MS = 120_000;

/**
 How often the machines of a lost answer are looked for, a pause apart: a
 machine just made may not be listed at once.
 */
const STRAY_LOOKS = 3;

//region Ending what was made

/**
 Ends the machines a request made whose answer was lost.

 @param name - machine name

 @param region - region asked

 @param requestWord - word of the create

 @returns whether machines were found and ended; false leaves it unknown

 @example
 ```ts
 await endStrays({ name: 'dev', region: 'us-east-1', requestWord: '0a1b2c3d' });
 ```
 */
export async function endStrays({
  name,
  region,
  requestWord,
}: {
  readonly name: string;
  readonly region: string;
  readonly requestWord: string;
},): Promise<boolean> {
  for (let look = 1; look <= STRAY_LOOKS; look += 1) {
    /**
     Machines of this request.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time, a pause apart
    const strays = await awsMachinesOfRequest({
      region,
      requestWord,
    },);
    if (strays.length > 0) {
      l.warn(`Amazon's answer for ${name} was lost and a machine was made in ${region}; ending it`,);
      // oxlint-disable-next-line no-await-in-loop -- the one look that found them
      await terminateAwsMachines({
        ids: strays.map(function idOf(machine,) {
          return machine.id;
        },),
        region,
      },);
      return true;
    }
    if (look < STRAY_LOOKS) {
      // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
      await wait(awsRetryMs(),);
    }
  }
  return false;
}

/**
 Words saying a machine may still stand, and how to end it.

 @param endsAt - when it ends by itself

 @param name - machine name

 @param why - what failed

 @returns the sentence

 @example
 ```ts
 mayStand({ endsAt: '2026-12-26T00:00:00.000Z', name: 'dev', why: new Error('no') });
 ```
 */
export function mayStand({
  endsAt,
  name,
  why,
}: {
  readonly endsAt: string;
  readonly name: string;
  readonly why: unknown;
},): string {
  return `a machine named ${VM_PREFIX}${name} may still stand at AWS and bill: end it with mvm --backend aws destroy ${name} (it is set to end itself at ${endsAt}). ${
    caughtValueText(why,)
  }`;
}

//endregion Ending what was made

/**
 Removes the launch templates a create made. One that will not go costs nothing
 and `leftovers` lists it.

 @param templates - template id of each region

 @example
 ```ts
 await removeTemplates(new Map([['us-east-1', 'lt-0']]));
 ```
 */
export async function removeTemplates(templates: ReadonlyMap<string, string>,): Promise<void> {
  /**
   How each removal ended.
   */
  const settled = await Promise.allSettled(Array.from(
    templates,
    function remove([
      region,
      templateId,
    ]: readonly [
      string,
      string,
    ],) {
      return deleteLaunchTemplate({
        region,
        templateId,
      },);
    },
  ),);
  for (const outcome of settled) {
    if (outcome.status === 'rejected') {
      l.warn(`a launch template was not removed, see mvm --backend aws leftovers: ${
        caughtValueText(outcome.reason,)
      }`,);
    }
  }
}

/**
 Sets the machine's end at the scheduler, waiting while Amazon does not know the
 role yet.

 @param endsAt - instant of the end

 @param instanceId - machine

 @param name - its name

 @param region - its region

 @param roleArn - role the scheduler takes

 @returns the schedule's name

 @example
 ```ts
 const schedule = await scheduleTheEnd({ endsAt, instanceId: 'i-0', name: 'dev', region: 'us-east-1', roleArn });
 ```
 */
export async function scheduleTheEnd({
  endsAt,
  instanceId,
  name,
  region,
  roleArn,
}: {
  readonly endsAt: string;
  readonly instanceId: string;
  readonly name: string;
  readonly region: string;
  readonly roleArn: string;
},): Promise<string> {
  /**
   Moment after which the role counts as refused.
   */
  const deadline = Date.now() + ROLE_KNOWN_DEADLINE_MS;
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one try at a time
      return await createEndSchedule({
        endsAt,
        instanceId,
        name,
        region,
        roleArn,
      },);
    }
    catch (error: unknown) {
      /**
       Whether the refusal is of a role not known yet.
       */
      const roleUnknown = (error instanceof AwsCallError)
        && (!(error instanceof AwsUncertainError))
        && (amazonCodeOf(error.message,) === 'ValidationException')
        && error.message
          .includes('assume',);
      if ((!roleUnknown) || (Date.now() >= deadline))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the pause before the next try
      await wait(awsRetryMs(),);
    }
  }
}
