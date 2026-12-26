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

import { VM_PREFIX, } from '../../config.ts';
import {
  describeGiB,
} from '../hosts/host-memory.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import {
  listProvider,
  listsName,
  provesAbsence,
} from './chain-listings.ts';
import {
  markReady,
  newRecord,
} from './chain-records.ts';
import {
  backendAt,
  providerLabel,
  type VirtualContext,
} from './chain-types.ts';
import type { CreatedMachine, } from '../types.ts';
import type { ProviderRecord, } from '../provider-records.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import {
  AUTO_HOST_BOUND_MS,
  boundedQuestion,
  machineNameOfHost,
} from './host-places-facts.ts';
import type {
  HostPlace,
  HostPlaceReason,
  HostPlaces,
  HostPlacesAnswer,
} from './host-places-types.ts';

export { AUTO_HOST_BOUND_MS, } from './host-places-facts.ts';
export type {
  HostPlace,
  HostPlaceReason,
  HostPlaces,
  HostPlacesAnswer,
} from './host-places-types.ts';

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

//region Record

/**
 Whether one host note names a machine this auto attempt made: the same
 computer, process and process start as the creating record, and the same host
 backend.

 @param creating - creating record written before the host create

 @param note - note read from the host

 @returns whether the note is this attempt's own
 */
function noteFromThisAttempt({
  creating,
  note,
}: {
  readonly creating: ProviderRecord;
  readonly note: HostNote;
},): boolean {
  if (note.pid !== creating.pid)
    return false;
  if ((creating.processStart !== '') && (note.processStart !== creating.processStart))
    return false;
  if ((creating.computer !== undefined) && (note.computer !== creating.computer))
    return false;
  return note.backend === creating.provider;
}

/**
 Clears the creating record of a failed host create once a listing confirms the
 host left no machine. A machine that still stands is ended only when every
 host note naming it proves this attempt made it; otherwise it is left untouched
 and the record stays.

 @param ctx - virtual context

 @param creating - creating record written before the host create

 @param name - machine name without mvm's prefix

 @param place - host place the create asked

 @returns empty text when the record may go, or why it stays
 */
async function clearFailedHostRecord({
  creating,
  ctx,
  name,
  place,
}: {
  readonly ctx: VirtualContext;
  readonly creating: ProviderRecord;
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
      /**
       Host notes naming the machine the listing shows.
       */
      const notes = await ctx.hostPlaces.notesNamed(
        place,
        name,
      );
      /**
       Whether notes stand and every one is this attempt's own.
       */
      const proved = (notes.length > 0)
        && notes.every(function fromThisAttempt(note,) {
          return noteFromThisAttempt({
            creating,
            note,
          },);
        },);
      if (!proved) {
        return `the record stays because host ${place.alias} lists ${VM_PREFIX}${name} and no host note proves this attempt made it, so it was left untouched`;
      }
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
    if (listsName({
      listing: after,
      name,
    },)) {
      return `the record stays because ${providerLabel(place.backend,)} still lists ${VM_PREFIX}${name} after its destroy`;
    }
    await ctx.records
      .remove(name,);
    return '';
  }
  catch (error: unknown) {
    return `the record stays because ${providerLabel(place.backend,)} could not be asked: ${caughtValueText(error,)}`;
  }
}

/**
 Answer of one host's bounded question whether it has room and lacks the name.

 Either the host takes the job, or it is passed over with the line saying why.
 */
type HostQuestionAnswer =
  | { readonly kind: 'room'; }
  | { readonly kind: 'passed'; readonly line: string; };

/**
 Asks one host, within the bound and with its abort signal, whether it has
 memory and lacks the name; a timeout or a failed question passes the host over
 with its line.

 @param args - create request

 @param place - host place to ask

 @param questionBoundMs - milliseconds the question may take

 @returns whether the host has room, or the line saying why it was passed over
 */
async function questionForHost({
  args,
  place,
  questionBoundMs,
  seam,
}: {
  readonly args: VirtualCreateRequest;
  readonly place: HostPlace;
  readonly questionBoundMs: number;
  readonly seam: HostPlaces;
},): Promise<HostQuestionAnswer> {
  /**
   Size requested in gibibytes.
   */
  const memoryGiB = args.memoryGiB ?? 2;
  try {
    /**
     Answer of the bounded question, or its timeout marker.
     */
    const question = await boundedQuestion({
      marker: 'timed-out' as const,
      ms: questionBoundMs,
      work: async function askRoom(signal,): Promise<HostQuestionAnswer> {
        /**
         Notes standing on the host under this machine name.
         */
        const notes = await seam.notesNamed(
          place,
          args.name,
          signal,
        );
        if (notes.length > 0) {
          return {
            kind: 'passed',
            line: `host ${place.alias} was passed over for ${args.name}: it already lists ${VM_PREFIX}${args.name}`,
          };
        }
        /**
         Memory programs could have on the host.
         */
        const availableBytes = await seam.availableMemory(
          place,
          signal,
        );
        /**
         Bytes this machine would take.
         */
        const requestedBytes = memoryGiB * BYTES_PER_GIB;
        if (requestedBytes > (availableBytes / 2)) {
          return {
            kind: 'passed',
            line: `host ${place.alias} was passed over for ${args.name}: it has ${describeGiB(availableBytes,)} of memory programs could have, and a machine asking for ${describeGiB(requestedBytes,)} would take more than half of it`,
          };
        }
        return { kind: 'room', };
      },
    },);
    if (question === 'timed-out') {
      return {
        kind: 'passed',
        line: `host ${place.alias} did not answer within ${String(questionBoundMs,)} ms, so it was passed over for ${args.name}`,
      };
    }
    return question;
  }
  catch (error: unknown) {
    return {
      kind: 'passed',
      line: `host ${place.alias} was passed over for ${args.name}: it could not be asked: ${caughtValueText(error,)}`,
    };
  }
}

//endregion Record

//region Trying the host places

/**
 Tries every host place in turn for one create: a host that does not answer its
 question or has no room for the size is passed over with a line, its create
 then runs to the backend's own end, and a refusal never fails a create another
 place can do.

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
  const places = (await (async function readPlaces(): Promise<readonly HostPlace[]> {
    try {
      return await boundedQuestion({
        marker: [] as readonly HostPlace[],
        ms: questionBoundMs,
        work: async function answerPlaces(): Promise<readonly HostPlace[]> {
          return await seam.places();
        },
      },);
    }
    catch (error: unknown) {
      rl.info(`no host place was asked for ${args.name}: the hosts file could not be read: ${caughtValueText(error,)}`,);
      return [];
    }
  })()).filter(function acceptsReason(place,) {
    return ((reason !== 'macOS') && (reason !== 'Arm')) || (place.backend === 'utm');
  },);
  /**
   Lines saying why earlier hosts were passed over, carried into the answer.
   */
  const passedOver: string[] = [];
  for (const place of places) {
    /**
     Question answer: room, or why the host was passed over.
     */
    // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
    const question = await questionForHost({
      args,
      place,
      questionBoundMs,
      seam,
    },);
    if (question.kind === 'passed') {
      rl.info(question.line,);
      refusals.push(question.line,);
      passedOver.push(question.line,);
      continue;
    }
    /**
     Creating record written before the host creates, so a process killed
     during the create still leaves a record that finds the machine.
     */
    // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
    const creating = await newRecord({
      ctx,
      host: place.alias,
      name: args.name,
      ...((args.forOneCommand === true) ? { owner: 'run' as const, } : {}),
      provider: place.backend,
      state: 'creating',
    },);
    // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
    await ctx.records
      .writeCreating(creating,);
    /**
     What the host create answered, or its failure.
     */
    // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
    const outcome = await (async function createOnPlace(): Promise<
      | {
        readonly made: CreatedMachine;
      }
        | {
          readonly error: unknown;
        }
      > {
      try {
        return {
          made: await seam.create(
            place,
            args,
          ),
        };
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
      // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
      const recordState = await clearFailedHostRecord({
        creating,
        ctx,
        name: args.name,
        place,
      },);
      /**
       Line saying why this host was passed over.
       */
      const line = (recordState === '') ? refused : `${refused}; ${recordState}`;
      rl.info(line,);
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
    // oxlint-disable-next-line no-await-in-loop -- hosts are asked one at a time, stopping at the first that answers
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
