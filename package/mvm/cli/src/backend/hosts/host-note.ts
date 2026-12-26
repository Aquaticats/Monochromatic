/**
 The note the host keeps before a machine is made, naming the machine and whose
 it is, so a connection that breaks in the middle leaves a note with half a
 machine rather than a machine nobody knows.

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

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Types

/**
 One machine `mvm` wrote down on a host before making it.
 */
export type HostNote = {
  /**
   Machine name without mvm's prefix.
   */
  readonly name: string;
  /**
   Random identifier of the create attempt that wrote the note.
   */
  readonly attempt: string;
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
   Computer the note was written on, so its maker can be told from another's.
   */
  readonly computer: string;
  /**
   Whether the maker had finished: `making` while the machine may be half made,
   `ready` once it stands.
   */
  readonly state: 'making' | 'ready';
};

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
  return ('name' in value) && ((typeof value.name) === 'string')
    && ('attempt' in value)
    && ((typeof value.attempt) === 'string')
    && ('backend' in value)
    && ((typeof value.backend) === 'string')
    && ('createdAt' in value)
    && ((typeof value.createdAt) === 'string')
    && ('pid' in value)
    && ((typeof value.pid) === 'number')
    && ('computer' in value)
    && ((typeof value.computer) === 'string')
    && ('state' in value)
    && ((value.state === 'making') || (value.state === 'ready'));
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
 Writes a note on the host before a machine is made.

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
  name,
  notes,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly backend: string;
  readonly name: string;
  readonly notes?: readonly HostNote[];
},): Promise<HostNote> {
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
  const note: HostNote = {
    attempt: randomUUID(),
    backend,
    computer: await computerMark(),
    createdAt: new Date()
      .toISOString(),
    name,
    pid: process.pid,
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
 Removes one machine's note from the host.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param name - machine name

 @param notes - notes already on the host, when the caller just read them
 
 @example
 ```ts
 await removeHostNote({ alias: 'a-host', name: 'm1', os: 'macos' });
 ```
 */
export async function removeHostNote({
  alias,
  os,
  name,
  notes,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly name: string;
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
  const remaining = existing.filter(function notThisMachine(entry,) {
    return entry.name !== name;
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
