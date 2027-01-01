/**
 Creating a Podman container on this workstation.

 A create asks Podman for a detached container whose idle command keeps it
 running between `exec` calls, labelled with mvm's own marks so a listing and a
 sweep find only containers mvm made.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { diskWeightArguments, } from '@monochromatic-dev/container-limit-core/ts';

import { isRecord, } from '../plain-record.ts';
import type { CreatedMachine, } from '../types.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';
import { containerAllocation, } from '../size-request.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import {
  PODMAN_IDLE_COMMAND,
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
import { podmanImageNamed, } from './image-of-a-name.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

//region Constants

/**
 Milliseconds one `podman create` may take before mvm stops it.
 */
export const CREATE_TIMEOUT_MS: number = 300_000;

/**
 Mebibytes in one gibibyte, the factor between a machine's GiB and Podman's MiB.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 Smallest memory a Podman container is created with, in mebibytes.
 */
const MINIMUM_PODMAN_MEMORY_MIB: number = 128;

//endregion Constants

//region Listing helpers

/**
 Whether a container listing names a full container name.

 @param fullName - full container name to find

 @param names - container names a Podman listing reported

 @returns whether the listing holds it

 @example
 ```ts
 listedNames({ names: ['mvm-dev'], fullName: 'mvm-dev' });
 ```
 */
export function listedNames({
  fullName,
  names,
}: {
  readonly fullName: string;
  readonly names: readonly string[];
},): boolean {
  return names.includes(fullName,);
}

//endregion Listing helpers

//region Create

/**
 The processors and memory a container is created with, which a create asks
 Podman for and the `LXO` line for a job counts.

 @param memoryGiB - memory the caller wrote, when any

 @param vcpus - processors the caller wrote, when any

 @returns the two numbers Podman is given: each one the caller wrote, and
 {@link DEFAULT_CONTAINER_ALLOCATION}'s number for one left out or both

 @example
 ```ts
 podmanAllocation({ vcpus: 2 }); // { memoryMiB: 8_192, processors: 2 }
 ```
 */
export function podmanAllocation({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryMiB: number;
  readonly processors: number;
} {
  /**
   The numbers this container is made with.
   */
  const allocation = containerAllocation({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  return {
    memoryMiB: Math.max(
      MINIMUM_PODMAN_MEMORY_MIB,
      Math.round(allocation.memoryGiB * MEBIBYTES_PER_GIBIBYTE),
    ),
    processors: allocation.vcpus,
  };
}

/**
 Creates and starts one Podman container.

 @param name - machine name without mvm's prefix

 @param image - container image, or omitted for the dev-tools image (plain Ubuntu without a lock)

 @param vcpus - fewest virtual CPUs the container may have, or omitted for the default floor

 @param memoryGiB - least memory the container may have in gibibytes, or omitted for the default floor

 @returns what the container was made with

 @throws {@link ContainerRouteFailureError} when the name is taken or Podman refuses the create

 @example
 ```ts
 await podmanCreate({ name: 'dev-01' });
 ```
 */
export async function podmanCreate({
  diskGiB,
  image,
  memoryGiB,
  name,
  vcpus,
}: {
  readonly name: string;
  readonly diskGiB?: number;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'podman',
  },);
  validatePodmanName(name,);
  /**
   Processors and memory Podman is asked for.
   */
  const {
    memoryMiB,
    processors,
  } = podmanAllocation({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  /**
   Full container name Podman knows it by.
   */
  const fullName = podmanContainerName(name,);
  /**
   Image the container is made from: the caller's, or the dev-tools image the
   recipe builds when none is named.
   */
  const chosenImage = await podmanImageNamed({ image: image ?? '', },);
  /**
   Existing names Podman lists, which say whether the name is free.
   */
  const before = await runPodman({
    args: [
      'ps',
      '--all',
      '--filter',
      'label=mvm=true',
      '--format',
      'json',
    ],
    deadlineMs: CREATE_TIMEOUT_MS,
  },);
  if (before.status !== 0) {
    throw new ContainerRouteFailureError({
      kind: 'outage',
      message: `podman ps failed before creating ${fullName}: ${caughtValueText(
        new Error(podmanOutputExcerpt(before,),),
      )}`,
    },);
  }
  /**
   Names Podman listed before the create.
   */
  const names = listedContainerNames(before.stdout,);
  if (names.includes(fullName,)) {
    throw new ContainerRouteFailureError({
      kind: 'name-taken',
      message: `a container named ${fullName} already exists on this workstation`,
    },);
  }
  /**
   What `podman create` answered.
   */
  const created = await runPodman({
    args: [
      'create',
      '--name',
      fullName,
      '--label',
      'mvm=true',
      '--label',
      `mvm-name=${name}`,
      '--cpus',
      String(processors,),
      '--memory',
      `${String(memoryMiB,)}m`,
      // Podman's own default bounds the processes; nothing but this lowers the container's share of the disk.
      ...diskWeightArguments(),
      chosenImage,
      ...PODMAN_IDLE_COMMAND,
    ],
    deadlineMs: CREATE_TIMEOUT_MS,
  },);
  if (created.status !== 0) {
    throw new ContainerRouteFailureError({
      kind: classifyCreateFailure(`${created.stderr}${created.stdout}`,),
      message: `podman create ${fullName} exited ${String(created.status ?? 'without a status',)}: ${
        podmanOutputExcerpt(created,)
      }`,
    },);
  }
  /**
   What `podman start` answered.
   */
  const started = await runPodman({
    args: [
      'start',
      fullName,
    ],
    deadlineMs: CREATE_TIMEOUT_MS,
  },);
  if (started.status !== 0) {
    await runPodman({
      args: [
        'rm',
        '--force',
        fullName,
      ],
      deadlineMs: CREATE_TIMEOUT_MS,
    },);
    throw new ContainerRouteFailureError({
      kind: classifyCreateFailure(`${started.stderr}${started.stdout}`,),
      message: `podman start ${fullName} exited ${String(started.status ?? 'without a status',)}: ${
        podmanOutputExcerpt(started,)
      }`,
    },);
  }
  return {
    machineKind: 'container',
    notes: [
      `mvm: ${fullName} is a container on this workstation (podman) at 0.0000 USD per hour`,
    ],
    osFamily: 'linux',
    provider: 'podman',
    providerName: fullName,
    size: {
      hourlyPrice: {
        amount: 0,
        currency: 'USD',
      },
      memoryGiB: memoryMiB / MEBIBYTES_PER_GIBIBYTE,
      vcpus: processors,
    },
    sizeLine: `size ${String(processors,)} vCPUs and ${String(memoryMiB,)} MiB of memory in a Podman container on this workstation at 0.0000 USD per hour`,
  };
}

/**
 Classifies Podman's own create failure words into capacity, quota or request.

 @param text - both streams of the failed command

 @returns the failure kind

 @example
 ```ts
 classifyCreateFailure('no space left on device'); // 'capacity'
 ```
 */
function classifyCreateFailure(text: string,): 'capacity' | 'name-taken' | 'outage' | 'quota' | 'request' {
  /**
   Lower-cased failure text.
   */
  const lower = text.toLowerCase();
  if ((lower.includes('already exists',)) || (lower.includes('already in use',)))
    return 'name-taken';
  if ((lower.includes('no space left',)) || (lower.includes('quota',)))
    return 'capacity';
  return 'request';
}

/**
 Reads container names out of a `podman ps --format json` answer.

 @param stdout - JSON text the command printed

 @returns full container names

 @throws Error when the JSON cannot be read

 @example
 ```ts
 listedContainerNames('[{"Names":["mvm-dev"]}]'); // ['mvm-dev']
 ```
 */
export function listedContainerNames(stdout: string,): readonly string[] {
  /**
   Trimmed answer text.
   */
  const text = stdout.trim();
  if (text === '')
    return [];
  /**
   Parsed JSON value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!Array.isArray(parsed,))
    return [];
  /**
   Names collected from the listing.
   */
  const names: string[] = [];
  for (const row of parsed) {
    if (!isRecord(row,)) continue;
    /**
     Names field a Podman row may carry as an array.
     */
    const collected = row.Names;
    if (Array.isArray(collected,)) {
      for (const name of collected) {
        if ((typeof name) === 'string')
          names.push(name,);
      }
      continue;
    }
    /**
     Single name a row may carry instead.
     */
    const single = row.Name;
    if ((typeof single) === 'string')
      names.push(single,);
  }
  return names;
}

//endregion Create
