/**
 The `leftovers` and `list` operations of the UTM backend: name what lies in
 mvm's folder on the Mac without a note, clear notes whose machine UTM no
 longer lists or whose macOS helper is gone, report the state of every noted
 machine, and clear key folders no note names. One folder is named once:
 `hostRootFolder('macos')` from the shared host code.

 @module
 */

import type {
  Backend,
  Leftover,
} from '../types.ts';
import type { VmInfo, } from '../../list.ts';
import {
  askEveryHost,
  hostRootFolder,
  listHostFolder,
  listMachinesOnHost,
  readHostNotes,
  removeHostNote,
  type HostEntry,
} from '../hosts/index.ts';
import { endUtmMachine, } from './utm-end.ts';
import { utmList, } from './utm-list.ts';
import {
  askUtmAndMacosMachineStates,
  clearGoneMacosNotes,
} from './utm-macos-listing-states.ts';
import { isMacosNote, } from './utm-macos-machine.ts';
import { clearOrphanMachineKeyFolders, } from './utm-ssh-keys.ts';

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
   Root folder mvm keeps its files in on the Mac, the one setting every host
   backend shares.
   */
  const root = hostRootFolder('macos',);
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
    path: root,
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
      note.folder
        .slice(note.folder
          .lastIndexOf('/',)
          + 1,),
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
        display: `${name} in mvm's folder on host ${alias} (${root})`,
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
 Answer of one Mac's listing: its rows and every identifier its notes name, so
 key folders no note names are told from ones a create still needs.
 */
type OneMacListing = {
  readonly machineIds: readonly string[];
  readonly rows: readonly VmInfo[];
};

/**
 Identifiers one Mac's notes name.

 @param entry - host entry of this Mac

 @returns machine identifiers its notes carry
 */
async function machineIdsOnOneMac(entry: HostEntry,): Promise<readonly string[]> {
  /**
   Notes standing on this Mac.
   */
  const notes = await readHostNotes({
    alias: entry.alias,
    os: 'macos',
  },);
  return notes.flatMap(function idOf(note,) {
    return (note.machineId === undefined) ? [] : [note.machineId,];
  },);
}

/**
 Lists the noted machines of one Mac, clearing ready notes whose machine UTM no
 longer lists, or whose macOS helper is gone, before it asks the states.

 @param entry - host entry of this Mac

 @returns one row per machine, matched by note identifier, and the identifiers
 its notes name
 */
async function listOneMac(entry: HostEntry,): Promise<OneMacListing> {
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
  /**
   Rows of the Mac after stale notes were cleared.
   */
  const listedRows = await listMachinesOnHost({
    askStates: askUtmAndMacosMachineStates,
    backend: 'utm',
    entry,
  },);
  return {
    machineIds: notes.flatMap(function idOf(note,) {
      return (note.machineId === undefined) ? [] : [note.machineId,];
    },),
    rows: listedRows,
  };
}

/**
 Lists the noted machines on every Mac the hosts file names, with the state UTM
 reports for each. A ready note whose identifier UTM no longer lists has its
 machine ended and its note removed once nothing remains. Then clears key
 folders on this computer whose identifier no note names once they are older
 than any create can take.

 @param args - optional host alias

 @returns one row per machine, matched by note identifier

 @example
 ```ts
 const rows = await list({ host: 'm1' });
 ```
 */
export async function list(args?: { readonly host?: string; },): Promise<readonly VmInfo[]> {
  /**
   Answers of the Macs that answered, in the hosts file's order, and the names
   of any Mac that did not.
   */
  const {
    failures,
    values,
  } = await askEveryHost({
    ask: listOneMac,
    backend: 'utm',
    ...(args?.host === undefined ? {} : { host: args.host, }),
  },);
  /**
   Rows of the Macs that answered.
   */
  const rows = values.flatMap(function rowsOf(hostListing,) {
    return hostListing.rows;
  },);
  if (args?.host === undefined) {
    if (failures.length === 0) {
      /**
       Identifiers every Mac's notes name.
       */
      const ids = values.flatMap(function idsOf(hostListing,) {
        return hostListing.machineIds;
      },);
      await clearOrphanMachineKeyFolders({ namedIds: new Set(ids,), },);
    }
    return rows;
  }
  /**
   What every Mac the hosts file names answered for its notes.
   */
  const everywhere = await askEveryHost({
    ask: machineIdsOnOneMac,
    backend: 'utm',
  },);
  /**
   Failures the hosts that did not answer reported.
   */
  const everywhereFailures = everywhere.failures;
  /**
   Identifiers of the notes each Mac answered with.
   */
  const everywhereValues = everywhere.values;
  if (everywhereFailures.length === 0) {
    /**
     Identifiers every Mac's notes name.
     */
    const ids = everywhereValues.flatMap(function idsOf(oneMacIds,) {
      return oneMacIds;
    },);
    await clearOrphanMachineKeyFolders({ namedIds: new Set(ids,), },);
  }
  return rows;
}

//endregion List
