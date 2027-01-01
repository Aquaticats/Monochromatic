/**
 Listing, destroying, sizing and running Podman containers on this workstation.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { isRecord, } from '../plain-record.ts';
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
import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
import {
  listedContainerNames,
  podmanAllocation,
  podmanCreate,
} from './create.ts';
import { podmanExec, } from './exec.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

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
 How long a destroy keeps reading the listing for a container its delete was
 accepted for.
 */
const DESTROY_TIMEOUT_MS: number = 120_000;

/**
 Environment variable overriding {@link DESTROY_TIMEOUT_MS}, in milliseconds, for
 a caller that needs the wait to end sooner; invalid or non-positive values keep
 the default.
 */
const DESTROY_TIMEOUT_ENV: string = 'MVM_PODMAN_DESTROY_TIMEOUT_MS';

/**
 Reads the bound on the gone wait.

 @returns milliseconds from {@link DESTROY_TIMEOUT_ENV}, or {@link DESTROY_TIMEOUT_MS}
 when unset or unusable

 @example
 ```ts
 podmanDestroyTimeoutMs(); // 120_000 without the variable
 ```
 */
function podmanDestroyTimeoutMs(): number {
 /**
  Whole number of milliseconds the variable holds, or NaN when it holds anything else.
  */
 const configured = Math.trunc(Number(process.env[DESTROY_TIMEOUT_ENV] ?? '',),);
 return ((Number.isFinite(configured,)) && (configured > 0))
  ? configured
  : DESTROY_TIMEOUT_MS;
}

/**
 How many reads in a row must find a container gone.
 */
const SETTLED_GONE_READS: number = 2;

/**
 Threshold below which a container's memory is reported in a refusal.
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
        podmanOutputExcerpt(answer,)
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
      `podman ps failed while confirming ${fullName} gone: ${podmanOutputExcerpt(answer,)}`,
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
        podmanOutputExcerpt(removed,)
      }`,
    );
  }
  /**
   How long this wait may keep reading the listing.
   */
  const timeoutMs = podmanDestroyTimeoutMs();
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   Consecutive reads that found the container gone.
   */
  let goneReads = 0;
  /**
   Whether the last read still found the container.
   */
  let lastStanding = false;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one bounded confirmation read per poll interval
    const standing = await podmanStillStanding(fullName,);
    lastStanding = standing;
    if (standing) {
      goneReads = 0;
    }
    else {
      goneReads += 1;
      if (goneReads >= SETTLED_GONE_READS)
        return;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between confirmation reads
    await wait(DESTROY_POLL_MS,);
  }
  /**
   What the bound ended on, in words.
   */
  const reason = lastStanding
    ? `the listing still showed it after ${String(timeoutMs,)}ms`
    : `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
  throw new Error(
    `the destroy of ${fullName} did not confirm it gone: ${reason}. The container may still stand; check with \`mvm --backend podman list\` and end it with \`mvm --backend podman destroy ${name}\`.`,
  );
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
  refuseDiskSizeOnProvider({
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    provider: 'podman',
  },);
  /**
   The numbers a create with this request gives its container.
   */
  const {
    memoryMiB,
    processors,
  } = podmanAllocation({
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  return {
    lines: [
      `this workstation runs a Podman container with ${String(processors,)} vCPUs and ${String(memoryMiB,)} MiB of memory at 0.0000 USD per hour, in region this-workstation, with no provider price list (priced at the choice)`,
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
