/**
 The step before a machine is made on a host: hold the host, check that the
 machine would not take more than half of the memory programs could have, clear
 up after a note an unfinished create of that name left once the backend proves
 nothing of its identity remains, and write the new note.

 The maker and the clean-up and state questions are seams the host backends
 build on; no backend makes machines yet.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import { DEFAULT_FLOOR_MEMORY_GIB, } from '../size-request.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  hostOsFor,
  hostsForBackend,
  type HostBackendKind,
  type HostOs,
} from './config.ts';
import {
  describeGiB,
  hostAvailableMemoryBytes,
} from './host-memory.ts';
import {
  markHostNoteReady,
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
} from './host-note.ts';
import type {
  HostNote,
  HostNoteMaking,
} from './host-note-json.ts';
import { withHostHold, } from './host-hold.ts';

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

//region Memory

/**
 Refuses a machine that would take more than half of the memory programs could
 have on its host, naming both numbers.

 @param alias - SSH alias of the host

 @param availableBytes - memory programs could have

 @param memoryGiB - memory the machine would take

 @throws Error when the machine would take more than half

 @example
 ```ts
 refuseMachineOverHalfMemory({ alias: 'a-host', availableBytes: 1, memoryGiB: 1 });
 ```
 */
export function refuseMachineOverHalfMemory({
  alias,
  availableBytes,
  memoryGiB,
}: {
  readonly alias: string;
  readonly availableBytes: number;
  readonly memoryGiB: number;
},): void {
  /**
   Memory the machine would take, in bytes.
   */
  const requestedBytes = memoryGiB * BYTES_PER_GIB;
  if (requestedBytes > (availableBytes / 2)) {
    throw new Error(`host ${alias} has ${describeGiB(availableBytes,)} of memory programs could have; a machine asking for ${describeGiB(requestedBytes,)} would take more than half of it, so it is not made`,);
  }
}

//endregion Memory

//region Contracts a host backend hands over

/**
 What the maker is handed once the note is written and the host is held.
 */
export type HostMachinePlace = {
  readonly alias: string;
  readonly backend: HostBackendKind;
  readonly note: HostNoteMaking;
  readonly os: HostOs;
};

/**
 What the maker returns once the machine stands: what it made, and the
 backend's own identifier for the machine.
 */
export type HostMadeMachine = {
  readonly created: CreatedMachine;
  readonly machineId: string;
};

/**
 Answer of the backend's clean-up: either proof that nothing of the noted
 identity remains, or what is left.
 */
export type HostEndOutcomeGone = {
  readonly gone: true;
};

/**
 Answer of the backend's clean-up when something of the noted identity remains.
 */
export type HostEndOutcomeLeft = {
  readonly gone: false;
  readonly left: string;
};

/**
 Answer of the backend's clean-up either way.
 */
export type HostEndOutcome = HostEndOutcomeGone | HostEndOutcomeLeft;

/**
 Ends what a note's identity names on the host. The note carries the attempt
 identifier, the folder mvm chose for the attempt, and once ready the machine's
 own identifier, so nothing is ever ended by its name alone. Ending the SSH
 connection does not end the maker, so the backend reads the maker's process
 number and start time from the attempt folder, ends that process on the host or
 waits until it is gone, and only then looks; one look that finds nothing is no
 proof.

 @param args - host alias, operating system and note whose identity is ended

 @returns proof that nothing remains, or what is left

 @example
 ```ts
 const outcome = await endMachine({ alias: 'a-host', note, os: 'macos' });
 ```
 */
export type HostEndMachine = (args: {
  readonly alias: string;
  readonly os: HostOs;
  readonly note: HostNote;
},) => Promise<HostEndOutcome>;

/**
 State a backend reports for one noted machine.
 */
export type HostMachineState = 'running' | 'stopped' | 'ended';

/**
 One machine's state, matched to its note by the attempt identifier.
 */
export type HostMachineStateAnswer = {
  readonly attempt: string;
  readonly state: HostMachineState;
};

/**
 Asks the backend for the state of every machine the notes name, once per host.

 @param args - host alias, operating system and every note standing on the host

 @returns one answer per machine it could find

 @example
 ```ts
 const states = await askMachineStates({ alias: 'a-host', notes, os: 'macos' });
 ```
 */
export type HostAskMachineStates = (args: {
  readonly alias: string;
  readonly os: HostOs;
  readonly notes: readonly HostNote[];
},) => Promise<readonly HostMachineStateAnswer[]>;

//endregion Contracts a host backend hands over

//region The step before a machine

/**
 Holds the host, checks the memory, refuses a ready note of the same name as a
 name in use, ends what a cut-off note names and removes that note only on proof
 nothing remains, writes a new `making` note, calls the maker, then marks the
 note `ready` with the machine's own identifier. The note stays for the
 machine's whole life; a maker failure leaves the `making` note standing; a
 clean-up failure refuses and keeps the old note.

 @param backend - host backend making the machine

 @param host - host alias the call named, or absent

 @param name - machine name

 @param memoryGiB - memory the machine would take

 @param maker - work that makes the machine once the host is held and the note stands

 @param endMachine - backend clean-up ending what an earlier note's identity names

 @returns what the maker made and the machine's own identifier

 @throws Error when memory is over half, a ready note holds the name, clean-up leaves something or fails, or the maker fails

 @example
 ```ts
 const made = await beginHostMachine({ backend: 'utm', endMachine, maker, name: 'mac-1' });
 ```
 */
export async function beginHostMachine({
  askStates,
  backend,
  endMachine,
  folder,
  host,
  maker,
  machineId,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  name,
}: {
  readonly askStates?: HostAskMachineStates;
  readonly backend: HostBackendKind;
  readonly host?: string;
  readonly name: string;
  readonly folder: string;
  /**
   Identifier the backend knows before the machine starts, written into the
   note before anything runs, when the backend has one.
   */
  readonly machineId?: string;
  readonly memoryGiB?: number;
  readonly maker: (place: HostMachinePlace,) => Promise<HostMadeMachine>;
  readonly endMachine: HostEndMachine;
},): Promise<HostMadeMachine> {
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: beginHostMachine.name,
    l,
  },);
  /**
   Hosts offering this backend; create names one or the file has one.
   */
  const hosts = await hostsForBackend({
    backend,
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   The host this machine is made on.
   */
  const [entry,] = hosts;
  if (entry === undefined) {
    throw new Error(`no host offers the ${backend} backend`,);
  }
  /**
   Host operating system.
   */
  const os = hostOsFor(backend,);
  return await withHostHold({
    alias: entry.alias,
    fn: async function make(): Promise<HostMadeMachine> {
      /**
       Memory programs could have on the host.
       */
      const availableBytes = await hostAvailableMemoryBytes({
        alias: entry.alias,
        os,
      },);
      refuseMachineOverHalfMemory({
        alias: entry.alias,
        availableBytes,
        memoryGiB,
      },);
      /**
       Notes standing on the host before this create.
       */
      const notes = await readHostNotes({
        alias: entry.alias,
        os,
      },);
      /**
       Note with this name that stands before this create.
       */
      const previous = notes.find(function sameMachine(note,) {
        return note.name === name;
      },);
      if (previous !== undefined) {
        if (previous.state === 'ready') {
          /**
           Whether the host still lists the machine the ready note names.
           */
          let gone = false;
          if (askStates !== undefined) {
            /**
             States the backend answered for this note.
             */
            const states = await askStates({
              alias: entry.alias,
              notes: [previous,],
              os,
            },);
            gone = states.some(function ended(answer,) {
              return (answer.attempt === previous.attempt) && (answer.state === 'ended');
            },);
          }
          if (!gone) {
            throw new Error(`machine ${name} is already recorded ready on host ${entry.alias} (machine ${previous.machineId}, process ${String(previous.pid,)} on ${previous.computer} since ${previous.createdAt}), so this create refuses because the name is in use`,);
          }
        }
        rl.info(`ending what the note of ${name} left on host ${entry.alias}`,);
        /**
         What the backend's clean-up proved.
         */
        let outcome: HostEndOutcome = {
          gone: false,
          left: 'clean-up did not answer',
        };
        try {
          outcome = await endMachine({
            alias: entry.alias,
            note: previous,
            os,
          },);
        }
        catch (error: unknown) {
          throw new Error(
            `could not end what the unfinished note of ${name} on host ${entry.alias} names: ${caughtValueText(error,)}; the note stays`,
            { cause: error, },
          );
        }
        if (!outcome.gone) {
          throw new Error(`could not end what the unfinished note of ${name} on host ${entry.alias} names: ${outcome.left}; the note stays`,);
        }
        await removeHostNote({
          alias: entry.alias,
          attempt: previous.attempt,
          name,
          os,
        },);
      }
      /**
       The making note written before the machine is made.
       */
      const note = await writeHostNoteBeforeMachine({
        alias: entry.alias,
        backend,
        checkout: await repositoryRootFrom(process.cwd(),),
        folder,
        ...(machineId === undefined ? {} : { machineId, }),
        name,
        os,
      },);
      /**
       What the maker answered, with what a failed maker left ended and its
       note gone before the error goes on.
       */
      const made = await (async function runMaker(): Promise<HostMadeMachine> {
        try {
          return await maker({
            alias: entry.alias,
            backend,
            note,
            os,
          },);
        }
        catch (error: unknown) {
          /**
           What the backend proved about what the failed maker left.
           */
          let cleanupOutcome: HostEndOutcome = {
            gone: false,
            left: 'clean-up did not answer',
          };
          try {
            cleanupOutcome = await endMachine({
              alias: entry.alias,
              note,
              os,
            },);
          }
          catch (cleanupError: unknown) {
            throw new Error(
              `making ${name} on host ${entry.alias} failed: ${caughtValueText(error,)}; ending what it left also failed: ${caughtValueText(cleanupError,)}; the note stays`,
              { cause: cleanupError, },
            );
          }
          if (!cleanupOutcome.gone) {
            throw new Error(
              `making ${name} on host ${entry.alias} failed: ${caughtValueText(error,)}; ending what it left proved incomplete: ${cleanupOutcome.left}; the note stays`,
              { cause: error, },
            );
          }
          await removeHostNote({
            alias: entry.alias,
            attempt: note.attempt,
            name,
            os,
          },);
          throw error;
        }
      })();
      await markHostNoteReady({
        alias: entry.alias,
        machineId: made.machineId,
        note,
        os,
      },);
      return made;
    },
    os,
  },);
}

//endregion The step before a machine
