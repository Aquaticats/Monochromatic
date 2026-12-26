/**
 Reading the state of macOS machines from their helper process and attempt
 folder, and clearing a ready note whose helper or folder is already gone:
 `mvm list` ends such a machine and removes its note once nothing remains. A
 helper gone before its delete-after time leaves its note behind, and the next
 `mvm list` ends what remains.

 @module
 */

import {
  NO_MAKER_PROCESS,
  removeHostNote,
  type HostMachineStateAnswer,
  type HostNote,
  type MakerProcess,
} from '../hosts/index.ts';
import { readMacosHelperProcess, } from './macos-helper-process.ts';
import {
  endMacosMachine,
  folderStands,
  recordedProcessAlive,
} from './utm-macos-end.ts';
import { isMacosNote, } from './utm-macos-machine.ts';
import { utmList, } from './utm-list.ts';

//region Listing states

/**
 Asks UTM once for its list and reads macOS machines' states from their helper's
 process and attempt folder, so machines our helper runs and UTM never lists are
 reported truthfully.
 
 @param alias - Mac alias
 
 @param notes - every note standing on the host
 
 @returns one answer per noted machine

 @example
 ```ts
 const result = await askUtmAndMacosMachineStates();
 ```
 */
export async function askUtmAndMacosMachineStates({
  alias,
  notes,
}: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<readonly HostMachineStateAnswer[]> {
  /**
   Whether a note names a macOS machine.
   */
  const macos = new Set(notes.filter(function isMac(note,) {
    return isMacosNote(note,);
  },)
    .map(function attemptOf(note,) {
      return note.attempt;
    },),);
  /**
   UTM's own listing, asked once for the Linux machines.
   */
  const rows = (notes.some(function linux(note,) {
    return !macos.has(note.attempt,);
  },))
    ? await utmList({ alias, },)
    : [];
  /**
   UTM rows keyed by identifier.
   */
  const byUuid = new Map(rows.map(function byId(row,) {
    return [
      row.uuid,
      row,
    ] as const;
  },),);
  /**
   Answers collected.
   */
  const answers: HostMachineStateAnswer[] = [];
  for (const note of notes) {
    if (note.state === 'making') {
      continue;
    }
    if (macos.has(note.attempt,)) {
      /**
       Whether the attempt folder stands.
       */
      // oxlint-disable-next-line no-await-in-loop -- one folder check at a time
      const there = await folderStands({
        alias,
        folder: note.folder,
      },);
      if (!there) {
        answers.push({
          attempt: note.attempt,
          state: 'ended',
        },);
        continue;
      }
      /**
       Helper process record the folder holds.
       */
      // oxlint-disable-next-line no-await-in-loop -- one process record read at a time
      const helper = await readMacosHelperProcess({
        alias,
        folder: note.folder,
      },);
      if (helper === NO_MAKER_PROCESS) {
        answers.push({
          attempt: note.attempt,
          state: 'stopped',
        },);
        continue;
      }
      /**
       Whether the helper process is alive.
       */
      // oxlint-disable-next-line no-await-in-loop -- one process check at a time
      const alive = await recordedProcessAlive({
        alias,
        pid: helper.pid,
        startedAt: helper.startedAt,
      },);
      answers.push({
        attempt: note.attempt,
        state: alive ? 'running' : 'stopped',
      },);
      continue;
    }
    /**
     Row UTM lists under the note's identifier, when it lists one.
     */
    const row = byUuid.get(note.machineId ?? '',);
    answers.push({
      attempt: note.attempt,
      state: (row === undefined)
        ? 'ended'
        : (row.status === 'started')
          ? 'running'
          : (row.status === 'stopped')
            ? 'stopped'
            : 'ended',
    },);
  }
  return answers;
}

/**
 Clears ready macOS notes whose folder is gone or whose helper process no
 longer runs, as a Linux note is cleared when UTM no longer lists its machine.
 A helper gone before its delete-after time leaves its machine and note behind
 only until the next `mvm list`, which ends the machine and removes the note.

 @param alias - Mac alias
 
 @param notes - notes read from the host
 
 @example
 ```ts
 await clearGoneMacosNotes({ alias: 'm1', notes });
 ```
 */
export async function clearGoneMacosNotes({
  alias,
  notes,
}: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<void> {
  for (const note of notes) {
    if ((note.state !== 'ready') || (note.machineId === undefined))
      continue;
    if (!isMacosNote(note,))
      continue;
    /**
     Whether the attempt folder stands.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time
    const there = await folderStands({
      alias,
      folder: note.folder,
    },);
    /**
     Helper process record the folder holds, or none when the folder is gone.
     */
    let helper: MakerProcess | typeof NO_MAKER_PROCESS = NO_MAKER_PROCESS;
    if (there) {
      // oxlint-disable-next-line no-await-in-loop -- one process record read at a time
      helper = await readMacosHelperProcess({
        alias,
        folder: note.folder,
      },);
    }
    /**
     Whether the helper process stands alive, when its record exists.
     */
    let helperAlive = false;
    if (there && (helper !== NO_MAKER_PROCESS)) {
      // oxlint-disable-next-line no-await-in-loop -- one process check at a time
      helperAlive = await recordedProcessAlive({
        alias,
        pid: helper.pid,
        startedAt: helper.startedAt,
      },);
    }
    if (there && helperAlive)
      continue;
    /**
     What ending the machine proved.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time
    const outcome = await endMacosMachine({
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
}

//endregion Listing states
