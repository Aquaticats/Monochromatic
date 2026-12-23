/**
 Listing, destroying, sizing and running Podman containers on this workstation.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { isRecord, } from '../gcloud/record-fields.ts';
import type { VmInfo, } from '../../list.ts';
import {
  ephemeralRun,
} from '../ephemeral-run.ts';
import type {
  Backend,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import { floorsInEffect, } from '../size-request.ts';
import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import { waitUntilGone, } from '../container-routes/wait-until-gone.ts';
import {
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
import { updatePodmanDevToolsImage, } from './default-image.ts';
import {
  listedContainerNames,
  podmanCreate,
} from './create.ts';
import { podmanExec, } from './exec.ts';
import { runPodman, } from './runner.ts';

//region Constants

/**
 Milliseconds one `podman ps` listing may take.
 */
const LIST_TIMEOUT_MS: number = 60_000;

/**
 Milliseconds one `podman rm` may take.
 */
const RM_TIMEOUT_MS: number = 60_000;

/**
 Milliseconds between two reads while confirming a container gone.
 */
const DESTROY_POLL_MS: number = 1_000;

/**
 How many reads in a row must find a container gone.
 */
const SETTLED_GONE_READS: number = 2;

/**
 Threshold below which a container's memory is reported in a refusal.
 */
const MINIMUM_CONTAINER_MEMORY_MIB: number = 128;

/**
 Mebibytes in one gibibyte, the factor between a floor's GiB and a container limit's MiB.
 */
const MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 Sentinel returned when a Podman row is not an mvm-managed container.
 */
const NOT_A_CONTAINER_ROW: unique symbol = Symbol('returned when a Podman row names no mvm container',);

//endregion Constants

//region Listing

/**
 Reads one Podman container row's name and state.

 @param row - one JSON row of a `podman ps` answer

 @returns name without mvm's prefix and state, or `undefined` for a row mvm did not make

 @example
 ```ts
 vmInfoOfRow({ Names: ['mvm-dev'], State: 'running' }); // { name: 'dev', state: 'running' }
 ```
 */
function vmInfoOfRow(row: unknown,): VmInfo | typeof NOT_A_CONTAINER_ROW {
  if (!isRecord(row,))
    return NOT_A_CONTAINER_ROW;
  /**
   Names field of the row.
   */
  const names = row.Names;
  /**
   Single name field, when the row carries one.
   */
  const single = row.Name;
  /**
   Full container name, or empty text when absent.
   */
  const fullName = Array.isArray(names,)
    ? ((typeof names[0]) === 'string' ? names[0] : '')
    : ((typeof single) === 'string' ? single : '');
  if (!fullName.startsWith(VM_PREFIX,))
    return NOT_A_CONTAINER_ROW;
  /**
   State the row reported.
   */
  const state = row.State;
  return {
    name: fullName.slice(VM_PREFIX.length,),
    state: ((typeof state) === 'string') ? state : 'unknown',
  };
}

/**
 Lists every mvm-managed Podman container.

 @returns rows of the containers Podman lists

 @throws Error when `podman ps` fails or prints unreadable JSON

 @example
 ```ts
 const containers = await podmanList();
 ```
 */
export async function podmanList(): Promise<readonly VmInfo[]> {
  /**
   What `podman ps` answered.
   */
  const answer = await runPodman({
    args: [
      'ps',
      '--all',
      '--filter',
      'label=mvm=true',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    throw new Error(
      `podman ps failed with status ${String(answer.status ?? 'none',)}: ${
        `${answer.stderr}${answer.stdout}`.trim()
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
   Rows mvm recognises.
   */
  const rows: VmInfo[] = [];
  for (const row of parsed) {
    /**
     Row read from the listing.
     */
    const info = vmInfoOfRow(row,);
    if (info !== NOT_A_CONTAINER_ROW)
      rows.push(info,);
  }
  return rows;
}

/**
 Reads whether one full container name still stands.

 @param fullName - full container name to look for

 @returns whether `podman ps` lists it

 @example
 ```ts
 await podmanStillStanding('mvm-dev');
 ```
 */
async function podmanStillStanding(fullName: string,): Promise<boolean> {
  /**
   Names the listing holds.
   */
  const answer = await runPodman({
    args: [
      'ps',
      '--all',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    throw new Error(
      `podman ps failed while confirming ${fullName} gone: ${`${answer.stderr}${answer.stdout}`.trim()}`,
    );
  }
  return listedContainerNames(answer.stdout,)
    .includes(fullName,);
}

//endregion Listing

//region Destroy

/**
 Destroys one Podman container by its name.

 @param target - destroy target; only the name reading is supported

 @throws Error when the identifier reading was asked for or Podman refuses

 @example
 ```ts
 await podmanDestroy({ word: 'dev-01' });
 ```
 */
export async function podmanDestroy(target: DestroyTarget,): Promise<void> {
  if (target.by === 'id') {
    throw new Error(
      'the podman backend looks no container up by an identifier: name the container instead, as mvm --backend podman destroy <name>, and list the names with mvm --backend podman list',
    );
  }
  /**
   Machine name without mvm's prefix.
   */
  const name = target.word;
  validatePodmanName(name,);
  /**
   Full container name.
   */
  const fullName = podmanContainerName(name,);
  /**
   What `podman rm --force` answered.
   */
  const removed = await runPodman({
    args: [
      'rm',
      '--force',
      fullName,
    ],
    deadlineMs: RM_TIMEOUT_MS,
  },);
  if ((removed.status !== 0)
    && (!`${removed.stderr}${removed.stdout}`.toLowerCase()
      .includes('no such container',))) {
    throw new Error(
      `podman rm --force ${fullName} failed with status ${String(removed.status ?? 'none',)}: ${
        `${removed.stderr}${removed.stdout}`.trim()
      }`,
    );
  }
  await waitUntilGone({
    check: async function standing(): Promise<boolean> {
      return await podmanStillStanding(fullName,);
    },
    intervalMs: DESTROY_POLL_MS,
    settledReads: SETTLED_GONE_READS,
  },);
}

/**
 Destroys every mvm-managed Podman container.

 @throws Error when any removal fails

 @example
 ```ts
 await podmanDestroyAll();
 ```
 */
export async function podmanDestroyAll(): Promise<void> {
  /**
   Containers Podman lists under mvm's label.
   */
  const containers = await podmanList();
  for (const container of containers) {
    // oxlint-disable-next-line no-await-in-loop -- one container at a time, each ending its own
    await podmanDestroy({ word: container.name, },);
  }
}

//endregion Destroy

//region Sizes and run

/**
 Answers what a Podman container would be given without making anything.

 @param args - the floors a create takes

 @returns the listing's lines

 @example
 ```ts
 const answer = await podmanSizes({ vcpus: 1, memoryGiB: 1 });
 ```
 */
export function podmanSizes(args: SizesRequest,): SizesAnswer {
  /**
   Floors in effect for this request.
   */
  const floors = floorsInEffect({
    named: ((args.vcpus === undefined) && (args.memoryGiB === undefined)),
    request: {
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    },
  },);
  return {
    lines: [
      `this workstation runs a Podman container with ${String(floors.request
        .vcpus
        ?? 1,)} vCPUs and ${
        String(Math.max(
          MINIMUM_CONTAINER_MEMORY_MIB,
          (floors.request
            .memoryGiB
            ?? 1) * MEBIBYTES_PER_GIBIBYTE,
        ),)
      } MiB of memory at 0.0000 USD per hour, in region this-workstation, with no provider price list (priced at the choice)`,
    ],
  };
}

/**
 Creates an ephemeral Podman container, runs a command in it, then destroys it.

 @param args - run arguments

 @returns captured output and whether the container is gone

 @example
 ```ts
 const outcome = await podmanRun({ words: ['true'] });
 ```
 */
export function podmanRun(args: Parameters<Backend['run']>[0],): Promise<RunOutcome> {
  return ephemeralRun({
    ...args,
    ops: {
      clone: refusingClone({
        kind: 'podman',
        what: 'container',
      }),
      create: podmanCreate,
      destroy: podmanDestroy,
      exec: podmanExec,
      kind: 'podman',
    },
  },);
}

//endregion Sizes and run
