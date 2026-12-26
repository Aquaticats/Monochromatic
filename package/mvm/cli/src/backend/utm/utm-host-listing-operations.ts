/**
 The `leftovers` and `list` operations of the UTM backend: name what lies in
 mvm's folder on the Mac without a note, clear notes whose machine UTM no
 longer lists, and report the state of every noted machine from UTM's own
 listing.

 @module
 */

import type {
  Backend,
  Leftover,
} from '../types.ts';
import type { VmInfo, } from '../../list.ts';
import {
  askEveryHost,
  listHostFolder,
  listMachinesOnHost,
  readHostNotes,
  removeHostNote,
  type HostEntry,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { endUtmMachine, } from './utm-end.ts';
import { utmList, } from './utm-list.ts';
import {
  askUtmAndMacosMachineStates,
  clearGoneMacosNotes,
} from './utm-macos-listing-states.ts';
import { isMacosNote, } from './utm-macos-machine.ts';

//region Leftovers

/**
 Names what lies in mvm's own folder on one Mac without a note, leaving out the
 base and bookkeeping files, and removes nothing.

 @param entry - host entry of this Mac

 @returns leftovers on this Mac
 */
async function leftoversOnOneMac(entry: HostEntry,): Promise<readonly Leftover[]> {
  /**
   Alias of this Mac.
   */
  const { alias, } = entry;
  /**
   Folder name mvm's base lives under, which is not a machine.
   */
  const baseFolderName = 'base';
  /**
   Raw entries of mvm's folder, so the base folder and the helper are not reported as leftovers.
   */
  const entries: readonly string[] = await listHostFolder({
    alias,
    os: 'macos',
    path: utmBaseFolder(),
  },);
  /**
   Notes standing on this Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  /**
   Names notes account for: each machine's name and its attempt folder.
   */
  const noted = new Set(notes.flatMap(function names(note,) {
    return [
      note.name,
      note.folder.slice(note.folder.lastIndexOf('/',) + 1,),
    ];
  },),);
  /**
   Bookkeeping files, not machines.
   */
  const bookkeeping = new Set([
    'notes.json',
    'hold.json',
    baseFolderName,
    'macos-helper',
  ],);
  return entries.filter(function unaccounted(name,) {
    return (!bookkeeping.has(name,)) && (!noted.has(name,));
  },)
    .map(function leftover(name,): Leftover {
      return {
        backend: 'utm',
        display: `${name} in mvm's folder on host ${alias} (${utmBaseFolder()})`,
        host: alias,
        kind: 'host-leftover',
        name,
      };
    },);
}

/**
 Names what lies in mvm's own folder on every Mac the hosts file names without
 a note, leaving out the base and bookkeeping files, and removes nothing.

 @param args - optional host alias

 @returns leftovers on the Macs that answered

 @example
 ```ts
 const left = await leftovers({ host: 'm1' });
 ```
 */
export async function leftovers(args?: { readonly host?: string; },): Promise<readonly Leftover[]> {
  /**
   Leftovers of the Macs that answered, in the hosts file's order.
   */
  const { values, } = await askEveryHost({
    ask: leftoversOnOneMac,
    backend: 'utm',
    ...(args?.host === undefined ? {} : { host: args.host, }),
  },);
  return values.flatMap(function leftoversOf(hostLeft,) {
    return hostLeft;
  },);
}

//endregion Leftovers

//region List

/**
 Lists the noted machines of one Mac, clearing ready notes whose machine UTM no
 longer lists before it asks the states.

 @param entry - host entry of this Mac

 @returns one row per machine, matched by note identifier
 */
async function listOneMac(entry: HostEntry,): Promise<readonly VmInfo[]> {
  /**
   Alias of this Mac.
   */
  const { alias, } = entry;
  /**
   Notes standing on this Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  /**
   UTM's own listing, asked once.
   */
  const rows = await utmList({ alias, },);
  /**
   Whether UTM still lists an identifier.
   */
  const listed = new Set(rows.map(function uuidOf(row,) {
    return row.uuid;
  },),);
  await clearGoneMacosNotes({
    alias,
    notes,
  },);
  for (const note of notes) {
    if (isMacosNote(note,)) {
      // oxlint-disable-next-line no-continue -- macOS notes were cleared above
      continue;
    }
    if ((note.state !== 'ready') || (note.machineId === undefined)
      || listed.has(note.machineId))
      continue;
    /**
     Outcome of ending the machine UTM no longer lists.
     */
    // oxlint-disable-next-line no-await-in-loop -- one ended machine cleared at a time
    const outcome = await endUtmMachine({
      alias,
      note,
      os: 'macos',
    },);
    if (outcome.gone) {
      // oxlint-disable-next-line no-await-in-loop -- one note removed at a time
      await removeHostNote({
        alias,
        attempt: note.attempt,
        name: note.name,
        os: 'macos',
      },);
    }
  }
  return await listMachinesOnHost({
    askStates: askUtmAndMacosMachineStates,
    backend: 'utm',
    entry,
  },);
}

/**
 Lists the noted machines on every Mac the hosts file names, with the state UTM
 reports for each. A ready note whose identifier UTM no longer lists has its
 machine ended and its note removed once nothing remains.

 @param args - optional host alias

 @returns one row per machine, matched by note identifier

 @example
 ```ts
 const rows = await list({ host: 'm1' });
 ```
 */
export async function list(args?: { readonly host?: string; },): Promise<readonly VmInfo[]> {
  /**
   Rows of the Macs that answered, in the hosts file's order.
   */
  const { values, } = await askEveryHost({
    ask: listOneMac,
    backend: 'utm',
    ...(args?.host === undefined ? {} : { host: args.host, }),
  },);
  return values.flatMap(function rows(hostRows,) {
    return hostRows;
  },);
}

//endregion List
