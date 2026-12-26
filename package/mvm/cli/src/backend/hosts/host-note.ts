/**
 The note the host keeps for a machine's whole life: `making` before the machine
 is made, `ready` once it stands with its own identifier, and gone only after a
 backend proves nothing of that identity is left.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { computerMark, } from '../computer-mark.ts';
import type { HostOs, } from './config.ts';
import {
  hostNotesPath,
  readHostText,
  writeHostText,
} from './host-files.ts';
import { processStartOf, } from './host-hold-holder.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Types

/**
 Fields every note carries for the machine's whole life.
 */
export type HostNoteBase = {
  /**
   Machine name without mvm's prefix.
   */
  readonly name: string;
  /**
   Identifier of the create attempt, which the backend writes into the
   machine's notes field or folder name before the machine stands.
   */
  readonly attempt: string;
  /**
   Folder mvm chose on the host for this attempt. A machine whose files lie in
   this folder is what the note names from the first moment, under Hyper-V too,
   since New-VM has no notes parameter. The maker's script on the host writes
   its own process number and start time into this folder as its first act,
   because no maker process exists when the note is written.
   */
  readonly folder: string;
  /**
   Host backend that is making the machine.
   */
  readonly backend: string;
  /**
   ISO 8601 time the note was written.
   */
  readonly createdAt: string;
  /**
   Process that wrote it.
   */
  readonly pid: number;
  /**
   Start time of the process that wrote it, so a reused process number is
   never mistaken for the same builder.
   */
  readonly processStart?: string;
  /**
   Computer the note was written on, so its maker can be told from another's.
   */
  readonly computer: string;
  /**
   Checkout that wrote the note, so `destroy --all` ends only this checkout's
   machines and not another worktree's on the same computer.
   */
  readonly checkout?: string;
};

/**
 Note of a machine whose making may still be half done.
 */
export type HostNoteMaking = HostNoteBase & {
  readonly state: 'making';
  /**
   Identifier the backend knows before the machine starts, when it has one
   (UTM's UUID is chosen before the bundle is made). Absent on backends that
   learn their identifier only once the machine stands.
   */
  readonly machineId?: string;
};

/**
 Note of a machine that stands, carrying the backend's own identifier for it.
 */
export type HostNoteReady = HostNoteBase & {
  readonly state: 'ready';
  readonly machineId: string;
};

/**
 One machine `mvm` wrote down on a host. A ready note always names the
 machine's own identifier; nothing is ever ended by its name alone.
 */
export type HostNote = HostNoteMaking | HostNoteReady;

//endregion Types

//region Reading and writing

/**
 Whether a parsed value is one host note.

 @param value - parsed value

 @returns whether it is a note
 */
function isHostNote(value: unknown,): value is HostNote {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if ((!('name' in value)) || ((typeof value.name) !== 'string'))
    return false;
  if ((!('attempt' in value)) || ((typeof value.attempt) !== 'string'))
    return false;
  if ((!('folder' in value)) || ((typeof value.folder) !== 'string')
    || (value.folder === ''))
    return false;
  if ((!('backend' in value)) || ((typeof value.backend) !== 'string'))
    return false;
  if ((!('createdAt' in value)) || ((typeof value.createdAt) !== 'string'))
    return false;
  if ((!('pid' in value)) || ((typeof value.pid) !== 'number'))
    return false;
  if (('processStart' in value) && (value.processStart !== undefined)
    && ((typeof value.processStart) !== 'string'))
    return false;
  if ((!('computer' in value)) || ((typeof value.computer) !== 'string'))
    return false;
  if (('checkout' in value) && (value.checkout !== undefined)
    && ((typeof value.checkout) !== 'string'))
    return false;
  if (!('state' in value))
    return false;
  if (value.state === 'ready') {
    return ('machineId' in value) && ((typeof value.machineId) === 'string')
      && (value.machineId !== '');
  }
  if (value.state === 'making')
    return (!('machineId' in value)) || (value.machineId === undefined)
      || (((typeof value.machineId) === 'string') && (value.machineId !== ''));
  return false;
}

/**
 Parses the notes file's text.

 @param text - file content

 @returns notes

 @throws Error when the text is damaged

 @example
 ```ts
 parseHostNotes('[]'); // []
 ```
 */
export function parseHostNotes(text: string,): readonly HostNote[] {
  if (text.trim() === '')
    return [];
  /**
   Parsed file value.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      throw new Error(
        `the notes file is damaged: ${caughtValueText(error,)}`,
        { cause: error },
      );
    }
  })();
  if (!Array.isArray(parsed,)) {
    throw new Error('the notes file must hold an array of notes',);
  }
  /**
   Notes read so far.
   */
  const notes: HostNote[] = [];
  for (const entry of parsed) {
    if (!isHostNote(entry,)) {
      throw new Error('the notes file holds an entry that is not a note',);
    }
    notes.push(entry,);
  }
  return notes;
}

/**
 Serializes notes for the host's file.

 @param notes - notes to write

 @returns file text
 */
function notesText(notes: readonly HostNote[],): string {
  return `${JSON.stringify(
    notes,
    null,
    2,
  )}\n`;
}

/**
 Reads every note on a host.

 @param alias - SSH alias of the host

 @param os - host operating system

 @returns notes

 @throws Error when a note cannot be read or the file is damaged

 @example
 ```ts
 const notes = await readHostNotes({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function readHostNotes({
  alias,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
},): Promise<readonly HostNote[]> {
  /**
   Text of the notes file.
   */
  const text = await readHostText({
    alias,
    os,
    path: hostNotesPath(os,),
  },);
  try {
    return parseHostNotes(text,);
  }
  catch (error: unknown) {
    throw new Error(
      `host ${alias}: ${caughtValueText(error,)}`,
      { cause: error },
    );
  }
}

/**
 Writes every note on a host.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param notes - notes to write
 */
async function writeHostNotes({
  alias,
  notes,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly notes: readonly HostNote[];
},): Promise<void> {
  await writeHostText({
    alias,
    os,
    path: hostNotesPath(os,),
    text: notesText(notes,),
  },);
}

/**
 Writes a `making` note on the host before a machine is made.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param backend - host backend making the machine

 @param name - machine name

 @param notes - notes already on the host, when the caller just read them

 @returns the note written

 @example
 ```ts
 await writeHostNoteBeforeMachine({ alias: 'a-host', backend: 'utm', name: 'm1', os: 'macos' });
 ```
 */
export async function writeHostNoteBeforeMachine({
  alias,
  os,
  backend,
  checkout,
  folder,
  machineId,
  name,
  notes,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly backend: string;
  readonly checkout?: string;
  readonly folder: string;
  readonly machineId?: string;
  readonly name: string;
  readonly notes?: readonly HostNote[];
},): Promise<HostNoteMaking> {
  /**
   Notes as they stand before this one is written.
   */
  const existing = notes ?? await readHostNotes({
    alias,
    os,
  },);
  /**
   The new note.
   */
  const note: HostNoteMaking = {
    attempt: randomUUID(),
    backend,
    ...(checkout === undefined ? {} : { checkout, }),
    computer: await computerMark(),
    createdAt: new Date()
      .toISOString(),
    folder,
    ...(machineId === undefined ? {} : { machineId, }),
    name,
    pid: process.pid,
    processStart: await processStartOf(process.pid,),
    state: 'making',
  };
  await writeHostNotes({
    alias,
    notes: [
      ...existing.filter(function notThisMachine(entry,) {
        return entry.name !== name;
      },),
      note,
    ],
    os,
  },);
  return note;
}

/**
 Marks a note `ready` with the machine's own identifier once its maker returned.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param note - making note to mark ready

 @param machineId - backend's own identifier for the machine

 @param notes - notes already on the host, when the caller just read them

 @returns the ready note

 @throws Error when the note no longer stands or the identifier is empty

 @example
 ```ts
 await markHostNoteReady({ alias: 'a-host', machineId: 'vm-1', note, os: 'macos' });
 ```
 */
export async function markHostNoteReady({
  alias,
  machineId,
  note,
  notes,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly note: HostNoteMaking;
  readonly machineId: string;
  readonly notes?: readonly HostNote[];
},): Promise<HostNoteReady> {
  if (machineId === '')
    throw new Error(`the maker of ${note.name} on host ${alias} returned an empty machine identifier`,);
  /**
   Notes as they stand before this update.
   */
  const existing = notes ?? await readHostNotes({
    alias,
    os,
  },);
  /**
   The note the maker was handed, still standing.
   */
  const standing = existing.find(function sameAttempt(entry,) {
    return (entry.attempt === note.attempt) && (entry.name === note.name);
  },);
  if (standing === undefined)
    throw new Error(`the note of ${note.name} on host ${alias} vanished before its machine was recorded ready`,);
  /**
   The note marked ready with the machine's own identifier.
   */
  const ready: HostNoteReady = {
    ...note,
    machineId,
    state: 'ready',
  };
  await writeHostNotes({
    alias,
    notes: existing.map(function replace(entry,) {
      return (entry.attempt === note.attempt) ? ready : entry;
    },),
    os,
  },);
  return ready;
}

/**
 Removes one machine's note from the host, only after its identity is proven gone.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param name - machine name

 @param attempt - identifier of the attempt whose note goes

 @param notes - notes already on the host, when the caller just read them

 @example
 ```ts
 await removeHostNote({ alias: 'a-host', attempt: 'a-1', name: 'm1', os: 'macos' });
 ```
 */
export async function removeHostNote({
  alias,
  attempt,
  name,
  notes,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly name: string;
  readonly attempt: string;
  readonly notes?: readonly HostNote[];
},): Promise<void> {
  /**
   Notes as they stand before this removal.
   */
  const existing = notes ?? await readHostNotes({
    alias,
    os,
  },);
  /**
   Notes that stay.
   */
  const remaining = existing.filter(function notThisNote(entry,) {
    return !((entry.name === name) && (entry.attempt === attempt));
  },);
  if (remaining.length === existing.length)
    return;
  tagged({
    tag: removeHostNote.name,
    l,
  },)
    .debug(`removing the note of ${name} on host ${alias}`,);
  await writeHostNotes({
    alias,
    notes: remaining,
    os,
  },);
}

//endregion Reading and writing
