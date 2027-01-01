/**
 Ending the machine one AWS create made when the rest of its create failed,
 and throwing the refusal that names whether the machine may still stand.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { Progress, } from './create-ask-for-one.ts';
import { mayStand, } from './create-ending-what-was-made.ts';
import { deleteEndSchedule, } from './machine-end.ts';
import { terminateAwsMachines, } from './machines-found.ts';
import { AwsCreateFailureError, } from './refusal-kinds.ts';

//region Ending

/**
 Ends a machine a failed AWS create made, clearing its end schedule when one
 stands, and throws the failure naming whether it may still stand.

 @param endsAt - when the machine ends

 @param error - failure that ended the create

 @param instanceId - machine to end

 @param interrupted - whether a signal asked to stop

 @param name - machine name without the VM prefix

 @param progress - what the create carries

 @param region - region the machine stands in

 @throws {@link AwsCreateFailureError} naming whether the machine may still stand

 @example
 ```ts
 await endAwsMachineAfterFailedCreate({ endsAt, error, instanceId, interrupted, name, progress, region });
 ```
 */
export async function endAwsMachineAfterFailedCreate({
  endsAt,
  error,
  instanceId,
  interrupted,
  name,
  progress,
  region,
}: {
  readonly endsAt: string;
  readonly error: unknown;
  readonly instanceId: string;
  readonly interrupted: () => boolean;
  readonly name: string;
  readonly progress: Progress;
  readonly region: string;
},): Promise<never> {
  try {
    await terminateAwsMachines({
      ids: [instanceId,],
      region,
    },);
    if (progress.record
      .scheduleName
      !== undefined) {
      await deleteEndSchedule({
        region,
        schedule: progress.record
          .scheduleName,
      },);
    }
    progress.mayStand = false;
  }
  catch (endingError: unknown) {
    throw new AwsCreateFailureError({
      cause: error,
      kind: interrupted() ? 'interrupted' : 'outage',
      message: mayStand({
        endsAt,
        name,
        why: endingError,
      },),
    },);
  }
  throw new AwsCreateFailureError({
    cause: error,
    kind: interrupted() ? 'interrupted' : 'outage',
    message: `creating ${VM_PREFIX}${name} at AWS failed and the machine was ended: ${caughtValueText(error,)}`,
  },);
}

//endregion Ending
