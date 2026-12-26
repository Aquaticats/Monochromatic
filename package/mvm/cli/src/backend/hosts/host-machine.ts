/**
 The step before a machine is made on a host: hold the host, check that the
 machine would not take more than half of the memory programs could have, clear
 a note an unfinished create of that name left, and write the new note.

 No machine is made by this package yet; `beginHostMachine` takes the maker as a
 seam so the note, the hold and the memory check stand ready for the backends
 that will make them.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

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
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
  type HostNote,
} from './host-note.ts';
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

//region The step before a machine

/**
 What the maker is handed once the note is written and the host is held.
 */
export type HostMachinePlace = {
  readonly alias: string;
  readonly backend: HostBackendKind;
  readonly note: HostNote;
  readonly os: HostOs;
};

/**
 Holds the host, checks the memory, writes the note before the machine, and
 calls the maker. The note stays when the maker fails or is killed; the next
 create of that name clears it first.

 @param backend - host backend making the machine

 @param host - host alias the call named, or absent

 @param name - machine name

 @param memoryGiB - memory the machine would take

 @param maker - work that makes the machine once the host is held and the note stands

 @returns what the maker answered

 @throws Error when the machine would take more than half the host's memory, or the maker fails

 @example
 ```ts
 await beginHostMachine({ backend: 'utm', name: 'mac-1', maker: async () => made });
 ```
 */
export async function beginHostMachine({
  backend,
  host,
  name,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  maker,
}: {
  readonly backend: HostBackendKind;
  readonly host?: string;
  readonly name: string;
  readonly memoryGiB?: number;
  readonly maker: (place: HostMachinePlace,) => Promise<CreatedMachine>;
},): Promise<CreatedMachine> {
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
    fn: async function make(): Promise<CreatedMachine> {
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
       Note an unfinished create of this name left, when one stands.
       */
      const previous = notes.find(function sameMachine(note,) {
        return note.name === name;
      },);
      if (previous !== undefined) {
        rl.info(`clearing the note left by an unfinished create of ${name} on host ${entry.alias}`,);
        await removeHostNote({
          alias: entry.alias,
          name,
          notes,
          os,
        },);
      }
      /**
       The note written before the machine is made.
       */
      const note = await writeHostNoteBeforeMachine({
        alias: entry.alias,
        backend,
        name,
        os,
      },);
      /**
       What the maker answered.
       */
      const made = await maker({
        alias: entry.alias,
        backend,
        note,
        os,
      },);
      await removeHostNote({
        alias: entry.alias,
        name,
        os,
      },);
      return made;
    },
    os,
  },);
}

//endregion The step before a machine
