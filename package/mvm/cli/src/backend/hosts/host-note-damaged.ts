/**
 Naming a damaged note file at warn level without letting it hide another note,
 and parsing one note file into its note or the damaged marker.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isHostNote,
  type HostNote,
} from './host-note-json.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel a failed JSON.parse returns after the file was named.
 */
const UNPARSED_TEXT: unique symbol = Symbol('note file text did not parse and was named');

/**
 Answer of parsing one note file: its note, or that the file is damaged and was
 named already.
 */
export type ParsedHostNoteFile =
  | WholeHostNoteFile
  | DamagedHostNoteFile;

/**
 Whole note parsed from its file.
 */
type WholeHostNoteFile = {
  readonly kind: 'note';
  readonly note: HostNote;
};

/**
 Damaged note file marker.
 */
type DamagedHostNoteFile = {
  readonly kind: 'damaged';
};

/**
 Names a damaged note file at warn level so it is not silent, and lets the
 reader go on with every other note.

 @param alias - SSH alias of the host

 @param file - note file path

 @param why - what is wrong with it

 @example
 ```ts
 warnDamagedNote({ alias: 'a-host', file: '/a/notes/x.json', why: 'empty' });
 ```
 */
export function warnDamagedNote({
  alias,
  file,
  why,
}: {
  readonly alias: string;
  readonly file: string;
  readonly why: string;
},): void {
  tagged({
    tag: 'readHostNotes',
    l,
  },)
    .warn(`host ${alias}: note file ${file} is ${why}, so it is named here and hides no other note`,);
}

/**
 Parses one note file, answering the damaged marker and naming the file when its
 text is empty, damaged or not one note.

 @param alias - SSH alias of the host

 @param file - full path of the note file

 @param name - file name

 @param text - file text

 @returns the note, or the damaged marker

 @example
 ```ts
 parseHostNoteFile({ alias: 'a-host', file: '/a/notes/x.json', name: 'x.json', text: '{}' });
 ```
 */
export function parseHostNoteFile({
  alias,
  file,
  name,
  text,
}: {
  readonly alias: string;
  readonly file: string;
  readonly name: string;
  readonly text: string;
},): ParsedHostNoteFile {
  if (text.trim() === '') {
    warnDamagedNote({
      alias,
      file,
      why: 'empty',
    },);
    return { kind: 'damaged', };
  }
  /**
   Parsed note value, or the sentinel after JSON.parse failed.
   */
  const parseResult: { readonly value: unknown } | typeof UNPARSED_TEXT = (function parse(): { readonly value: unknown } | typeof UNPARSED_TEXT {
    try {
      return { value: JSON.parse(text,), };
    }
    catch (error: unknown) {
      warnDamagedNote({
        alias,
        file,
        why: `not parsed: ${caughtValueText(error,)}`,
      },);
      return UNPARSED_TEXT;
    }
  })();
  if (parseResult === UNPARSED_TEXT)
    return { kind: 'damaged', };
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
    return { kind: 'damaged', };
  }
  if (name !== `${parsed.attempt}.json`) {
    warnDamagedNote({
      alias,
      file,
      why: `named for another attempt than ${parsed.attempt}`,
    },);
    return { kind: 'damaged', };
  }
  return {
    kind: 'note',
    note: parsed,
  };
}
