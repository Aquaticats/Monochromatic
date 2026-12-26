/**
 The note the host keeps for a machine's whole life: `making` before the machine
 is made, `ready` once it stands with its own identifier, and gone only after a
 backend proves nothing of that identity is left.

 Each note is a file of its own in `notes/` under mvm's root folder on the host,
 named after its attempt. A writer writes only its own attempt's file, whole by
 a rename from a temporary file beside it, and a reader reads every note with
 one command on the host and names any damaged file without letting it hide
 another note. An old single `notes.json` file is read once, its notes moved to
 files of their own, and then removed.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { computerMark, } from '../computer-mark.ts';
import type { HostOs, } from './config.ts';
import {
  createHostFileExclusively,
  hostNotesPath,
  removeHostFile,
} from './host-files.ts';
import { processStartOf, } from './host-hold-holder.ts';
import {
  hostNotePath,
  hostNotesFolderPath,
  readHostNoteFiles,
  writeHostFileWhole,
} from './host-note-files.ts';
import {
  isHostNote,
  noteText,
  parseHostNotes,
  type HostNote,
  type HostNoteMaking,
  type HostNoteReady,
} from './host-note-json.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel a damaged note file parse returns after it has named the file.
 */
const NOT_A_NOTE: unique symbol = Symbol('note file is damaged and already named');

/**
 Sentinel an unparsable old notes file returns after it has named the file.
 */
const NOT_PARSED: unique symbol = Symbol('old notes file did not parse and was named');

//region Reading and writing

/**
 Names a damaged note file at warn level so it is not silent, and lets the
 reader go on with every other note.

 @param alias - SSH alias of the host

 @param file - note file path

 @param why - what is wrong with it
 */
function warnDamagedNote({
  alias,
  file,
  why,
}: {
  readonly alias: string;
  readonly file: string;
  readonly why: string;
},): void {
  tagged({
    tag: readHostNotes.name,
    l,
  },)
    .warn(`host ${alias}: note file ${file} is ${why}, so it is named here and hides no other note`,);
}

/**
 Attempt identifier a note file name carries.

 @param name - note file name

 @returns its attempt identifier
 */
function attemptOfFileName(name: string,): string {
  /**
   Ending of a note file name.
   */
  const ending = '.json';
  if (!name.endsWith(ending,))
    return name;
  return name.slice(
    0,
    name.length - ending.length,
  );
}

/**
 Parses one note file, answering the sentinel and naming the file when its text
 is empty, damaged or not one note.

 @param alias - SSH alias of the host

 @param file - full path of the note file

 @param name - file name

 @param text - file text

 @returns the note, or the sentinel when damaged
 */
function parseHostNoteFile({
  alias,
  file,
  name,
  text,
}: {
  readonly alias: string;
  readonly file: string;
  readonly name: string;
  readonly text: string;
},): HostNote | typeof NOT_A_NOTE {
  if (text.trim() === '') {
    warnDamagedNote({
      alias,
      file,
      why: 'empty',
    },);
    return NOT_A_NOTE;
  }
  /**
   Parsed note value, or the sentinel after JSON.parse failed.
   */
  const parseResult: { readonly value: unknown } | typeof NOT_PARSED = (function parse(): { readonly value: unknown } | typeof NOT_PARSED {
    try {
      return { value: JSON.parse(text,), };
    }
    catch (error: unknown) {
      warnDamagedNote({
        alias,
        file,
        why: `not parsed: ${caughtValueText(error,)}`,
      },);
      return NOT_PARSED;
    }
  })();
  if (parseResult === NOT_PARSED)
    return NOT_A_NOTE;
  /**
   Parsed value of the note file.
   */
  const parsed = parseResult.value;
  if (!isHostNote(parsed,)) {
    warnDamagedNote({
      alias,
      file,
      why: 'not one host note',
    },);
    return NOT_A_NOTE;
  }
  if (name !== `${parsed.attempt}.json`) {
    warnDamagedNote({
      alias,
      file,
      why: `named for another attempt than ${parsed.attempt}`,
    },);
    return NOT_A_NOTE;
  }
  return parsed;
}

/**
 Reads every note on a host with one command there, names any damaged note
 file without hiding the other notes, and moves an old single notes file into
 per-attempt files once.

 @param alias - SSH alias of the host

 @param os - host operating system

 @returns notes

 @throws Error when the host cannot be read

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
   Folder holding one note per attempt.
   */
  const folder = hostNotesFolderPath(os,);
  /**
   Path of the old single notes file.
   */
  const legacyPath = hostNotesPath(os,);
  /**
   Files and old notes text the host answered.
   */
  const sources = await readHostNoteFiles({
    alias,
    folder,
    legacyPath,
    os,
  },);
  /**
   Notes read from their own files, or from the old file before it is moved.
   */
  const notes: HostNote[] = [];
  /**
   Attempt identifiers whose note is in the answer.
   */
  const seenAttempts = new Set<string>();
  /**
   Attempt identifiers whose file stands in the notes folder, damaged or whole.
   */
  const fileAttempts = new Set<string>();
  for (const file of sources.files) {
    /**
     Attempt the file name names.
     */
    const attempt = attemptOfFileName(file.name,);
    fileAttempts.add(attempt,);
    /**
     Note parsed from this file, when it is whole.
     */
    const note = parseHostNoteFile({
      alias,
      file: `${folder}/${file.name}`,
      name: file.name,
      text: file.text,
    },);
    if ((note === NOT_A_NOTE) || seenAttempts.has(note.attempt))
      continue;
    notes.push(note,);
    seenAttempts.add(note.attempt,);
  }
  /**
   Old single notes file's text, absent when it stands not there.
   */
  const legacyText = sources.legacy;
  if (legacyText !== undefined) {
    /**
     Notes the old file holds, or the sentinel after parseHostNotes threw.
     */
    const legacyNotes: readonly HostNote[] | typeof NOT_PARSED = (function parseLegacy(): readonly HostNote[] | typeof NOT_PARSED {
      try {
        return parseHostNotes(legacyText,);
      }
      catch (error: unknown) {
        warnDamagedNote({
          alias,
          file: legacyPath,
          why: `not parsed: ${caughtValueText(error,)}`,
        },);
        return NOT_PARSED;
      }
    })();
    if (legacyNotes !== NOT_PARSED) {
      /**
       Old notes that have no file in the notes folder yet.
       */
      const toMove: HostNote[] = [];
      for (const note of legacyNotes) {
        if (fileAttempts.has(note.attempt,))
          continue;
        toMove.push(note,);
        if (seenAttempts.has(note.attempt,))
          continue;
        notes.push(note,);
        seenAttempts.add(note.attempt,);
      }
      /**
       Whether every old note now stands in its own file.
       */
      let movedAll = true;
      for (const note of toMove) {
        try {
          // oxlint-disable-next-line no-await-in-loop -- one note file created at a time
          await createHostFileExclusively({
            alias,
            os,
            path: hostNotePath({
              attempt: note.attempt,
              os,
            },),
            text: noteText(note,),
          },);
        }
        catch (error: unknown) {
          movedAll = false;
          warnDamagedNote({
            alias,
            file: legacyPath,
            why: `not moved to its own file for ${note.attempt}: ${caughtValueText(error,)}`,
          },);
        }
      }
      if (movedAll) {
        try {
          await removeHostFile({
            alias,
            os,
            path: legacyPath,
          },);
        }
        catch (error: unknown) {
          warnDamagedNote({
            alias,
            file: legacyPath,
            why: `not removed after its notes were moved: ${caughtValueText(error,)}`,
          },);
        }
      }
    }
  }
  return notes;
}

/**
 Writes a `making` note of its own on the host before a machine is made. Nobody
 else writes this attempt's file, and no other note's file is touched.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param backend - host backend making the machine

 @param name - machine name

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
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly backend: string;
  readonly checkout?: string;
  readonly folder: string;
  readonly machineId?: string;
  readonly name: string;
},): Promise<HostNoteMaking> {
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
  await writeHostFileWhole({
    alias,
    os,
    path: hostNotePath({
      attempt: note.attempt,
      os,
    },),
    text: noteText(note,),
  },);
  return note;
}

/**
 Marks a note `ready` with the machine's own identifier once its maker returned,
 writing only that attempt's file.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param note - making note to mark ready

 @param machineId - backend's own identifier for the machine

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
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly note: HostNoteMaking;
  readonly machineId: string;
},): Promise<HostNoteReady> {
  if (machineId === '')
    throw new Error(`the maker of ${note.name} on host ${alias} returned an empty machine identifier`,);
  /**
   Notes as they stand before this update.
   */
  const existing = await readHostNotes({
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
  await writeHostFileWhole({
    alias,
    os,
    path: hostNotePath({
      attempt: note.attempt,
      os,
    },),
    text: noteText(ready,),
  },);
  return ready;
}

/**
 Removes one machine's note from the host by its attempt's file name alone,
 only after its identity is proven gone. Other notes are never read or written.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param name - machine name

 @param attempt - identifier of the attempt whose note goes

 @example
 ```ts
 await removeHostNote({ alias: 'a-host', attempt: 'a-1', name: 'm1', os: 'macos' });
 ```
 */
export async function removeHostNote({
  alias,
  attempt,
  name,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly name: string;
  readonly attempt: string;
},): Promise<void> {
  tagged({
    tag: removeHostNote.name,
    l,
  },)
    .debug(`removing the note of ${name} on host ${alias}`,);
  await removeHostFile({
    alias,
    os,
    path: hostNotePath({
      attempt,
      os,
    },),
  },);
}

//endregion Reading and writing
