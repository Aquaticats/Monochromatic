/**
 Turning a finished Beam create into the created-machine answer and its ready
 line.

 @module
 */

import { readyLine, } from '../../ready-line.ts';
import type { CreatedMachine, } from '../types.ts';
import type { BeamTier, } from './config.ts';
import {
  beamPriceUsd,
} from '../price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import { rentalOfBeamTier, } from '../rental-kind.ts';

//region Answer

/**
 Builds the created-machine answer of a Beam machine, logging its ready line.

 @param allocation - virtual CPUs and memory the create asked for

 @param fullName - full provider machine name

 @param made - machine facts Beam's create answered

 @param madeTier - tier the machine was made on

 @param name - machine name without mvm's prefix

 @param prices - Beam price rows read for this create

 @param rl - logger for the ready line

 @param sizeLine - size line the create built

 @returns what the create made

 @example
 ```ts
 const created = beamCreatedAnswer({ allocation, fullName, made, madeTier, name, prices, rl, sizeLine });
 ```
 */
export function beamCreatedAnswer({
  allocation,
  fullName,
  made,
  madeTier,
  name,
  prices,
  rl,
  sizeLine,
}: {
  readonly allocation: {
    readonly memoryGiB: number;
    readonly vcpus: number;
  };
  readonly fullName: string;
  readonly made: {
    readonly memoryGiB: number;
    readonly tier?: BeamTier;
    readonly vcpus: number;
  };
  readonly madeTier: BeamTier;
  readonly name: string;
  readonly prices: Parameters<typeof beamPriceUsd>[0]['prices'];
  readonly rl: { readonly info: (line: string,) => void; };
  readonly sizeLine: string;
},): CreatedMachine {
  rl.info(readyLine({
    backend: 'beam',
    cloud: 'Beam',
    name,
    rental: rentalOfBeamTier(made.tier ?? madeTier,),
    tier: made.tier ?? madeTier,
  },),);
  /**
   Virtual CPUs and memory the machine answer carried, falling back to the allocation.
   */
  const madeVcpus = made.vcpus > 0 ? made.vcpus : allocation.vcpus;
  /**
   Memory in gibibytes the machine answer carried, falling back to the allocation.
   */
  const madeMemoryGiB = made.memoryGiB > 0 ? made.memoryGiB : allocation.memoryGiB;
  /**
   Hourly price the size line priced at this tier.
   */
  const hour = beamPriceUsd({
    memoryGiB: madeMemoryGiB,
    prices,
    tier: made.tier ?? madeTier,
    vcpus: madeVcpus,
  },);
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    provider: 'beam',
    providerName: fullName,
    rental: rentalOfBeamTier(made.tier ?? madeTier,),
    size: {
      ...(hour === NO_PRICE_RATE ? {} : { hourlyPrice: {
        amount: hour,
        currency: 'USD',
      }, }),
      memoryGiB: madeMemoryGiB,
      name: made.tier ?? madeTier,
      vcpus: madeVcpus,
    },
    sizeLine,
  };
}

//endregion Answer
