/**
 Listing, destroying, sizing and running Beam container sandboxes.

 A sandbox is found by the record this route wrote, and a destroy removes that
 record only after two reads of Beam's container listing find it gone.

 @module
 */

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
import {
  beamPriceUsd,
  readBeamPriceList,
} from '../price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import { PREFERRED_TIER, } from '../beam-configuration.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import {
  endEveryMachine,
  throwForStandingMachines,
} from '../destroy-every-machine.ts';
import { rentalOfBeamTier, } from '../rental-kind.ts';
import { isRecord as isBeamRecord, } from '../plain-record.ts';
import {
  maskBeamText,
  runBeam,
} from '../beam-command-runner.ts';
import type {
  Backend,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  BEAM_CONTAINER_REGION,
  validateBeamContainerName,
} from './config.ts';
import {
  beamContainerAllocation,
  beamContainerCreate,
} from './create.ts';
import { beamContainerExec, } from './exec.ts';

//region Constants

/**
 Milliseconds one `beam container list` may take.
 */
const LIST_TIMEOUT_MS: number = 60_000;

/**
 Milliseconds one `beam container stop` may take.
 */
const STOP_TIMEOUT_MS: number = 120_000;

/**
 Milliseconds between two reads while confirming a sandbox gone.
 */
const DESTROY_POLL_MS: number = 1_000;

/**
 How many reads in a row must find a sandbox gone.
 */
const SETTLED_GONE_READS: number = 2;

/**
 Mebibytes in one gibibyte.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 Decimals an answer line prints an hourly price with.
 */
const PRICE_DECIMALS: number = 4;

//endregion Constants

//region Listing

/**
 Reads Beam's container listing into identifier-to-state rows.

 @param stdout - JSON text `beam container list --format json` printed

 @returns identifier and status pairs

 @throws Error when the JSON is not an array

 @example
 ```ts
 const rows = parseContainerListing('[{"container_id":"c-1","status":"RUNNING"}]');
 ```
 */
export function parseContainerListing(stdout: string,): readonly {
  readonly containerId: string;
  readonly state: string;
}[] {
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
   Rows read from the listing.
   */
  const rows: {
    readonly containerId: string;
    readonly state: string
  }[] = [];
  for (const row of parsed) {
    if (!isBeamRecord(row,)) continue;
    /**
     Identifier field of the row.
     */
    const id = row.container_id;
    /**
     Status field of the row.
     */
    const {status} = row;
    if ((typeof id) === 'string') {
      rows.push({
        containerId: id,
        state: ((typeof status) === 'string') ? status : 'unknown',
      },);
    }
  }
  return rows;
}

/**
 Lists every live Beam container sandbox this host recorded.

 @returns rows of the sandboxes Beam still lists

 @throws Error when Beam's list or this host's records cannot be read

 @example
 ```ts
 const containers = await beamContainerList();
 ```
 */
export async function beamContainerList(): Promise<readonly VmInfo[]> {
  /**
   What `beam container list` answered.
   */
  const answer = await runBeam({
    args: [
      'container',
      'list',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(
      `beam container list failed: ${
        maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),)
      }`,
    );
  }
  /**
   Identifier and state of every container Beam lists.
   */
  const listed = parseContainerListing(answer.stdout,);
  /**
   Records this host wrote for Beam sandbox jobs.
   */
  const records = await listContainerRouteRecords({ route: 'beam-container', },);
  /**
   Rows of the recorded sandboxes Beam still lists.
   */
  const rows: VmInfo[] = [];
  for (const record of records) {
    /**
     Listing row of this record's sandbox.
     */
    const row = listed.find(function sameId(candidate,) {
      return candidate.containerId === record.providerName;
    },);
    if (row !== undefined) {
      rows.push({
        identifier: record.providerName,
        name: record.name,
        state: row.state,
      },);
    }
  }
  return rows;
}

/**
 Reads whether Beam's listing holds one container identifier.

 @param containerId - provider identifier to look for

 @returns whether Beam lists it

 @example
 ```ts
 await beamContainerStillStanding('c-1');
 ```
 */
async function beamContainerStillStanding(containerId: string,): Promise<boolean> {
  /**
   What `beam container list` answered.
   */
  const answer = await runBeam({
    args: [
      'container',
      'list',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(
      `beam container list failed while confirming a sandbox gone: ${
        maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),)
      }`,
    );
  }
  return parseContainerListing(answer.stdout,)
    .some(function sameId(row,) {
      return row.containerId === containerId;
    },);
}

//endregion Listing

//region Destroy

/**
 Destroys one Beam container sandbox by its machine name.

 @param target - destroy target; only the name reading is supported

 @throws Error when the identifier reading was asked for, no record stands, or Beam refuses

 @example
 ```ts
 await beamContainerDestroy({ word: 'dev-01' });
 ```
 */
export async function beamContainerDestroy(target: DestroyTarget,): Promise<void> {
  if (target.by === 'id') {
    throw new Error(
      `the beam-container backend looks no sandbox up by an identifier: name the machine instead, as mvm --backend beam-container destroy <name>, and list the names with mvm --backend beam-container list`,
    );
  }
  if (target.by === 'run-name')
    refuseRunNameReading({ kind: 'beam-container', },);
  /**
   Machine name without mvm's prefix.
   */
  const name = target.word;
  validateBeamContainerName(name,);
  /**
   Record that routes to the sandbox.
   */
  const record = await readContainerRouteRecord({
    name,
    route: 'beam-container',
  },);
  if (record === NO_CONTAINER_ROUTE_RECORD) {
    throw new Error(
      `no Beam container sandbox named ${name} was recorded on this host, so nothing of mvm's stands under that name`,
    );
  }
  /**
   Provider identifier of the sandbox.
   */
  const containerId = record.providerName;
  if (await beamContainerStillStanding(containerId,)) {
    /**
     What `beam container stop` answered.
     */
    const stopped = await runBeam({
      args: [
        'container',
        'stop',
        containerId,
      ],
      deadlineMs: STOP_TIMEOUT_MS,
    },);
    if (stopped.timedOut || (stopped.status !== 0)) {
      throw new Error(
        `beam container stop ${containerId} failed for ${name}: ${
          maskBeamText(`${stopped.stderr}${stopped.stdout}`.trim(),)
        }`,
      );
    }
  }
  await waitUntilGone({
    check: async function standing(): Promise<boolean> {
      return await beamContainerStillStanding(containerId,);
    },
    intervalMs: DESTROY_POLL_MS,
    machine: name,
    remedy:
      `It may still stand and bill; check with \`mvm --backend beam-container list\` and end it with \`mvm --backend beam-container destroy ${name}\`.`,
    settledReads: SETTLED_GONE_READS,
    // The listing gets as long to follow as the stop itself may take.
    timeoutMs: STOP_TIMEOUT_MS,
  },);
  await removeContainerRouteRecord({
    name,
    route: 'beam-container',
  },);
}

/**
 Ends one recorded Beam container sandbox.

 @param record - route record the sandbox's name lives in

 @example
 ```ts
 await endRecordedSandbox({ name: 'dev-01' });
 ```
 */
async function endRecordedSandbox(record: { readonly name: string; },): Promise<void> {
  await beamContainerDestroy({ word: record.name, },);
}

/**
 Names one recorded Beam container sandbox for a sweep failure.

 @param record - route record the sandbox's name lives in

 @returns the recorded machine name

 @example
 ```ts
 recordedSandboxName({ name: 'dev-01' }); // 'dev-01'
 ```
 */
function recordedSandboxName(record: { readonly name: string; },): string {
  return record.name;
}

/**
 Destroys every Beam container sandbox this host recorded.

 @throws Error when any removal fails

 @example
 ```ts
 await beamContainerDestroyAll();
 ```
 */
export async function beamContainerDestroyAll(): Promise<void> {
  /**
   Records this host wrote for Beam sandbox jobs.
   */
  const records = await listContainerRouteRecords({ route: 'beam-container', },);
  throwForStandingMachines(await endEveryMachine({
    end: endRecordedSandbox,
    machines: records,
    nameOf: recordedSandboxName,
  },),);
}

//endregion Destroy

//region Sizes and run

/**
 Answers what a Beam container sandbox would be given without making anything.

 @param args - the floors a create takes

 @returns the listing's lines

 @example
 ```ts
 const answer = await beamContainerSizes({ vcpus: 1, memoryGiB: 1 });
 ```
 */
export async function beamContainerSizes(args: SizesRequest,): Promise<SizesAnswer> {
  refuseDiskSizeOnProvider({
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    provider: 'beam-container',
  },);
  /**
   Numbers this sandbox would be made at.
   */
  const allocation = beamContainerAllocation({
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  /**
   Beam's published prices read at this listing's choice.
   */
  const prices = await readBeamPriceList();
  /**
   Cheapest tier of the rental kind a create asks for.
   */
  const tier = (args.rental === 'on-demand') ? 'shared' : PREFERRED_TIER;
  /**
   Hourly sandbox rate of the tier a create asks first.
   */
  const hour = beamPriceUsd({
    memoryGiB: allocation.memoryMiB / MEBIBYTES_PER_GIBIBYTE,
    prices,
    tier,
    vcpus: allocation.vcpus,
  },);
  /**
   Price words of the line.
   */
  const priceWords = (hour === NO_PRICE_RATE)
    ? 'price unknown under the Beam price-list fallback'
    : `${hour.toFixed(PRICE_DECIMALS,)} USD per hour`;
  return {
    lines: [
      `Beam container sandbox with ${String(allocation.vcpus,)} vCPUs and ${String(allocation.memoryMiB,)} MiB of memory at ${priceWords} on the ${tier} tier (rented as ${rentalOfBeamTier(tier,)}) in region ${BEAM_CONTAINER_REGION}, excluding tax; a tier without room is followed by the next dearer one of the same rental kind`,
    ],
  };
}

/**
 Creates an ephemeral Beam container sandbox, runs a command in it, then
 destroys it.

 @param args - run arguments

 @returns captured output and whether the sandbox is gone

 @example
 ```ts
 const outcome = await beamContainerRun({ words: ['true'] });
 ```
 */
export function beamContainerRun(args: Parameters<Backend['run']>[0],): Promise<RunOutcome> {
  return ephemeralRun({
    ...args,
    ops: {
      clone: refusingClone({
        kind: 'beam-container',
        what: 'sandbox',
      }),
      create: beamContainerCreate,
      destroy: beamContainerDestroy,
      exec: beamContainerExec,
      kind: 'beam-container',
    },
  },);
}
