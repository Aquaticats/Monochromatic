/**
 The host note's shape and JSON text: types carried for a machine's whole life,
 the check that a parsed value is one note, the old single notes file's parser,
 and the text one note file holds.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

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

//region JSON text

/**
 Whether a parsed value is one host note.

 @param value - parsed value

 @returns whether it is a note

 @example
 ```ts
 isHostNote({}); // false
 ```
 */
export function isHostNote(value: unknown,): value is HostNote {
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
 Parses the old single notes file's text.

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
        { cause: error, },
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
 Serializes one note for its own file.

 @param note - note to write

 @returns file text

 @example
 ```ts
 noteText(note); // one line of JSON ending in a newline
 ```
 */
export function noteText(note: HostNote,): string {
  return `${JSON.stringify(note)}\n`;
}

//endregion JSON text
