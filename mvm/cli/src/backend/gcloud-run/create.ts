/**
 Creating a Google Cloud Run job, running one execution of it, and reading its
 logs.

 A Cloud Run job is a deployed job definition; it runs only when executed. The
 create deploys the job with `/bin/sh -c` as its command, so each execution
 gives the shell line as its one argument.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type ContainerRouteRecord,
  CONTAINER_ROUTE_RECORD_VERSION,
  timestampWithOffset,
  writeContainerRouteRecord,
} from '../container-routes/route-store.ts';
import {
  ContainerRouteFailureError,
} from '../route-failure.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import type { CreatedMachine, } from '../types.ts';
import { runGcloud, } from '../gcloud-command-runner.ts';
import { isRecord, } from '../plain-record.ts';
import { maskGcloudText, } from '../gcloud-command-masking.ts';
import {
  refuseSpotOnOnDemandBackend,
  type RentalKind,
} from '../rental-kind.ts';
import {
  CLOUDRUN_MIN_MEMORY_GIB,
  cloudRunJobAllocation,
  cloudRunMemoryWord,
  GCLOUDRUN_DEFAULT_IMAGE,
  GCLOUDRUN_DEFAULT_REGION,
  gcloudRunJobName,
  validateGcloudRunName,
} from './config.ts';
import {
  priceWordsOfJob,
} from './size-line.ts';

//region Constants

/**
 Milliseconds one `gcloud run jobs create` may take before mvm stops it.
 */
const CREATE_TIMEOUT_MS: number = 300_000;

/**
 Milliseconds one `gcloud run jobs execute --wait` may take.
 */
export const EXEC_TIMEOUT_MS: number = 3_600_000;

/**
 Milliseconds one `gcloud run jobs delete` may take.
 */
const DELETE_TIMEOUT_MS: number = 120_000;

//endregion Constants

//region Answers

/**
 Reads the job name out of a Cloud Run `jobs describe` or `jobs list` row.

 @param value - parsed row value

 @returns short job name, or empty text when none is present

 @example
 ```ts
 jobNameOfRow({ metadata: { name: 'mvm-dev' } }); // 'mvm-dev'
 ```
 */
export function jobNameOfRow(value: unknown,): string {
  if (!isRecord(value,))
    return '';
  /**
   Metadata block of the row.
   */
  const {metadata} = value;
  if (!isRecord(metadata,))
    return '';
  /**
   Name field of the metadata.
   */
  const {name} = metadata;
  if ((typeof name) !== 'string')
    return '';
  /**
   Last slash-separated part of the name.
   */
  const slash = name.lastIndexOf('/',);
  return (slash === (-1)) ? name : name.slice(slash + 1,);
}

/**
 Reads a job's region out of a Cloud Run `jobs list` row's metadata labels, when
 it carries one.

 @param value - parsed row value

 @returns region, or empty text when absent

 @example
 ```ts
 jobRegionOfRow({ metadata: { labels: { 'cloud.googleapis.com/location': 'us-central1' } } }); // 'us-central1'
 ```
 */
export function jobRegionOfRow(value: unknown,): string {
  if (!isRecord(value,))
    return '';
  /**
   Metadata block of the row.
   */
  const {metadata} = value;
  if (!isRecord(metadata,))
    return '';
  /**
   Labels block of the metadata.
   */
  const {labels} = metadata;
  if (!isRecord(labels,))
    return '';
  /**
   Location label Cloud Run uses for a job's region.
   */
  const location = labels['cloud.googleapis.com/location'];
  return ((typeof location) === 'string') ? location : '';
}

/**
 Classifies a failed Cloud Run job command into capacity, quota or request.

 @param text - both streams of the failed command

 @returns the failure kind

 @example
 ```ts
 classifyCloudRunFailure('Quota exceeded for total allowable CPU per project'); // 'capacity'
 ```
 */
export function classifyCloudRunFailure(
  text: string,
): 'capacity' | 'name-taken' | 'outage' | 'quota' | 'request' {
  /**
   Lower-cased failure words.
   */
  const lower = text.toLowerCase();
  if ((lower.includes('already exists',)) || (lower.includes('alreadyexists',)))
    return 'name-taken';
  if ((lower.includes('quota',)) && (lower.includes('exceeded',)))
    return 'quota';
  if ((lower.includes('resource exhausted',)) || (lower.includes('capacity',)))
    return 'capacity';
  return 'request';
}

//endregion Answers

//region Create

/**
 Deploys one Google Cloud Run job and records its region for follow-up calls.

 @param name - machine name without mvm's prefix

 @param image - container image, or omitted for Alpine

 @param vcpus - fewest vCPUs the job may have, or omitted for the default floor

 @param memoryGiB - least memory in gibibytes, or omitted for the default floor

 @param location - region the job is deployed in, or omitted for the default region

 @returns what the job was deployed with

 @throws {@link ContainerRouteFailureError} when Cloud Run refuses the deployment

 @example
 ```ts
 await gcloudRunCreate({ name: 'dev-01' });
 ```
 */
export async function gcloudRunCreate({
  diskGiB,
  image,
  location,
  memoryGiB,
  name,
  rental,
  vcpus,
}: {
  readonly name: string;
  readonly diskGiB?: number;
  readonly rental?: RentalKind;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'gcloud-run',
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'gcloud-run',
      rental,
    },);
  validateGcloudRunName(name,);
  /**
   Job size chosen for this request.
   */
  const size = cloudRunJobAllocation({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  /**
   Region the job is deployed in.
   */
  const region = ((location === undefined) || (location === ''))
    ? GCLOUDRUN_DEFAULT_REGION
    : location.split(',',)[0] ?? GCLOUDRUN_DEFAULT_REGION;
  /**
   Image the job runs.
   */
  const chosenImage = ((image === undefined) || (image === ''))
    ? GCLOUDRUN_DEFAULT_IMAGE
    : image;
  /**
   Full job name.
   */
  const fullName = gcloudRunJobName(name,);
  /**
   What `gcloud run jobs create` answered.
   */
  const created = await runGcloud({
    args: [
      'run',
      'jobs',
      'create',
      fullName,
      `--image=${chosenImage}`,
      `--region=${region}`,
      `--cpu=${String(size.vcpus,)}`,
      `--memory=${cloudRunMemoryWord(Math.max(
        CLOUDRUN_MIN_MEMORY_GIB,
        size.memoryGiB,
      ),)}`,
      '--command=/bin/sh,-c',
      `--labels=mvm=true,mvm-name=${name}`,
      '--max-retries=0',
      '--tasks=1',
      '--quiet',
    ],
    deadlineMs: CREATE_TIMEOUT_MS,
  },);
  if (created.timedOut || (created.status !== 0)) {
    /**
     Masked words Cloud Run answered.
     */
    const said = maskGcloudText({ text: `${created.stderr}${created.stdout}`.trim(), },);
    /**
     Failure kind of this refusal.
     */
    const kind = classifyCloudRunFailure(`${created.stderr}${created.stdout}`,);
    throw new ContainerRouteFailureError({
      kind: kind === 'request' ? 'request' : kind,
      message: `gcloud run jobs create ${fullName} refused: ${said}`,
    },);
  }
  /**
   Record that routes later calls to this job.
   */
  const record: ContainerRouteRecord = {
    createdAt: timestampWithOffset(new Date(),),
    name,
    providerName: fullName,
    region,
    route: 'gcloud-run',
    version: CONTAINER_ROUTE_RECORD_VERSION,
  };
  try {
    await writeContainerRouteRecord({ record, },);
  }
  catch (error: unknown) {
    await runGcloud({
      args: [
        'run',
        'jobs',
        'delete',
        fullName,
        `--region=${region}`,
        '--quiet',
      ],
      deadlineMs: DELETE_TIMEOUT_MS,
    },);
    throw new ContainerRouteFailureError({
      cause: error,
      kind: 'request',
      message: `the job ${fullName} was created but its route record could not be written, so it was deleted: ${
        caughtValueText(error,)
      }`,
    },);
  }
  /**
   Price words of the answer.
   */
  const price = await priceWordsOfJob({
    memoryGiB: size.memoryGiB,
    region,
    vcpus: size.vcpus,
  },);
  return {
    machineKind: 'container',
    notes: [
      `mvm: ${fullName} is a Google Cloud Run job (gcloud-run) in ${region} at ${price}, rented as on-demand`,
    ],
    osFamily: 'linux',
    provider: 'gcloud-run',
    providerName: fullName,
    rental: 'on-demand',
    size: {
      memoryGiB: size.memoryGiB,
      vcpus: size.vcpus,
    },
    sizeLine: `size ${String(size.vcpus,)} vCPUs and ${cloudRunMemoryWord(size.memoryGiB,)} of memory in a Google Cloud Run job in ${region} at ${price}, rented as on-demand`,
    zone: region,
  };
}

//endregion Create
