/**
 Creating a Beam container sandbox.

 A create asks Beam for a plain container sandbox, never a VM-backed one, at the
 requested floors and on the cheapest capacity tier with room, from Beam's default image or, for `cachyos-plain`, from a
 CachyOS image Beam builds first, stores its provider identifier so later calls reach it, and
 records the size line with Beam's published sandbox rate.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
import { memoryGiBForProcessors, } from '../memory-for-a-rented-machine.ts';
import { DEFAULT_FLOOR_VCPUS, } from '../size-request.ts';
import type { BeamTier, } from '../beam-configuration.ts';
import {
  BeamCreateFailureError,
  isAccountQuotaRefusal,
  isCapacityRefusal,
  isNameTakenRefusal,
  isSharedSizeRefusal,
} from '../beam-failure.ts';
import { isRecord as isBeamRecord, } from '../plain-record.ts';
import {
  maskBeamText,
  type BeamAnswer,
} from '../beam-command-runner.ts';
import { beamTiersToTry, } from '../beam-size.ts';
import {
  beamPriceUsd,
  readBeamPriceList,
} from '../price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  type ContainerRouteRecord,
  CONTAINER_ROUTE_RECORD_VERSION,
  timestampWithOffset,
  writeContainerRouteRecord,
} from '../container-routes/route-store.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';
import type { CreatedMachine, } from '../types.ts';
import { beamCachyosPlainImageId, } from './cachyos-plain-image.ts';
import { EXEC_TIMEOUT_SECONDS, } from './exec.ts';
import {
  BEAM_CONTAINER_REGION,
  BEAM_CONTAINER_TTL_SECONDS,
  beamContainerName,
  validateBeamContainerName,
} from './config.ts';
import {
  sandboxOnATier,
  type SandboxAnswer,
} from './sandbox-on-a-tier.ts';
import { beamContainerImageRefusal, } from './image-refusal.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 What Beam refused one ask with.
 */
type SandboxRefusal = Extract<SandboxAnswer, { readonly kind: 'refused'; }>;

//region Constants

/**
 Lifetime of a sandbox made for one command, in seconds. Beam's `--ttl` here is a
 lifetime, not an idle limit: "Running processes do not make a finite TTL
 unlimited" (`https://docs.beam.cloud/v2/sandbox/configuration`, read on
 2026-12-24, about the SDK's same setting). So the lifetime holds the longest one
 command may take, the hour after which mvm ends it itself, and the fifteen
 minutes a sandbox otherwise lives, for what happens around the command.
 */
export const BEAM_CONTAINER_ONE_COMMAND_TTL_SECONDS: number = EXEC_TIMEOUT_SECONDS + BEAM_CONTAINER_TTL_SECONDS;

/**
 Mebibytes in one gibibyte, the factor between a machine's GiB and Beam's MiB.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 Smallest memory a Beam sandbox may carry, in mebibytes.
 */
const MINIMUM_SANDBOX_MEMORY_MIB: number = 256;

/**
 Decimals an answer line prints an hourly price with.
 */
const PRICE_DECIMALS: number = 4;

//endregion Constants

//region Refusals

/**
 The failure a tier's refusal is reported as, so the virtual provider knows
 whether another offer may be asked.

 @param fullName - full sandbox name

 @param refusal - what Beam refused with

 @param tier - tier that was asked for

 @returns the error to throw

 @example
 ```ts
 throw failureOfRefusal({ fullName: 'mvm-dev-01', refusal: { kind: 'refused', said: 'no_spare_capacity', timedOut: false }, tier: 'spot' });
 ```
 */
function failureOfRefusal({
  fullName,
  refusal,
  tier,
}: {
  readonly fullName: string;
  readonly refusal: SandboxRefusal;
  readonly tier: BeamTier;
},): BeamCreateFailureError | ContainerRouteFailureError {
  /**
   The refusal as Beam's own command would have answered it, for the shared readers of its words.
   */
  const answer = beamAnswerOf(refusal,);
  /**
   What a person reads.
   */
  const message = `Beam made no container sandbox ${fullName} on the ${tier} tier: ${maskBeamText(refusal.said,)}`;
  if (isAccountQuotaRefusal(answer,)) {
    return new ContainerRouteFailureError({
      kind: 'quota',
      message,
    },);
  }
  if (isNameTakenRefusal(answer,)) {
    return new ContainerRouteFailureError({
      kind: 'name-taken',
      message,
    },);
  }
  if (isRoomRefusal(refusal,)) {
    return new ContainerRouteFailureError({
      kind: 'capacity',
      message,
    },);
  }
  if (refusal.timedOut) {
    return new ContainerRouteFailureError({
      kind: 'outage',
      message: `${message} (Beam did not answer in time)`,
    },);
  }
  return new BeamCreateFailureError({
    kind: 'malformed-config',
    message,
  },);
}

/**
 One refusal in the shape the readers of Beam's words take.

 @param refusal - what Beam refused with

 @returns the same words as a failed command's answer

 @example
 ```ts
 isCapacityRefusal(beamAnswerOf(refusal));
 ```
 */
function beamAnswerOf(refusal: SandboxRefusal,): BeamAnswer {
  return {
    status: 1,
    stderr: refusal.said,
    stdout: '',
    timedOut: refusal.timedOut,
  };
}

/**
 Whether a tier had no room for the sandbox, or not for one of this size, so that
 another tier may have.

 @param refusal - what Beam refused with

 @returns whether another tier is worth asking

 @example
 ```ts
 isRoomRefusal({ kind: 'refused', said: 'no_spare_capacity', timedOut: false }); // true
 ```
 */
function isRoomRefusal(refusal: SandboxRefusal,): boolean {
  /**
   The refusal in the shape the readers take.
   */
  const answer = beamAnswerOf(refusal,);
  return isCapacityRefusal(answer,) || isSharedSizeRefusal(answer,);
}

//endregion Refusals

//region Create

/**
 The virtual CPUs and memory a Beam container sandbox is made with, which a
 create asks Beam for and a `sizes` listing prints.

 @param memoryGiB - memory the caller wrote, when any

 @param vcpus - processors the caller wrote, when any

 @returns the two numbers Beam is given: each one the caller wrote, and
 {@link DEFAULT_CONTAINER_ALLOCATION}'s number for one left out or both

 @example
 ```ts
 beamContainerAllocation({ vcpus: 2 }); // { memoryMiB: 4_096, vcpus: 2 }
 ```
 */
export function beamContainerAllocation({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryMiB: number;
  readonly vcpus: number;
} {
  /**
   Processors this sandbox is made with.
   */
  const allocatedVcpus = vcpus ?? DEFAULT_FLOOR_VCPUS;
  /**
   Memory this sandbox is made with, in gibibytes.
   */
  const allocatedMemoryGiB = memoryGiBForProcessors({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    vcpus: allocatedVcpus,
  },);
  return {
    memoryMiB: Math.max(
      MINIMUM_SANDBOX_MEMORY_MIB,
      Math.round(allocatedMemoryGiB * MEBIBYTES_PER_GIBIBYTE),
    ),
    vcpus: allocatedVcpus,
  };
}

/**
 Creates one Beam container sandbox and records where follow-up calls find it.

 @param name - machine name without mvm's prefix

 @param cpuTier - capacity tier an offer pinned, or omitted to ask every tier, cheapest first

 @param forOneCommand - whether the sandbox is made for one command, which then
 gets a lifetime no command still running meets

 @param image - image the caller named: `cachyos-plain` or none; Beam's sandbox CLI takes no image reference, so
 any other name is refused

 @param vcpus - fewest virtual CPUs the sandbox may have, or omitted for the default floor

 @param memoryGiB - least memory in gibibytes, or omitted for the default floor

 @param location - location the caller named; Beam places every sandbox globally, so a named location is refused

 @returns what the sandbox was made with

 @throws {@link ContainerRouteFailureError} or {@link BeamCreateFailureError} when Beam refuses

 @example
 ```ts
 await beamContainerCreate({ name: 'dev-01' });
 ```
 */
export async function beamContainerCreate({
  cpuTier,
  forOneCommand,
  image,
  location,
  memoryGiB,
  name,
  vcpus,
}: {
  readonly name: string;
  readonly cpuTier?: BeamTier;
  readonly forOneCommand?: boolean;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateBeamContainerName(name,);
  /**
   Why a sandbox cannot be made from this image, or empty text.
   */
  const imageRefusal = beamContainerImageRefusal({ image: image ?? '', },);
  if (imageRefusal !== '') {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: imageRefusal,
    },);
  }
  if ((location !== undefined) && (location !== '')) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `Beam places every container sandbox in its global pool, so the location ${location} cannot be chosen there`,
    },);
  }
  /**
   Numbers this sandbox is made at.
   */
  const {
    memoryMiB,
    vcpus: allocatedVcpus,
  } = beamContainerAllocation({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  /**
   Beam's ID of the image the sandbox starts from, empty for Beam's default
   image. Built last, so a request refused for another reason builds nothing.
   */
  const imageId = (image === PLAIN_CACHYOS_IMAGE_NAME) ? await beamCachyosPlainImageId() : '';
  return await createSandboxFromImageId({
    ...((cpuTier === undefined) ? {} : { cpuTier, }),
    ...((forOneCommand === undefined) ? {} : { forOneCommand, }),
    imageId,
    logTag: beamContainerCreate.name,
    memoryMiB,
    name,
    vcpus: allocatedVcpus,
  },);
}

/**
 Creates one Beam container sandbox from a chosen Beam image ID and records it,
 for callers whose image is one an exact base image reference built.

 @param imageId - Beam's ID of the image the sandbox starts from

 @param name - machine name without mvm's prefix

 @param forOneCommand - whether the sandbox is made for one command

 @param vcpus - virtual CPUs the sandbox gets

 @param memoryGiB - least memory in gibibytes, or omitted for the default floor

 @returns what the sandbox was made with

 @throws {@link ContainerRouteFailureError} or {@link BeamCreateFailureError} when Beam refuses

 @example
 ```ts
 await beamContainerCreateFromImageId({ imageId: 'img-1', name: 'build-01', forOneCommand: true, vcpus: 8, memoryGiB: 8 });
 ```
 */
export async function beamContainerCreateFromImageId({
  forOneCommand,
  imageId,
  memoryGiB,
  name,
  vcpus,
}: {
  readonly forOneCommand?: boolean;
  readonly imageId: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateBeamContainerName(name,);
  /**
   Numbers this sandbox is made at.
   */
  const {
    memoryMiB,
    vcpus: allocatedVcpus,
  } = beamContainerAllocation({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  return await createSandboxFromImageId({
    ...((forOneCommand === undefined) ? {} : { forOneCommand, }),
    imageId,
    logTag: beamContainerCreateFromImageId.name,
    memoryMiB,
    name,
    vcpus: allocatedVcpus,
  },);
}

/**
 Makes one sandbox from one image ID on the first capacity tier with room and
 records where later calls find it.

 @param cpuTier - capacity tier pinned, or omitted to ask every tier cheap first

 @param forOneCommand - whether the sandbox is made for one command

 @param imageId - Beam's ID of the image the sandbox starts from

 @param logTag - logger tag for progress lines

 @param memoryMiB - memory in mebibytes

 @param name - machine name without mvm's prefix

 @param vcpus - virtual CPUs

 @returns what the sandbox was made with

 @throws {@link ContainerRouteFailureError} or {@link BeamCreateFailureError} when Beam refuses
 */
async function createSandboxFromImageId({
  cpuTier,
  forOneCommand,
  imageId,
  logTag,
  memoryMiB,
  name,
  vcpus: allocatedVcpus,
}: {
  readonly cpuTier?: BeamTier;
  readonly forOneCommand?: boolean;
  readonly imageId: string;
  readonly logTag: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly vcpus: number;
},): Promise<CreatedMachine> {
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: logTag,
    l,
  },);
  /**
   Full sandbox name.
   */
  const fullName = beamContainerName(name,);
  /**
   The sandbox and the tier that had room for it.
   */
  const {
    containerId,
    tier,
  } = await (async function onTheFirstTierWithRoom(): Promise<{
    readonly containerId: string;
    readonly tier: BeamTier;
  }> {
    /**
     Tiers to ask, cheapest first, as for a Beam machine.
     */
    const tiers = (cpuTier === undefined) ? beamTiersToTry() : [cpuTier,];
    for (const candidate of tiers) {
      /**
       What asking this tier came to.
       */
      // oxlint-disable-next-line no-await-in-loop -- one tier at a time, stopping at the first with room
      const answer = await sandboxOnATier({
        imageId,
        memoryMiB,
        name: fullName,
        tier: candidate,
        ttlSeconds: (forOneCommand === true) ? BEAM_CONTAINER_ONE_COMMAND_TTL_SECONDS : BEAM_CONTAINER_TTL_SECONDS,
        vcpus: allocatedVcpus,
      },);
      if (answer.kind === 'made') {
        return {
          containerId: answer.containerId,
          tier: candidate,
        };
      }
      if ((candidate === tiers.at(-1,)) || (!isRoomRefusal(answer,))) {
        throw failureOfRefusal({
          fullName,
          refusal: answer,
          tier: candidate,
        },);
      }
      rl.info(`Beam's ${candidate} tier has no room for ${fullName}; asking the next tier`,);
    }
    throw new Error('Beam has no capacity tier to ask for a container sandbox',);
  })();
  /**
   Record that routes later calls to this sandbox.
   */
  const record: ContainerRouteRecord = {
    createdAt: timestampWithOffset(new Date(),),
    name,
    providerName: containerId,
    region: BEAM_CONTAINER_REGION,
    route: 'beam-container',
    version: CONTAINER_ROUTE_RECORD_VERSION,
  };
  await writeContainerRouteRecord({ record, },);
  /**
   Beam's published prices read for this create's size line.
   */
  const prices = await readBeamPriceList();
  /**
   Hourly sandbox rate at Beam's published rates of the tier it runs on.
   */
  const hour = beamPriceUsd({
    memoryGiB: memoryMiB / MEBIBYTES_PER_GIBIBYTE,
    prices,
    tier,
    vcpus: allocatedVcpus,
  },);
  /**
   Price words of the size line.
   */
  const priceWords = (hour === NO_PRICE_RATE)
    ? 'price unknown under the Beam price-list fallback'
    : `${hour.toFixed(PRICE_DECIMALS,)} USD per hour`;
  return {
    machineKind: 'container',
    notes: [`mvm: ${fullName} is a Beam container sandbox (beam-container) on the ${tier} tier at ${priceWords}`],
    osFamily: 'linux',
    provider: 'beam-container',
    providerName: containerId,
    size: {
      ...((hour === NO_PRICE_RATE) ? {} : { hourlyPrice: {
        amount: hour,
        currency: 'USD',
      }, }),
      memoryGiB: memoryMiB / MEBIBYTES_PER_GIBIBYTE,
      vcpus: allocatedVcpus,
    },
    sizeLine: `size ${String(allocatedVcpus,)} vCPUs and ${String(memoryMiB,)} MiB of memory in a Beam container sandbox on the ${tier} tier at ${priceWords}, region ${BEAM_CONTAINER_REGION}`,
  };
}

//endregion Create
