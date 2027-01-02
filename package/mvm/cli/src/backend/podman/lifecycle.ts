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
import {
  endEveryMachine,
  throwForStandingMachines,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import { waitUntilGone, } from '../container-routes/wait-until-gone.ts';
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
 Environment variable overriding {@link LIST_TIMEOUT_MS}, in milliseconds, for
 a test that cannot wait a real minute; invalid or non-positive values keep the
 default.
 */
const LIST_TIMEOUT_ENV: string = 'MVM_PODMAN_LIST_TIMEOUT_MS';

/**
 Reads the deadline of one listing command from {@link LIST_TIMEOUT_ENV} or
 {@link LIST_TIMEOUT_MS}.

 @returns milliseconds

 @example
 ```ts
 podmanListTimeoutMs(); // 60_000 without the variable
 ```
 */
export function podmanListTimeoutMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[LIST_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : LIST_TIMEOUT_MS;
}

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

 On 2027-01-01 six destroys took 12.1 to 12.5 s from start to end; ten times that,
 rounded to two minutes, calls no slow removal a container still standing.
 */
const DESTROY_TIMEOUT_MS: number = 120_000;

/**
 Environment variable overriding {@link DESTROY_TIMEOUT_MS}, in milliseconds, for
 a caller that needs the wait to end sooner.
 */
const DESTROY_TIMEOUT_ENV: string = 'MVM_PODMAN_DESTROY_TIMEOUT_MS';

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
    deadlineMs: podmanListTimeoutMs(),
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
    deadlineMs: podmanListTimeoutMs(),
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
 Reads the bound on the wait for a container to leave the listing.

 @returns milliseconds {@link DESTROY_TIMEOUT_ENV} names, or {@link DESTROY_TIMEOUT_MS} when it names no positive number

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
  return (Number.isFinite(configured,) && (configured > 0))
    ? configured
    : DESTROY_TIMEOUT_MS;
}

/**
 Destroys one Podman container by its name.

 @param target - destroy target; only the name reading is supported

 @throws Error when the identifier reading was asked for, Podman refuses, or the listing keeps naming the container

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
  if (target.by === 'run-name')
    refuseRunNameReading({ kind: 'podman', },);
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
   What `podman rm --force` answered. The time is zero because nothing in a
   machine answers the stop signal Podman would wait ten seconds for.
   */
  const removed = await runPodman({
    args: [
      'rm',
      '--force',
      '--time',
      '0',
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
  await waitUntilGone({
    check: async function standing(): Promise<boolean> {
      return await podmanStillStanding(fullName,);
    },
    intervalMs: DESTROY_POLL_MS,
    machine: fullName,
    remedy:
      `The container may still stand; check with \`mvm --backend podman list\` and end it with \`mvm --backend podman destroy ${name}\`.`,
    settledReads: SETTLED_GONE_READS,
    timeoutMs: podmanDestroyTimeoutMs(),
  },);
}

/**
 Ends one listed Podman container.

 @param container - container the listing returned

 @example
 ```ts
 await endListedContainer({ name: 'dev-01', state: 'running' });
 ```
 */
async function endListedContainer(container: VmInfo,): Promise<void> {
  await podmanDestroy({ word: container.name, },);
}

/**
 Names one listed Podman container for a sweep failure.

 @param container - container the listing returned

 @returns its unprefixed name

 @example
 ```ts
 containerName({ name: 'dev-01', state: 'running' }); // 'dev-01'
 ```
 */
function containerName(container: VmInfo,): string {
  return container.name;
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
  throwForStandingMachines(await endEveryMachine({
    end: endListedContainer,
    machines: containers,
    nameOf: containerName,
  },),);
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
