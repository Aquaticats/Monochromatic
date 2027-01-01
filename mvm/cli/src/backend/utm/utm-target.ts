/**
 Choosing what a call may end: only a machine a note on this host names, by its
 identifier or by the name the note carries. A machine UTM lists whose name
 merely fits is never chosen, touched or counted.

 @module
 */

import type { HostNote, } from '../hosts/index.ts';

//region Resolving a note

/**
 Finds the note a destroy word names among the notes standing on the host.

 @param notes - notes read from the host

 @param word - machine name or provider identifier the caller typed

 @param by - which reading the caller asked for, or absent for name first then identifier

 @returns the note

 @throws Error when no note matches, naming that nothing is ended

 @example
 ```ts
 const note = findNotedMachine({ notes, word: 'mac-1' });
 ```
 */
export function findNotedMachine({
  by,
  notes,
  word,
}: {
  readonly notes: readonly HostNote[];
  readonly word: string;
  readonly by?: 'id' | 'name';
},): HostNote {
  /**
   Note matching the requested reading.
   */
  const found = (by === 'id')
    ? notes.find(function sameId(note,) {
      return note.machineId === word;
    },)
    : (by === 'name')
      ? notes.find(function sameName(note,) {
        return note.name === word;
      },)
      : notes.find(function sameNameOrId(note,) {
        return (note.name === word) || (note.machineId === word);
      },);
  if (found === undefined) {
    throw new Error(`no machine recorded in mvm's notes on this host matches ${(by === 'id') ? `identifier ${word}` : `name ${word}`}; nothing is ended, and a machine UTM lists under that name without a note is somebody else's`,);
  }
  return found;
}

//endregion Resolving a note
