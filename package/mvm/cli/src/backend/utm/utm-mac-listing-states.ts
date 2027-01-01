/**
 Reading the state of macOS and Windows for Arm machines from their starter
 process and attempt folder, and clearing a ready note whose starter or folder
 is already gone: `mvm list` ends such a machine and removes its note once
 nothing remains. A starter gone before its delete-after time leaves its note
 behind, and the next `mvm list` ends what remains.

 @module
 */

import {
  NO_MAKER_PROCESS,
  removeHostNote,
  type HostMachineStateAnswer,
  type HostNote,
  type MakerProcess,
} from '../hosts/index.ts';
import { readMacStarterProcess, } from './mac-starter-process.ts';
import { isMacStarterNote, } from './mac-guest-note-kind.ts';
import { endMacMachine, } from './utm-mac-end.ts';
import {
  folderStands,
  recordedProcessAlive,
} from './mac-recorded-process.ts';
import { utmList, } from './utm-list.ts';

//region Listing states

/**
 Asks UTM once for its list and reads Mac starter machines' states from their
 starter's process and attempt folder, so machines our starter runs and UTM
 never lists are reported truthfully.

 @param alias - Mac alias

 @param notes - every note standing on the host

 @returns one answer per noted machine

 @example
 ```ts
 const result = await askUtmAndMacMachineStates();
 ```
 */
export async function askUtmAndMacMachineStates({
  alias,
  notes,
}: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<readonly HostMachineStateAnswer[]> {
  /**
   Whether a note names a machine run by mvm's own starter.
   */
  const started = new Set(notes.filter(function isStarted(note,) {
    return isMacStarterNote(note,);
  },)
    .map(function attemptOf(note,) {
      return note.attempt;
    },),);
  /**
   UTM's own listing, asked once for the Linux machines.
   */
  const rows = (notes.some(function linux(note,) {
    return !started.has(note.attempt,);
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
    if (started.has(note.attempt,)) {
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
       Starter process record the folder holds.
       */
      // oxlint-disable-next-line no-await-in-loop -- one process record read at a time
      const starter = await readMacStarterProcess({
        alias,
        folder: note.folder,
      },);
      if (starter === NO_MAKER_PROCESS) {
        answers.push({
          attempt: note.attempt,
          state: 'stopped',
        },);
        continue;
      }
      /**
       Whether the starter process is alive.
       */
      // oxlint-disable-next-line no-await-in-loop -- one process check at a time
      const alive = await recordedProcessAlive({
        alias,
        pid: starter.pid,
        startedAt: starter.startedAt,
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
 Clears ready Mac starter notes whose folder is gone or whose starter process
 no longer runs, as a Linux note is cleared when UTM no longer lists its
 machine. A starter gone before its delete-after time leaves its machine and
 note behind only until the next `mvm list`, which ends the machine and removes
 the note.

 @param alias - Mac alias

 @param notes - notes read from the host

 @example
 ```ts
 await clearGoneMacNotes({ alias: 'm1', notes });
 ```
 */
export async function clearGoneMacNotes({
  alias,
  notes,
}: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<void> {
  for (const note of notes) {
    if ((note.state !== 'ready') || (note.machineId === undefined))
      continue;
    if (!isMacStarterNote(note,))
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
     Starter process record the folder holds, or none when the folder is gone.
     */
    let starter: MakerProcess | typeof NO_MAKER_PROCESS = NO_MAKER_PROCESS;
    if (there) {
      // oxlint-disable-next-line no-await-in-loop -- one process record read at a time
      starter = await readMacStarterProcess({
        alias,
        folder: note.folder,
      },);
    }
    /**
     Whether the starter process stands alive, when its record exists.
     */
    let starterAlive = false;
    if (there && (starter !== NO_MAKER_PROCESS)) {
      // oxlint-disable-next-line no-await-in-loop -- one process check at a time
      starterAlive = await recordedProcessAlive({
        alias,
        pid: starter.pid,
        startedAt: starter.startedAt,
      },);
    }
    if (there && starterAlive)
      continue;
    /**
     What ending the machine proved.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time
    const outcome = await endMacMachine({
      alias,
      note,
      os: 'macos',
      tidy: true,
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

/**
 Clears ready macOS notes whose folder is gone or whose helper process no
 longer runs.

 @param args - Mac alias and notes


 @example
 ```ts
 await clearGoneMacosNotes({ alias: 'm1', notes });
 ```
 */
export async function clearGoneMacosNotes(args: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<void> {
  await clearGoneMacNotes(args,);
}

/**
 Asks UTM once for its list and reads macOS machines' states from their helper's
 process and attempt folder.

 @param args - Mac alias and notes

 @returns one answer per noted machine

 @example
 ```ts
 await askUtmAndMacosMachineStates({ alias: 'm1', notes });
 ```
 */
export async function askUtmAndMacosMachineStates(args: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
},): Promise<readonly HostMachineStateAnswer[]> {
  return await askUtmAndMacMachineStates(args,);
}

//endregion Listing states
