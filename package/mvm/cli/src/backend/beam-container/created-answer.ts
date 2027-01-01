/**
 Turning a finished Beam container sandbox create into the created-machine
 answer, naming the tier and rental kind it ran on.

 @module
 */

import type { CreatedMachine, } from '../types.ts';
import type { BeamTier, } from '../beam-configuration.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import { rentalOfBeamTier, } from '../rental-kind.ts';
import { BEAM_CONTAINER_REGION, } from './config.ts';

//region Constants

/**
 Mebibytes in one gibibyte.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 Decimals an answer line prints an hourly price with.
 */
const PRICE_DECIMALS: number = 4;

//endregion Constants

//region Answer

/**
 Builds the created-machine answer of a Beam container sandbox.

 @param containerId - provider identifier of the sandbox

 @param fullName - full sandbox name with mvm's prefix

 @param hour - hourly rate at Beam's published rates, or the no-rate sentinel

 @param memoryMiB - memory the sandbox holds

 @param tier - capacity tier the sandbox ran on

 @param vcpus - virtual CPUs the sandbox holds

 @returns what the sandbox was made with

 @example
 ```ts
 const made = beamContainerCreatedAnswer({ containerId: 'c-1', fullName: 'mvm-dev-01', hour: 0.036, memoryMiB: 8_192, tier: 'spot', vcpus: 4 });
 ```
 */
export function beamContainerCreatedAnswer({
  containerId,
  fullName,
  hour,
  memoryMiB,
  tier,
  vcpus,
}: {
  readonly containerId: string;
  readonly fullName: string;
  readonly hour: number | typeof NO_PRICE_RATE;
  readonly memoryMiB: number;
  readonly tier: BeamTier;
  readonly vcpus: number;
},): CreatedMachine {
  /**
   Price words of the size line.
   */
  const priceWords = (hour === NO_PRICE_RATE)
    ? 'price unknown under the Beam price-list fallback'
    : `${hour.toFixed(PRICE_DECIMALS,)} USD per hour`;
  return {
    machineKind: 'container',
    notes: [`mvm: ${fullName} is a Beam container sandbox (beam-container) on the ${tier} tier (rented as ${rentalOfBeamTier(tier,)}) at ${priceWords}`],
    osFamily: 'linux',
    provider: 'beam-container',
    providerName: containerId,
    rental: rentalOfBeamTier(tier,),
    size: {
      ...((hour === NO_PRICE_RATE) ? {} : { hourlyPrice: {
        amount: hour,
        currency: 'USD',
      }, }),
      memoryGiB: memoryMiB / MEBIBYTES_PER_GIBIBYTE,
      vcpus,
    },
    sizeLine: `size ${String(vcpus,)} vCPUs and ${String(memoryMiB,)} MiB of memory in a Beam container sandbox on the ${tier} tier (rented as ${rentalOfBeamTier(tier,)}) at ${priceWords}, region ${BEAM_CONTAINER_REGION}`,
  };
}

//endregion Answer
