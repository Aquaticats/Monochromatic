/**
 Google Cloud Run jobs route configuration: the name rule, the image a job gets
 when it names none, the default region and the allowed job sizes.

 Cloud Run jobs require at least one vCPU and 512 MiB of memory, and allow the
 CPU values 1, 2, 4, 6 and 8 as documented for Cloud Run jobs
 (`https://cloud.google.com/run/docs/configuring/jobs/cpu`,
 `https://cloud.google.com/run/docs/configuring/jobs/memory-limits`, read on
 2026-12-20).

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  DEFAULT_FLOOR_VCPUS,
} from '../size-request.ts';
import { memoryGiBForProcessors, } from '../memory-for-a-rented-machine.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';

//region Constants

/**
 Maximum length of a Cloud Run job name, in characters.
 */
export const CLOUDRUN_NAME_MAX_LENGTH: number = 49;

/**
 Image a Cloud Run job gets when the caller names none: Alpine Linux, the
 smallest common image that runs a POSIX shell and `true`.
 */
export const GCLOUDRUN_DEFAULT_IMAGE: string = 'docker.io/library/alpine:latest';

/**
 Region a Cloud Run job is made in when the caller names none.
 */
export const GCLOUDRUN_DEFAULT_REGION: string = 'us-central1';

/**
 One vCPU, the smallest Cloud Run job vCPU value.
 */
const VCPUS_ONE: number = 1;

/**
 Two vCPUs.
 */
const VCPUS_TWO: number = 2;

/**
 Four vCPUs.
 */
const VCPUS_FOUR: number = 4;

/**
 Six vCPUs.
 */
const VCPUS_SIX: number = 6;

/**
 Eight vCPUs, the largest Cloud Run job vCPU value.
 */
const VCPUS_EIGHT: number = 8;

/**
 Allowed Cloud Run job vCPU values, in ascending order.
 */
export const CLOUDRUN_ALLOWED_VCPUS: readonly number[] = [
  VCPUS_ONE,
  VCPUS_TWO,
  VCPUS_FOUR,
  VCPUS_SIX,
  VCPUS_EIGHT,
];

/**
 Minimum memory a Cloud Run job may carry, in gibibytes (512 MiB).
 */
export const CLOUDRUN_MIN_MEMORY_GIB: number = 0.5;

/**
 Maximum memory one Cloud Run job may carry, in gibibytes.
 */
export const CLOUDRUN_MAX_MEMORY_GIB: number = 32;

/**
 Maximum memory in gibibytes each allowed vCPU value supports, paired with the
 vCPU value, as the Cloud Run jobs memory page states.
 */
/**
 Four gibibytes, the memory ceiling at one vCPU.
 */
const MEMORY_FOUR_GIB: number = 4;

/**
 Eight gibibytes, the memory ceiling at two vCPUs.
 */
const MEMORY_EIGHT_GIB: number = 8;

/**
 Sixteen gibibytes, the memory ceiling at four vCPUs.
 */
const MEMORY_SIXTEEN_GIB: number = 16;

/**
 Twenty-four gibibytes, the memory ceiling at six vCPUs.
 */
const MEMORY_TWENTY_FOUR_GIB: number = 24;

/**
 Maximum memory in gibibytes each allowed vCPU value supports, paired with the
 vCPU value, as the Cloud Run jobs memory page states.
 */
const MEMORY_MAX_BY_VCPUS: readonly (readonly [
  number,
  number
])[] = [
  [
    VCPUS_ONE,
    MEMORY_FOUR_GIB,
  ],
  [
    VCPUS_TWO,
    MEMORY_EIGHT_GIB,
  ],
  [
    VCPUS_FOUR,
    MEMORY_SIXTEEN_GIB,
  ],
  [
    VCPUS_SIX,
    MEMORY_TWENTY_FOUR_GIB,
  ],
  [
    VCPUS_EIGHT,
    CLOUDRUN_MAX_MEMORY_GIB,
  ],
];

/**
 Mebibytes in one gibibyte.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

//endregion Constants

//region Names

/**
 Whether `c` may appear in a Cloud Run job name: a lowercase letter, a decimal
 digit or a hyphen.

 @param c - character to inspect

 @returns whether the character is allowed

 @example
 ```ts
 isCloudRunNameChar('a'); // true
 isCloudRunNameChar('A'); // false
 ```
 */
function isCloudRunNameChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

/**
 Validates a machine name so the resulting `mvm-<name>` is a Cloud Run job name:
 at most 49 characters of lowercase letters, digits and hyphens, starting with a
 letter and ending with a letter or digit.

 @param name - candidate machine name without the mvm- prefix

 @throws Error when the resulting name is invalid

 @example
 ```ts
 validateGcloudRunName('dev-01'); // OK
 ```
 */
export function validateGcloudRunName(name: string,): void {
  /**
   Full job name.
   */
  const fullName = `${VM_PREFIX}${name}`;
  if (name.length === 0)
    throw new Error('invalid machine name: must not be empty',);
  if (fullName.length > CLOUDRUN_NAME_MAX_LENGTH) {
    throw new Error(
      `invalid machine name "${name}": job name ${fullName} exceeds ${String(CLOUDRUN_NAME_MAX_LENGTH,)} characters`,
    );
  }
  /**
   First character of the caller's name.
   */
  const first = name.split('',)[0] ?? '';
  if (!((first >= 'a') && (first <= 'z'))) {
    throw new Error(
      `invalid machine name "${name}": Cloud Run job names must begin with a lowercase letter after the mvm- prefix`,
    );
  }
  if (name.endsWith('-',)) {
    throw new Error(
      `invalid machine name "${name}": Cloud Run job names must end with a letter or digit, not a hyphen`,
    );
  }
  for (const c of name) {
    if (!isCloudRunNameChar(c,)) {
      throw new Error(
        `invalid machine name "${name}": only lowercase letters, digits and hyphens are allowed for Cloud Run job names`,
      );
    }
  }
}

/**
 Full job name a Cloud Run job is created under.

 @param name - machine name without mvm's prefix

 @returns full job name

 @example
 ```ts
 gcloudRunJobName('dev-01'); // 'mvm-dev-01'
 ```
 */
export function gcloudRunJobName(name: string,): string {
  return `${VM_PREFIX}${name}`;
}

//endregion Names

//region Job size

/**
 One Cloud Run job's chosen vCPUs and memory.

 @example
 ```ts
 const size: CloudRunJobAllocation = { memoryGiB: 1, vcpus: 1 };
 ```
 */
export type CloudRunJobAllocation = {
  readonly vcpus: number;
  readonly memoryGiB: number;
};

/**
 Chooses the smallest Cloud Run job size that meets a request's floors.

 @param vcpus - fewest vCPUs the caller asked for, or omitted for the default floor

 @param memoryGiB - least memory in gibibytes, or omitted for the default floor

 @returns the allowed vCPU value and memory the job is given

 @throws {@link ContainerRouteFailureError} when the floors exceed Cloud Run jobs' limits

 @example
 ```ts
 cloudRunJobAllocation({ memoryGiB: 1, vcpus: 1 }); // { memoryGiB: 1, vcpus: 1 }
 ```
 */
export function cloudRunJobAllocation({
  memoryGiB,
  vcpus,
}: {
  readonly vcpus?: number;
  readonly memoryGiB?: number;
},): CloudRunJobAllocation {
  /**
   CPU floor in effect.
   */
  const cpuFloor = vcpus ?? DEFAULT_FLOOR_VCPUS;
  /**
   Memory floor in effect, in gibibytes.
   */
  const memoryFloor = Math.max(
    CLOUDRUN_MIN_MEMORY_GIB,
    memoryGiBForProcessors({
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      vcpus: cpuFloor,
    },),
  );
  /**
   Smallest allowed vCPU value meeting the CPU floor.
   */
  const chosenVcpus = CLOUDRUN_ALLOWED_VCPUS.find(function fits(candidate,) {
    return candidate >= cpuFloor;
  },);
  if (chosenVcpus === undefined) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `Cloud Run jobs allow at most ${
        String(CLOUDRUN_ALLOWED_VCPUS.at(-1,) ?? VCPUS_EIGHT,)
      } vCPUs, and the request asks for ${String(cpuFloor,)}`,
    },);
  }
  if (memoryFloor > CLOUDRUN_MAX_MEMORY_GIB) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `Cloud Run jobs allow at most ${String(CLOUDRUN_MAX_MEMORY_GIB,)} GiB of memory, and the request asks for ${String(memoryFloor,)} GiB`,
    },);
  }
  /**
   Largest allowed vCPU value and its memory ceiling from the table.
   */
  const entry = MEMORY_MAX_BY_VCPUS.find(function sameVcpus(candidate,) {
    return candidate[0] === chosenVcpus;
  },);
  /**
   Memory ceiling of the chosen vCPU value.
   */
  const memoryCeiling = entry?.[1] ?? CLOUDRUN_MAX_MEMORY_GIB;
  if (memoryFloor > memoryCeiling) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `a Cloud Run job with ${String(chosenVcpus,)} vCPUs allows at most ${String(memoryCeiling,)} GiB of memory, and the request asks for ${String(memoryFloor,)} GiB`,
    },);
  }
  return {
    memoryGiB: memoryFloor,
    vcpus: chosenVcpus,
  };
}

/**
 Formats one job memory amount in the MiB form the gcloud flag takes.

 @param memoryGiB - memory in gibibytes

 @returns memory word, such as `1024Mi`

 @example
 ```ts
 cloudRunMemoryWord(1); // '1024Mi'
 ```
 */
export function cloudRunMemoryWord(memoryGiB: number,): string {
  return `${String(Math.round(memoryGiB * MEBIBYTES_PER_GIBIBYTE),)}Mi`;
}

//endregion Job size
