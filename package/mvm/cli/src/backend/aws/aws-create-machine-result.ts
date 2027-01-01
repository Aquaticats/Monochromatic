/**
 The result one ready AWS create returns and the size line naming its machine,
 market, zone, price and end.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import type { AwsOffer, } from './sizes-candidates.ts';

//region Result

/**
 Builds the size line of one ready AWS machine.

 @param endsAt - when the machine ends

 @param offer - offer the machine was made from

 @param region - region the machine stands in

 @param zone - zone the machine says it is in, empty when it named none

 @returns the size line

 @example
 ```ts
 const line = awsSizeLineOf({ endsAt: '2026-12-26T00:00:00Z', offer, region: 'us-east-1', zone: 'us-east-1a' });
 ```
 */
export function awsSizeLineOf({
  endsAt,
  offer,
  region,
  zone,
}: {
  readonly endsAt: string;
  readonly offer: AwsOffer;
  readonly region: string;
  readonly zone: string;
},): string {
  return `${offer.name} ${offer.market} in ${(zone === '') ? region : zone} (${String(offer.vcpus,)} vCPUs, ${String(offer.memoryGiB,)} GiB), ${
    (offer.usdPerHour === undefined)
      ? 'no price read for it'
      : `${String(offer.usdPerHour,)} USD per hour by the price read at this create`
  }, set to end itself at ${endsAt}`;
}

/**
 Builds the machine description one ready AWS create returns.

 @param name - machine name without the VM prefix

 @param offer - offer the machine was made from

 @param sizeLine - line naming the machine, market, zone, price and end

 @param zone - zone the machine says it is in, empty when it named none

 @returns the created-machine description

 @example
 ```ts
 const machine = awsCreatedMachineOf({ name: 'dev', offer, sizeLine, zone: 'us-east-1a' });
 ```
 */
export function awsCreatedMachineOf({
  name,
  offer,
  sizeLine,
  zone,
}: {
  readonly name: string;
  readonly offer: AwsOffer;
  readonly sizeLine: string;
  readonly zone: string;
},): CreatedMachine {
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    provider: 'aws',
    providerName: `${VM_PREFIX}${name}`,
    rental: (offer.market === 'spot') ? 'spot' : 'on-demand',
    size: {
      ...((offer.usdPerHour === undefined) ? {} : { hourlyPrice: {
        amount: offer.usdPerHour,
        currency: 'USD',
      }, }),
      memoryGiB: offer.memoryGiB,
      name: offer.name,
      vcpus: offer.vcpus,
    },
    sizeLine,
    zone,
  };
}

//endregion Result
