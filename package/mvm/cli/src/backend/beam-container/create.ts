/**
 Creating a Beam container sandbox.

 A create asks Beam for a plain container sandbox, never a VM-backed one, at the
 requested floors, stores its provider identifier so later calls reach it, and
 records the size line with Beam's published sandbox rate.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { floorsInEffect, } from '../size-request.ts';
import { BeamCreateFailureError, } from '../beam/failure.ts';
import { isRecord as isBeamRecord, } from '../beam/records.ts';
import {
  maskBeamText,
  runBeam,
} from '../beam/runner.ts';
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
import {
  BEAM_CONTAINER_REGION,
  BEAM_CONTAINER_TTL_SECONDS,
  beamContainerName,
  validateBeamContainerName,
} from './config.ts';

//region Constants

/**
 Milliseconds one `beam container create` may take before mvm stops it.
 */
const CREATE_TIMEOUT_MS: number = 300_000;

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

//region Answers

/**
 Reads the provider identifier out of a `beam container create --format json`
 answer.

 @param stdout - JSON text the command printed

 @returns the container identifier

 @throws Error when the JSON holds no string container_id

 @example
 ```ts
 containerIdOfCreateAnswer('{"container_id":"c-1"}'); // 'c-1'
 ```
 */
export function containerIdOfCreateAnswer(stdout: string,): string {
  try {
    /**
     Parsed JSON value.
     */
    const parsed: unknown = JSON.parse(stdout,);
    if (isBeamRecord(parsed,)) {
      /**
       Container identifier field.
       */
      const id = parsed.container_id;
      if ((typeof id) === 'string')
        return id;
    }
  }
  catch (error: unknown) {
    throw new Error(
      `beam container create answered unreadable JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
  throw new Error('beam container create answered JSON with no container_id',);
}

//endregion Answers

//region Create

/**
 Creates one Beam container sandbox and records where follow-up calls find it.

 @param name - machine name without mvm's prefix

 @param image - image the caller named; Beam's sandbox CLI takes no image reference, so a named image is refused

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
  image,
  location,
  memoryGiB,
  name,
  vcpus,
}: {
  readonly name: string;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateBeamContainerName(name,);
  if ((image !== undefined) && (image !== '')
    && (image !== 'default')) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `Beam's container CLI takes no image reference, so the ${image} image cannot be chosen there; run the job on Podman or Cloud Run, or omit the image`,
    },);
  }
  if ((location !== undefined) && (location !== '')) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `Beam places every container sandbox in its global pool, so the location ${location} cannot be chosen there`,
    },);
  }
  /**
   Floors in effect for this request.
   */
  const floors = floorsInEffect({
    named: (vcpus === undefined) && (memoryGiB === undefined),
    request: {
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
    },
  },);
  /**
   Full sandbox name.
   */
  const fullName = beamContainerName(name,);
  /**
   Memory Beam is asked for, in mebibytes.
   */
  const memoryMiB = Math.max(
    MINIMUM_SANDBOX_MEMORY_MIB,
    Math.round((floors.request
      .memoryGiB
      ?? 1) * MEBIBYTES_PER_GIBIBYTE),
  );
  /**
   What `beam container create` answered.
   */
  const answer = await runBeam({
    args: [
      'container',
      'create',
      '--name',
      fullName,
      '--cpu',
      String(floors.request
        .vcpus
        ?? 1,),
      '--memory',
      String(memoryMiB,),
      '--ttl',
      String(BEAM_CONTAINER_TTL_SECONDS,),
      '--format',
      'json',
    ],
    deadlineMs: CREATE_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    /**
     Both streams masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    /**
     Lower-cased words for classification.
     */
    const lower = `${answer.stderr}${answer.stdout}`.toLowerCase();
    /**
     Failure kind this refusal carries.
     */
    const kind = lower.includes('already exists')
      ? 'name-taken'
      : (lower.includes('no capacity') || lower.includes('capacity')
        || lower.includes('concurrency_limit_reached'))
        ? 'capacity'
        : 'request';
    if ((kind === 'capacity') || (kind === 'name-taken')) {
      throw new ContainerRouteFailureError({
        kind,
        message: `beam container create ${fullName} refused: ${said}`,
      },);
    }
    throw new BeamCreateFailureError({
      kind: 'malformed-config',
      message: `beam container create ${fullName} exited ${String(answer.status ?? 'without a status',)}: ${said}`,
    },);
  }
  /**
   Provider identifier of the created sandbox.
   */
  const containerId = containerIdOfCreateAnswer(answer.stdout,);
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
   Hourly sandbox rate at Beam's published performance rates.
   */
  const hour = beamPriceUsd({
    memoryGiB: memoryMiB / MEBIBYTES_PER_GIBIBYTE,
    prices,
    tier: 'performance',
    vcpus: floors.request
      .vcpus
      ?? 1,
  },);
  /**
   Price words of the size line.
   */
  const priceWords = (hour === NO_PRICE_RATE)
    ? 'price unknown under the Beam price-list fallback'
    : `${hour.toFixed(PRICE_DECIMALS,)} USD per hour`;
  return {
    machineKind: 'container',
    notes: [`mvm: ${fullName} is a Beam container sandbox (beam-container) at ${priceWords}`],
    provider: 'beam-container',
    providerName: containerId,
    sizeLine: `size ${String(floors.request
      .vcpus
      ?? 1,)} vCPUs and ${String(memoryMiB,)} MiB of memory in a Beam container sandbox at ${priceWords}, region ${BEAM_CONTAINER_REGION}`,
  };
}

//endregion Create
