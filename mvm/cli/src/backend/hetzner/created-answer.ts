/**
 Turning a finished Hetzner create into the created-machine answer.

 @module
 */

import type { CreatedMachine, } from '../types.ts';
import { NOT_SIZED, } from './server-types.ts';
import { NOT_OFFERED, } from './server-type-price.ts';

//region Answer

/**
 Builds the created-machine answer of a Hetzner server.

 @param currency - currency the account prices are stated in

 @param hour - hourly gross price of the chosen type, or the no-offer sentinel

 @param record - chosen server type record, or the not-sized sentinel

 @param serverTypeName - server type name the create asked for

 @param sizeLine - size line the create built

 @returns what the create made

 @example
 ```ts
 const created = hetznerCreatedAnswer({ currency, hour, record, serverTypeName, sizeLine });
 ```
 */
export function hetznerCreatedAnswer({
  currency,
  hour,
  record,
  serverTypeName,
  sizeLine,
}: {
  readonly currency: string;
  readonly hour: number;
  readonly record: typeof NOT_SIZED | {
    readonly cores: number;
    readonly memory: number;
  };
  readonly serverTypeName: string;
  readonly sizeLine: string;
},): CreatedMachine {
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    rental: 'on-demand',
    size: {
      ...((hour === NOT_OFFERED)
        ? {}
        : { hourlyPrice: {
          amount: hour,
          currency: (currency === '') ? 'EUR' : currency,
        }, }),
      ...((record === NOT_SIZED)
        ? {}
        : {
          memoryGiB: record.memory,
          vcpus: record.cores,
        }),
      name: serverTypeName,
    },
    sizeLine,
  };
}

//endregion Answer
