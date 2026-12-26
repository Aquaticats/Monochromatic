/**
 The host places of the virtual provider: machines `auto` may make on the
 owner's Windows computer (Hyper-V) or Mac (UTM).

 The owner's decision of 2026-12-25 holds here: `auto` picks a host only for
 jobs no other place offers (macOS, Arm) and for the rest only when every cloud
 is full. A host that is off, asleep, unreachable or has no hosts file costs
 this create no noticeable time and never fails a create another place can do.
 A host without memory for the size is passed over with a line that says so.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readHostsFile, } from '../hosts/config.ts';
import {
  describeGiB,
  hostAvailableMemoryBytes,
} from '../hosts/host-memory.ts';
import {
  backendAt,
  markReady,
  newRecord,
  providerLabel,
} from './chain.ts';
import {
  listProvider,
  listsName,
  provesAbsence,
} from './chain-listings.ts';
import type {
  HostProviderName,
  ProviderRecord,
} from '../provider-records.ts';
import type { CreatedMachine, } from '../types.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import {
  AUTO_HOST_BOUND_MS,
  machineNameOfHost,
} from './host-places-facts.ts';

export { AUTO_HOST_BOUND_MS, } from './host-places-facts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Bytes in one gibibyte.
 */
const BYTES_PER_GIB = 1_073_741_824;

//endregion Constants

//region Types

/**
 Why a host may take one job: what only a host offers, or overflow.
 */
export type HostPlaceReason = 'macOS' | 'Arm' | 'overflow';

/**
 One host place `auto` may ask.
 */
export type HostPlace = {
  readonly alias: string;
  readonly backend: HostProviderName;
};

/**
 What trying the host places came to.
 */
export type HostPlacesAnswer =
  | {
    readonly kind: 'made';
    readonly made: CreatedMachine;
    readonly record: ProviderRecord;
  }
  | {
    readonly kind: 'refused';
    readonly refusals: readonly string[];
  };

/**
 The host places seam: the default reads the hosts file and the real host
 backends, tests inject a stand-in.
 */
export type HostPlaces = {
  /**
   Reads the host places the hosts file names, or none when no file stands or
   it cannot be read, never throwing.
   */
  readonly places: () => Promise<readonly HostPlace[]>;
  /**
   Memory programs could have on one host.
   */
  readonly availableMemory: (place: HostPlace,) => Promise<number>;
  /**
   Makes one machine on one host.
   */
  readonly create: (
    place: HostPlace,
    args: VirtualCreateRequest,
  ) => Promise<CreatedMachine>;
  /**
   Milliseconds a host may take to answer the question before a create, or
   the default {@link AUTO_HOST_BOUND_MS} when absent. Tests hand in a short
   bound.
   */
  readonly questionBoundMs?: number;
};

//endregion Types

//region Why a host may take the job

/**
 Why `auto` may send one job to a host computer, or empty text when it may not.

 @param args - create request

 @returns the special reason, or empty text

 @example
 ```ts
 hostJobReason({ image: 'macos' }); // 'macOS'
 ```
 */
export function hostJobReason(args: {
  readonly image?: string;
}): 'macOS' | 'Arm' | '' {
  if (args.image === 'macos')
    return 'macOS';
  if ((args.image ?? '').toLowerCase()
    .includes('arm64',))
    return 'Arm';
  return '';
}

//endregion Why a host may take the job

//region Default seam

/**
 Reads the hosts file without failing a create: a missing or damaged file means
 no host places.

 @returns host places named in the file, or none
 */
async function defaultPlaces(): Promise<readonly HostPlace[]> {
  try {
    /**
     Hosts the file names.
     */
    const entries = await readHostsFile();
    /**
     Host places collected.
     */
    const places: HostPlace[] = [];
    for (const entry of entries) {
      for (const backend of entry.backends) {
        if ((backend === 'hyper-v') || (backend === 'utm'))
          places.push({
            alias: entry.alias,
            backend,
          },);
      }
    }
    return places;
  }
  catch (error: unknown) {
    tagged({
      l,
      tag: defaultPlaces.name,
    },)
      .info(`no host place was asked for this create: ${caughtValueText(error,)}`,);
    return [];
  }
}

/**
 The default host places seam over the real hosts file and backends.
 */
export const defaultHostPlaces: HostPlaces = {
  places: defaultPlaces,
  questionBoundMs: AUTO_HOST_BOUND_MS,
  availableMemory: async function availableMemory(place,) {
    return await hostAvailableMemoryBytes({
      alias: place.alias,
      os: (place.backend === 'utm') ? 'macos' : 'windows',
    },);
  },
  create: async function create(place, args,) {
    if (place.backend === 'utm') {
      /**
       UTM backend module, loaded only when one is asked.
       */
      const { utmBackend, } = await import('../utm/utm-operations.ts');
      return await utmBackend.create({
        ...args,
        host: place.alias,
      },);
    }
    /**
     Hyper-V backend module, loaded only when one is asked.
     */
    const { hyperVBackend, } = await import('../hyper-v/operations.ts');
    return await hyperVBackend.create({
      ...args,
      host: place.alias,
    },);
  },
};

//endregion Default seam

//region Bounded wait

/**
 Answers the marker when the work takes longer than its bound.

 @param work - promise to wait for

 @param ms - bound in milliseconds

 @param marker - value answered on timeout

 @returns the work's value or the marker
 */
async function bounded<T, TMarker>({
  marker,
  ms,
  work,
}: {
  readonly ms: number;
  readonly marker: TMarker;
  readonly work: () => Promise<T>;
},): Promise<T | TMarker> {
  /**
   Timer started for this bound, cleared when the work answers first.
   */
  const timers: ReturnType<typeof setTimeout>[] = [];
  /**
   Clears the bound's timer when the work answers first.
   */
  using _clear = {
    [Symbol.dispose](): void {
      for (const timer of timers)
        clearTimeout(timer,);
    },
  };
  return await Promise.race([
    work(),
    new Promise<TMarker>(function waitOut(resolve,) {
      timers.push(setTimeout(
        function timesUp() {
          resolve(marker,);
        },
        ms,
      ),);
    },),
  ],);
}

//endregion Bounded wait

//region Record

/**
 Clears the creating record of a failed host create once a listing confirms the
 host left no machine, ending one that still stands first.

 @param ctx - virtual context

 @param place - host place the create asked

 @param name - machine name without mvm's prefix

 @returns empty text when the record may go, or why it stays
 */
async function clearFailedHostRecord({
  ctx,
  name,
  place,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly place: HostPlace;
},): Promise<string> {
  /**
   Backend of the host place.
   */
  const backend = backendAt({
    place: place.backend,
    providers: ctx.providers,
  },);
  try {
    /**
     The host's listing after the failed create.
     */
    const listing = await listProvider({
      backend,
      host: place.alias,
      provider: place.backend,
    },);
    if (listsName({
      listing,
      name,
    },)) {
      await backend.destroy({
        host: place.alias,
        word: name,
      },);
    }
    /**
     Listing after ending what still stood.
     */
    const after = await listProvider({
      backend,
      host: place.alias,
      provider: place.backend,
    },);
    if (!provesAbsence({ listing: after, },)) {
      return `the record stays because ${providerLabel(place.backend,)} could not confirm ${name} gone: ${after.failure}`;
    }
    await ctx.records.remove(name,);
    return '';
  }
  catch (error: unknown) {
    return `the record stays because ${providerLabel(place.backend,)} could not be asked: ${caughtValueText(error,)}`;
  }
}

//endregion Record

//region Trying the host places

/**
 Tries every host place in turn for one create: a host that does not answer or
 has no room for the size is passed over with a line, and a refusal never
 fails a create another place can do.

 @param args - create request with its needs

 @param ctx - virtual context

 @param reason - why a host may take this job

 @param refusals - sentences naming each refusal, appended to

 @param rl - logger

 @returns the machine or the refusals

 @example
 ```ts
 await tryHostPlaces({ args, ctx, reason: 'macOS', refusals, rl });
 ```
 */
export async function tryHostPlaces({
  args,
  ctx,
  reason,
  refusals,
  rl,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly reason: HostPlaceReason;
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<HostPlacesAnswer> {
  /**
   Seam reading the host places.
   */
  const seam = ctx.hostPlaces;
  /**
   Bound on the question alone whether a host is there and has room; a create
   runs to the backend's own end.
   */
  const questionBoundMs = seam.questionBoundMs ?? AUTO_HOST_BOUND_MS;
  /**
   Host places the hosts file names, narrowed to the host that offers a special
   job: only the Mac offers macOS and Arm machines.
   */
  const places = (await bounded({
    marker: [] as readonly HostPlace[],
    ms: questionBoundMs,
    work: seam.places,
  },)).filter(function acceptsReason(place,) {
    return ((reason !== 'macOS') && (reason !== 'Arm')) || (place.backend === 'utm');
  },);
  /**
   Size requested in gibibytes.
   */
  const memoryGiB = args.memoryGiB ?? 2;
  /**
   Lines saying why earlier hosts were passed over, carried into the answer.
   */
  const passedOver: string[] = [];
  for (const place of places) {
    /**
     Question answer: room, no room, timed out, or the line naming why.
     */
    const question = await bounded({
      marker: 'timed-out' as const,
      ms: questionBoundMs,
      work: async function askRoom(): Promise<
        | { readonly room: true; }
        | { readonly room: false; readonly line: string; }
      > {
        /**
         Memory programs could have on the host.
         */
        const availableBytes = await seam.availableMemory(place,);
        /**
         Bytes this machine would take.
         */
        const requestedBytes = memoryGiB * BYTES_PER_GIB;
        if (requestedBytes > (availableBytes / 2)) {
          return {
            line: `host ${place.alias} was passed over for ${args.name}: it has ${describeGiB(availableBytes,)} of memory programs could have, and a machine asking for ${describeGiB(requestedBytes,)} would take more than half of it`,
            room: false,
          };
        }
        return { room: true, };
      },
    },);
    if ((question === 'timed-out') || (!question.room)) {
      /**
       Line saying why this host was passed over.
       */
      const line = (question === 'timed-out')
        ? `host ${place.alias} did not answer within ${String(questionBoundMs,)} ms, so it was passed over for ${args.name}`
        : question.line;
      rl.info(line,);
      // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
      refusals.push(line,);
      passedOver.push(line,);
      continue;
    }
    /**
     Creating record written before the host creates, so a process killed
     during the create still leaves a record that finds the machine.
     */
    const creating = await newRecord({
      ctx,
      host: place.alias,
      name: args.name,
      ...((args.forOneCommand === true) ? { owner: 'run' as const, } : {}),
      provider: place.backend,
      state: 'creating',
    },);
    await ctx.records.writeCreating(creating,);
    /**
     What the host create answered, or its failure.
     */
    const outcome = await (async function createOnPlace(): Promise<
      | { readonly made: CreatedMachine; }
      | { readonly error: unknown; }
    > {
      try {
        return { made: await seam.create(place, args,), };
      }
      catch (error: unknown) {
        return { error, };
      }
    })();
    if ('error' in outcome) {
      /**
       Why the host refused.
       */
      const refused = `host ${place.alias} refused ${args.name}: ${caughtValueText(outcome.error,)}`;
      /**
       What the follow-up listing proved about the creating record.
       */
      const recordState = await clearFailedHostRecord({
        ctx,
        name: args.name,
        place,
      },);
      /**
       Line saying why this host was passed over.
       */
      const line = (recordState === '') ? refused : `${refused}; ${recordState}`;
      rl.info(line,);
      // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
      refusals.push(line,);
      passedOver.push(line,);
      continue;
    }
    /**
     What the host made.
     */
    const { made, } = outcome;
    /**
     The record marked ready, keeping its host alias and attempt.
     */
    const record = await markReady({
      ctx,
      creating,
      ...(made.providerName === undefined ? {} : { providerName: made.providerName, }),
    },);
    /**
     Sentence naming the place and why it was chosen.
     */
    const line = `mvm: ${args.name} was created on ${machineNameOfHost({
      alias: place.alias,
      backend: place.backend,
    },)} provider because ${(reason === 'overflow') ? 'every cloud and this workstation were full' : `the job needs ${reason}, which only this host offers`}`;
    rl.info(line,);
    return {
      kind: 'made',
      made: {
        ...made,
        notes: [
          ...(made.notes ?? []),
          ...passedOver,
          line,
        ],
        provider: place.backend,
      },
      record,
    };
  }
  return {
    kind: 'refused',
    refusals,
  };
}

//endregion Trying the host places
