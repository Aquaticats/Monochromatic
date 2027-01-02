/**
 The `destroy` and `destroyAll` operations of the UTM backend: resolve the note
 a word names by identifier or name, end what the note's identity names, and
 remove the note only on proof nothing remains. `destroy --all` ends only notes
 this checkout wrote.

 @module
 */

import { repositoryRootFrom, } from '../../repository-root.ts';
import {
  endEveryMachine,
  throwForStandingMachines,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import {
  readHostNotes,
  removeHostNote,
} from '../hosts/index.ts';
import { endUtmMachine, } from './utm-end.ts';
import { utmAliasOf, } from './utm-host-lookup.ts';
import { endMacMachine, } from './utm-mac-end.ts';
import { isMacStarterNote, } from './mac-guest-note-kind.ts';
import { findNotedMachine, } from './utm-target.ts';

/**
 Ends one machine the caller names by identifier or by machine name.

 @param args - reading the caller asked for and the word to match

 @throws Error when no note matches or ending leaves something behind; the note stays

 @example
 ```ts
 await destroy({ by: 'name', word: 'mac-1' });
 ```
 */
export async function destroy(args: DestroyTarget,): Promise<void> {
  if (args.by === 'run-name')
    refuseRunNameReading({ kind: 'utm', },);
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  /**
   Notes on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  if (args.by === 'id') {
    /**
     Note whose identifier matches.
     */
    const byId = findNotedMachine({
      by: 'id',
      notes,
      word: args.word,
    },);
    /**
     Outcome of ending it.
     */
    const outcome = await (isMacStarterNote(byId,)
      ? endMacMachine
      : endUtmMachine)({
        alias,
        note: byId,
        os: 'macos',
      },);
    if (!outcome.gone) {
      throw new Error(`could not end machine ${byId.name} (UTM ${byId.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
    }
    await removeHostNote({
      alias,
      attempt: byId.attempt,
      name: byId.name,
      os: 'macos',
    },);
    return;
  }
  /**
   Note the name names.
   */
  const note = findNotedMachine({
    by: 'name',
    notes,
    word: args.word,
  },);
  /**
   Outcome of ending it.
   */
  const outcome = await (isMacStarterNote(note,)
    ? endMacMachine
    : endUtmMachine)({
      alias,
      note,
      os: 'macos',
    },);
  if (!outcome.gone) {
    throw new Error(`could not end machine ${note.name} (UTM ${note.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
  }
  await removeHostNote({
    alias,
    attempt: note.attempt,
    name: note.name,
    os: 'macos',
  },);
}

/**
 Names one UTM machine for a sweep failure.

 @param note - note standing on the Mac

 @returns its machine name

 @example
 ```ts
 noteMachineName(note); // 'mac-1'
 ```
 */
function noteMachineName(note: HostNote,): string {
  return note.name;
}

/**
 Ends every machine the notes of this checkout name on the Mac.

 @throws Error when ending a machine leaves something behind; its note stays

 @example
 ```ts
 await destroyAll();
 ```
 */
export async function destroyAll(): Promise<void> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf({},);
  /**
   Checkout mark of this checkout.
   */
  const checkout = await repositoryRootFrom(process.cwd(),);
  /**
   Notes on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  throwForStandingMachines(await endEveryMachine({
    end: async function endOne(note) {
      /**
       Outcome of ending this machine.
       */
      const outcome = await (isMacStarterNote(note,)
        ? endMacMachine
        : endUtmMachine)({
          alias,
          note,
          os: 'macos',
        },);
      if (!outcome.gone) {
        throw new Error(`could not end machine ${note.name} (UTM ${note.machineId ?? 'unrecorded'}) on host ${alias}: ${outcome.left}; the note stays`,);
      }
      await removeHostNote({
        alias,
        attempt: note.attempt,
        name: note.name,
        os: 'macos',
      },);
    },
    machines: notes.filter(function ownCheckout(note,) {
      return note.checkout === checkout;
    },),
    nameOf: noteMachineName,
  },),);
}
