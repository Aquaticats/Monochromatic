/**
 Listing, destroying, sizing and running Google Cloud Run jobs.

 @module
 */

import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import {
  listContainerRouteRecords,
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
  removeContainerRouteRecord,
} from '../container-routes/route-store.ts';
import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import { waitUntilGone, } from '../container-routes/wait-until-gone.ts';
import { runGcloud, } from '../gcloud-command-runner.ts';
import { maskGcloudText, } from '../gcloud-command-masking.ts';
import {
  readCloudRunPriceList,
} from '../price-lists/cloudrun-price-list.ts';
import {
  cloudRunJobAllocation,
  gcloudRunJobName,
  validateGcloudRunName,
} from './config.ts';
import {
  gcloudRunCreate,
  jobNameOfRow,
} from './create.ts';
import { gcloudRunExec, } from './exec.ts';
import { priceOfJobFromList, } from './size-line.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import {
  endEveryMachine,
  throwForStandingMachines,
} from '../destroy-every-machine.ts';
import { refuseSpotOnOnDemandBackend, } from '../rental-kind.ts';
import type {
  Backend,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';

//region Constants

/**
 Milliseconds one `gcloud run jobs list` may take.
 */
const LIST_TIMEOUT_MS: number = 60_000;

/**
 Milliseconds one `gcloud run jobs delete` may take.
 */
const DELETE_TIMEOUT_MS: number = 120_000;

/**
 Milliseconds between two reads while confirming a job gone.
 */
const DESTROY_POLL_MS: number = 1_000;

/**
 How many reads in a row must find a job gone.
 */
const SETTLED_GONE_READS: number = 2;

//endregion Constants

//region Listing

/**
 Lists the jobs one region holds as rows of name and state.

 @param region - region to list

 @returns parsed rows

 @throws Error when gcloud refuses or prints unreadable JSON

 @example
 ```ts
 const rows = await gcloudRunJobsInRegion('us-central1');
 ```
 */
async function gcloudRunJobsInRegion(region: string,): Promise<readonly unknown[]> {
  /**
   What `gcloud run jobs list` answered.
   */
  const answer = await runGcloud({
    args: [
      'run',
      'jobs',
      'list',
      `--region=${region}`,
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(
      `gcloud run jobs list in ${region} failed: ${
        maskGcloudText({ text: `${answer.stderr}${answer.stdout}`.trim(), },)
      }`,
    );
  }
  /**
   Trimmed answer text.
   */
  const text = answer.stdout
    .trim();
  if (text === '')
    return [];
  /**
   Parsed JSON value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!Array.isArray(parsed,))
    return [];
  /**
   Rows read from the listing.
   */
  const rows: unknown[] = [];
  for (const row of parsed) {
    rows.push(row,);
  }
  return rows;
}

/**
 Describes regions whose listings could not be read by their count and names.

 @param regions - unavailable region names in record order

 @returns a clause naming no machine, identifier or provider text

 @example
 ```ts
 unavailableRegionsClause(['us-east1']); // '1 region: us-east1'
 ```
 */
function unavailableRegionsClause(regions: readonly string[],): string {
  return `${String(regions.length,)} ${(regions.length === 1) ? 'region' : 'regions'}: ${regions.join(', ',)}`;
}

/**
 Lists every Cloud Run job this host recorded and Cloud Run still holds.

 @returns rows of the jobs found

 @throws {@link IncompleteListingError} when a region cannot be read beside a readable one

 @throws Error when no region can be read

 @example
 ```ts
 const jobs = await gcloudRunList();
 ```
 */
export async function gcloudRunList(): Promise<readonly VmInfo[]> {
  /**
   Records this host wrote for Cloud Run jobs.
   */
  const records = await listContainerRouteRecords({ route: 'gcloud-run', },);
  /**
   Regions records name, each once.
   */
  const regions = [...new Set(records
    .map(function regionOf(record,) {
      return record.region ?? '';
    },)
    .filter(function named(region,) {
      return region !== '';
    },),),];
  /**
   Each region's listing answer, read concurrently so one failure cannot discard
   another region's readable rows.
   */
  const settled = await Promise.allSettled(regions.map(function readRegion(region,) {
    return gcloudRunJobsInRegion(region,);
  },),);
  /**
   Listing rows by readable region.
   */
  const rowsByRegion = new Map<string, readonly unknown[]>();
  /**
   Regions whose listings could not be read.
   */
  const unavailableRegions: string[] = [];
  /**
   Rejection reasons in region order, whose first keeps the existing failure
   when no region can be read.
   */
  const failureReasons: unknown[] = [];
  for (const [index, answer,] of settled.entries()) {
    /**
     Region this answer belongs to.
     */
    const region = regions[index] ?? '';
    if (answer.status === 'fulfilled') {
      rowsByRegion.set(
        region,
        answer.value,
      );
    }
    else {
      unavailableRegions.push(region,);
      failureReasons.push(answer.reason,);
    }
  }
  /**
   Rows of the recorded jobs Cloud Run still lists.
   */
  const rows: VmInfo[] = [];
  for (const record of records) {
    /**
     Region the record names.
     */
    const region = record.region ?? '';
    /**
     Listing rows for that region, absent when the region was unreadable; its
     route record stays in the route store.
     */
    const listed = rowsByRegion.get(region,);
    if (listed === undefined)
      continue;
    if (listed.some(function sameJob(row,) {
      return jobNameOfRow(row,) === gcloudRunJobName(record.name,);
    },)) {
      rows.push({
        identifier: record.providerName,
        name: record.name,
        region,
        state: 'deployed',
      },);
    }
  }
  if (unavailableRegions.length > 0) {
    if (rowsByRegion.size === 0)
      throw failureReasons[0];
    throw new IncompleteListingError({
      machines: rows,
      unavailable: unavailableRegionsClause(unavailableRegions,),
    },);
  }
  return rows;
}

/**
 Reads whether one Cloud Run job still stands in its region.

 @param jobName - full job name

 @param region - region the job stands in

 @returns whether the region's listing holds the job

 @example
 ```ts
 await gcloudRunStillStanding('mvm-dev', 'us-central1');
 ```
 */
async function gcloudRunStillStanding({
  jobName,
  region,
}: {
  readonly jobName: string;
  readonly region: string;
},): Promise<boolean> {
  /**
   Listing rows of the region.
   */
  const rows = await gcloudRunJobsInRegion(region,);
  return rows.some(function sameJob(row,) {
    return jobNameOfRow(row,) === jobName;
  },);
}

//endregion Listing

//region Destroy

/**
 Destroys one Cloud Run job by its machine name.

 @param target - destroy target; only the name reading is supported

 @throws Error when the identifier reading was asked for, no record stands, or Cloud Run refuses

 @example
 ```ts
 await gcloudRunDestroy({ word: 'dev-01' });
 ```
 */
export async function gcloudRunDestroy(target: DestroyTarget,): Promise<void> {
  if (target.by === 'id') {
    throw new Error(
      'the gcloud-run backend looks no job up by an identifier: name the machine instead, as mvm --backend gcloud-run destroy <name>, and list the names with mvm --backend gcloud-run list',
    );
  }
  if (target.by === 'run-name')
    refuseRunNameReading({ kind: 'gcloud-run', },);
  /**
   Machine name without mvm's prefix.
   */
  const name = target.word;
  validateGcloudRunName(name,);
  /**
   Record that routes to the job.
   */
  const record = await readContainerRouteRecord({
    name,
    route: 'gcloud-run',
  },);
  if ((record === NO_CONTAINER_ROUTE_RECORD) || (record.region === undefined)) {
    throw new Error(
      `no Cloud Run job record stands for ${name} on this host, so nothing of mvm's stands under that name`,
    );
  }
  /**
   Full job name.
   */
  const jobName = gcloudRunJobName(name,);
  /**
   Region the job stands in.
   */
  const {region} = record;
  if (await gcloudRunStillStanding({
    jobName,
    region,
  },)) {
    /**
     What `gcloud run jobs delete` answered.
     */
    const deleted = await runGcloud({
      args: [
        'run',
        'jobs',
        'delete',
        jobName,
        `--region=${region}`,
        '--quiet',
      ],
      deadlineMs: DELETE_TIMEOUT_MS,
    },);
    if (deleted.timedOut || (deleted.status !== 0)) {
      throw new Error(
        `gcloud run jobs delete ${jobName} failed: ${
          maskGcloudText({ text: `${deleted.stderr}${deleted.stdout}`.trim(), },)
        }`,
      );
    }
  }
  await waitUntilGone({
    check: async function standing(): Promise<boolean> {
      return await gcloudRunStillStanding({
        jobName,
        region,
      },);
    },
    intervalMs: DESTROY_POLL_MS,
    machine: jobName,
    remedy:
      `It may still stand and bill; check with \`mvm --backend gcloud-run list\` and end it with \`mvm --backend gcloud-run destroy ${name}\`.`,
    settledReads: SETTLED_GONE_READS,
    // The listing gets as long to follow as the delete itself may take.
    timeoutMs: DELETE_TIMEOUT_MS,
  },);
  await removeContainerRouteRecord({
    name,
    route: 'gcloud-run',
  },);
}

/**
 Ends one recorded Cloud Run job.

 @param record - route record the job's name lives in

 @example
 ```ts
 await endRecordedJob({ name: 'dev-01' });
 ```
 */
async function endRecordedJob(record: { readonly name: string; },): Promise<void> {
  await gcloudRunDestroy({ word: record.name, },);
}

/**
 Names one recorded Cloud Run job for a sweep failure.

 @param record - route record the job's name lives in

 @returns the recorded machine name

 @example
 ```ts
 recordedJobName({ name: 'dev-01' }); // 'dev-01'
 ```
 */
function recordedJobName(record: { readonly name: string; },): string {
  return record.name;
}

/**
 Destroys every Cloud Run job this host recorded.

 @throws Error when any removal fails

 @example
 ```ts
 await gcloudRunDestroyAll();
 ```
 */
export async function gcloudRunDestroyAll(): Promise<void> {
  /**
   Records this host wrote for Cloud Run jobs.
   */
  const records = await listContainerRouteRecords({ route: 'gcloud-run', },);
  throwForStandingMachines(await endEveryMachine({
    end: endRecordedJob,
    machines: records,
    nameOf: recordedJobName,
  },),);
}

//endregion Destroy

//region Sizes and run

/**
 Answers what a Cloud Run job would be given and cost without creating anything.

 @param args - the floors a create takes

 @returns the listing's lines

 @example
 ```ts
 const answer = await gcloudRunSizes({ vcpus: 1, memoryGiB: 1 });
 ```
 */
export async function gcloudRunSizes(args: SizesRequest,): Promise<SizesAnswer> {
  refuseDiskSizeOnProvider({
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    provider: 'gcloud-run',
  },);
  if (args.rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'gcloud-run',
      rental: args.rental,
    },);
  /**
   Job size chosen for this request.
   */
  const size = cloudRunJobAllocation({
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  /**
   Cloud Run prices read at this listing's choice.
   */
  const prices = await readCloudRunPriceList();
  /**
   Regions the price list names, each once, sorted by the job's hourly price.
   */
  const regions = [...new Set((prices.entries ?? [])
    .map(function regionOf(entry,) {
      return entry.region;
    },),),];
  /**
   Lines naming each priced region.
   */
  const lines = regions
    .map(function row(region,) {
      return `${priceOfJobFromList({
        memoryGiB: size.memoryGiB,
        prices,
        region,
        vcpus: size.vcpus,
      },)} for ${String(size.vcpus,)} vCPUs and ${String(size.memoryGiB,)} GiB of memory`;
    },);
  return {
    lines: (lines.length === 0)
      ? [`Cloud Run job with ${String(size.vcpus,)} vCPUs and ${String(size.memoryGiB,)} GiB of memory: Cloud Run price list could not be read (${prices.reason ?? 'unknown reason'})`]
      : lines,
  };
}

/**
 Creates an ephemeral Cloud Run job, runs a command in it, then deletes the job.

 @param args - run arguments

 @returns captured output and whether the job is gone

 @example
 ```ts
 const outcome = await gcloudRunRun({ words: ['true'] });
 ```
 */
export function gcloudRunRun(args: Parameters<Backend['run']>[0],): Promise<RunOutcome> {
  if (args.rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'gcloud-run',
      rental: args.rental,
    },);
  return ephemeralRun({
    ...args,
    ops: {
      clone: refusingClone({
        kind: 'gcloud-run',
        what: 'job',
      }),
      create: gcloudRunCreate,
      destroy: gcloudRunDestroy,
      exec: gcloudRunExec,
      kind: 'gcloud-run',
    },
  },);
}

//endregion Sizes and run
