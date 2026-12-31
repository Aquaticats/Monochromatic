/**
 The characters, strings and addresses the `BUILD` file reader tells apart, and where a read that stopped stopped.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

//region Reading that kept the input's place on failure

/**
 What a read of a text holds: the value it found, or where in the text it stopped.
 */
export type ReadResult<T> =
  | {
    readonly present: true;
    /**
     The value the read found.
     */
    readonly value: T;
  }
    | {
      readonly present: false;
      /**
       Where the read stopped in the text.
       */
      readonly at: number;
    };

/**
 A value a read found.

 @param value - the value the read found

 @returns the found form, carrying the value

 @example
 ```ts
 shown('present');
 ```
 */
export function shown<T>(value: T,): ReadResult<T> {
  return {
    present: true,
    value,
  };
}

/**
 A read that stopped at one place.

 @param at - where the read stopped

 @returns the stopped form

 @example
 ```ts
 stoppedAt(0);
 ```
 */
export function stoppedAt(at: number,): ReadResult<never> {
  return {
    present: false,
    at,
  };
}

//endregion Reading that kept the input's place on failure

//region The characters the reader tells apart

/**
 The characters that hold two pieces of a declaration apart without saying anything.
 */
export const BLANKS: string = ' \t\r\n';

/**
 The characters that open a level of a declaration.
 */
export const OPENING: string = '([{';

/**
 The characters that close one.
 */
export const CLOSING: string = ')]}';

/**
 The characters a word may start with.
 */
export const WORD_STARTS: string = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_';

/**
 The characters a word may hold.
 */
export const WORD_CHARACTERS: string = `${WORD_STARTS}0123456789`;

/**
 The characters the folder of an address may hold.
 */
const FOLDER_CHARACTERS = `${WORD_CHARACTERS}.-/`;

/**
 The characters the target name of an address may hold.
 */
const TARGET_CHARACTERS = `${WORD_CHARACTERS}.-`;

/**
 How many quotes open and close a string of many lines.
 */
export const LONG_QUOTES: number = 3;

//endregion The characters the reader tells apart

//region Walking the text

/**
 Where a run of the characters of one set ends.

 @param text - the text

 @param at - where the run starts

 @param set - the characters that belong to it

 @returns the place of the first character that does not

 @example
 ```ts
 endOfRun({ text: 'name=', at: 0, set: WORD_CHARACTERS }); // 4
 ```
 */
export function endOfRun({
  text,
  at,
  set,
}: {
  readonly text: string;
  readonly at: number;
  readonly set: string;
},): number {
  /**
   How far the run has been followed.
   */
  const walk = { at, };
  while ((walk.at < text.length) && set.includes(text.charAt(walk.at,),)) walk.at += 1;
  return walk.at;
}

/**
 Where the line holding one place ends.

 @param text - the text

 @param at - a place in the line

 @returns the place of the line break, or the text's end

 @example
 ```ts
 endOfLine({ text: '# a\nb', at: 0 }); // 3
 ```
 */
export function endOfLine({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Where the next line break stands.
   */
  const found = text.indexOf(
    '\n',
    at,
  );
  return found === (-1) ? text.length : found;
}

/**
 The line a place stands on.

 @param text - the text

 @param at - a place in the text

 @returns the line's number, from one

 @example
 ```ts
 lineOf({ text: 'a\nb', at: 2 }); // 2
 ```
 */
export function lineOf({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   How many line breaks stand before the place.
   */
  const walk = {
    at: 0,
    line: 1,
  };
  while (walk.at < at) {
    if (text.charAt(walk.at,) === '\n') walk.line += 1;
    walk.at += 1;
  }
  return walk.line;
}

/**
 The word that starts at one place, or the one character there that is no word.

 @param text - the text

 @param at - a place in the text

 @returns the word, the character, or an empty string at the text's end

 @example
 ```ts
 wordAt({ text: 'for x', at: 0 }); // 'for'
 ```
 */
export function wordAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): string {
  if (at >= text.length) return '';
  /**
   The character at the place.
   */
  const character = text.charAt(at,);
  if (!WORD_STARTS.includes(character,)) return character;
  return text.slice(
    at,
    endOfRun({
      text,
      at,
      set: WORD_CHARACTERS,
    },),
  );
}

/**
 One string of the file.
 */
export type ReadString = {
  /**
   What stands between its quotes, escapes as written.
   */
  readonly inner: string;
  /**
   The place after its closing quote.
   */
  readonly end: number;
};

/**
 The string that opens at one place.

 @param text - the text

 @param at - where its opening quote stands

 @returns the string, or where it stopped for one that never closes

 @example
 ```ts
 stringAt({ text: '"a"', at: 0 }); // { present: true, value: { inner: 'a', end: 3 } }
 ```
 */
export function stringAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): ReadResult<ReadString> {
  /**
   The quote that opened it.
   */
  const quote = text.charAt(at,);
  /**
   Whether it may run over many lines.
   */
  const long = text.startsWith(
    quote.repeat(LONG_QUOTES,),
    at,
  );
  /**
   What closes it.
   */
  const closing = long ? quote.repeat(LONG_QUOTES,) : quote;
  /**
   How far the string has been followed.
   */
  const walk = { at: at + closing.length, };
  while (walk.at < text.length) {
    /**
     The character being read.
     */
    const character = text.charAt(walk.at,);
    if (character === '\\') {
      walk.at += 2;
      continue;
    }
    if (text.startsWith(
      closing,
      walk.at,
    )) return shown({
      inner: text.slice(
        at + closing.length,
        walk.at,
      ),
      end: walk.at + closing.length,
    },);
    if ((!long) && (character === '\n')) return stoppedAt(at,);
    walk.at += 1;
  }
  return stoppedAt(at,);
}

/**
 Every address written with a folder, as `//package/a/b:build` or `//:node`, anywhere in a text.

 @param text - the text

 @returns each address once

 @example
 ```ts
 folderAddressesIn('pants run //:chromapm.install'); // ['//:chromapm.install']
 ```
 */
export function folderAddressesIn(text: string,): readonly string[] {
  /**
   The addresses found so far.
   */
  const found = new Set<string>();
  /**
   Where the search goes on.
   */
  const walk = { at: text.indexOf('//',), };
  while (walk.at >= 0) {
    /**
     Where the folder ends.
     */
    const folderEnd = endOfRun({
      text,
      at: walk.at + '//'.length,
      set: FOLDER_CHARACTERS,
    },);
    /**
     Where the target's name ends, when a colon opens one.
     */
    const nameEnd = text.charAt(folderEnd,) === ':'
      ? endOfRun({
        text,
        at: folderEnd + 1,
        set: TARGET_CHARACTERS,
      },)
      : folderEnd;
    if (nameEnd > (folderEnd + 1)) found.add(text.slice(
      walk.at,
      nameEnd,
    ),);
    walk.at = text.indexOf(
      '//',
      walk.at + '//'.length,
    );
  }
  return [...found,];
}

//endregion Walking the text
