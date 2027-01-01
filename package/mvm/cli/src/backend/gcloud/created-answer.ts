/**
 Turning a finished Google Cloud create into the created-machine answer.

 @module
 */

import type { CreatedMachine, } from '../types.ts';
import { rentalOfGcloudModel, } from '../rental-kind.ts';

//region Answer

/**
 Builds the created-machine answer of a Google Cloud machine.

 @param fullName - full provider machine name

 @param line - size line the create built

 @param model - provisioning model the machine was made with

 @param projectId - project the machine lives in

 @param attempt - attempt row the machine was made from

 @returns what the create made

 @example
 ```ts
 const created = gcloudCreatedAnswer({ fullName, line, model, projectId, attempt, });
 ```
 */
export function gcloudCreatedAnswer({
  attempt,
  fullName,
  line,
  model,
  projectId,
}: {
  readonly attempt: {
    readonly memoryGiB: number;
    readonly machineType: string;
    readonly priceRow?: {
      readonly spotUsdPerHour?: number;
      readonly standardUsdPerHour?: number;
    };
    readonly vcpus: number;
    readonly zone: string;
  };
  readonly fullName: string;
  readonly line: string;
  readonly model: string;
  readonly projectId: string;
},): CreatedMachine {
  /**
   Hourly price of the model that took the machine, when its row priced it.
   */
  const price = (model === 'SPOT')
    ? attempt.priceRow
      ?.spotUsdPerHour
    : attempt.priceRow
      ?.standardUsdPerHour;
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    project: projectId,
    provider: 'gcloud',
    providerName: fullName,
    rental: rentalOfGcloudModel(model,),
    size: {
      ...((price === undefined) ? {} : { hourlyPrice: {
        amount: price,
        currency: 'USD',
      }, }),
      memoryGiB: attempt.memoryGiB,
      name: attempt.machineType,
      vcpus: attempt.vcpus,
    },
    sizeLine: line,
    zone: attempt.zone,
  };
}

//endregion Answer
