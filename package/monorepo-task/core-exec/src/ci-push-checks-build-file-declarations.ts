/**
 The declarations of a `BUILD` file, read as Python reads them as far as telling one declaration from the next, and its
 strings from its comments, needs.

 The root `BUILD` holds scripts in strings of many lines, so a reader that starts a target at every call that stands at
 the start of a line would cut a target where its script calls a function, and a change after the cut would be seen by no
 one. This reader follows strings, comments and brackets, and answers nothing for a file it cannot follow, which its
 caller must treat as a change to everything.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The characters the reader tells apart

/**
 The characters that hold two pieces of a declaration apart without saying anything.
 */
const BLANKS = ' \t\r\n';

/**
 The characters that open a level of a declaration.
 */
const OPENING = '([{';

/**
 The characters that close one.
 */
const CLOSING = ')]}';

/**
 The characters a word may start with.
 */
const WORD_STARTS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_';

/**
 The characters a word may hold.
 */
const WORD_CHARACTERS = `${WORD_STARTS}0123456789`;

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
const LONG_QUOTES = 3;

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
function endOfRun({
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
function endOfLine({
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
 One string of the file.
 */
type ReadString = {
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

 @returns the string, or nothing for one that never closes

 @example
 ```ts
 stringAt({ text: '"a"', at: 0 }); // { inner: 'a', end: 3 }
 ```
 */
function stringAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): Absence<ReadString> {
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
    )) return present({
      inner: text.slice(
        at + closing.length,
        walk.at,
      ),
      end: walk.at + closing.length,
    },);
    if ((!long) && (character === '\n')) return NOTHING_FOUND;
    walk.at += 1;
  }
  return NOTHING_FOUND;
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

//region Reading the declarations

/**
 One top-level call of a `BUILD` file.
 */
export type BuildDeclaration = {
  /**
   The word the call starts with, as `adhoc_tool` or `files`.
   */
  readonly kind: string;
  /**
   Its `name` argument, or an empty string.
   */
  readonly name: string;
  /**
   Its text without comments, each run of blanks between two pieces as one space, so that two declarations that differ
   only in their layout or their comments read the same.
   */
  readonly text: string;
  /**
   Every address it names: `:name`, `//folder:name`, and the target of the environment it runs in.
   */
  readonly references: readonly string[];
};

/**
 One declaration and where it ends.
 */
type ReadDeclaration = {
  /**
   The declaration.
   */
  readonly declaration: BuildDeclaration;
  /**
   The place after its closing bracket.
   */
  readonly end: number;
};

/**
 The declaration that starts at one place.

 @param text - the file's text

 @param at - where its first word stands

 @returns the declaration, or nothing for a text that is no call the reader can follow to its end

 @example
 ```ts
 declarationAt({ text: 'files(name="a")', at: 0 });
 ```
 */
function declarationAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): Absence<ReadDeclaration> {
  /**
   Where the called word ends.
   */
  const wordEnd = endOfRun({
    text,
    at,
    set: WORD_CHARACTERS,
  },);
  /**
   Where its bracket must stand.
   */
  const opened = endOfRun({
    text,
    at: wordEnd,
    set: BLANKS,
  },);
  if (text.charAt(opened,) !== '(') return NOTHING_FOUND;
  /**
   The called word.
   */
  const kind = text.slice(
    at,
    wordEnd,
  );
  /**
   The pieces of the declaration's text, one for each word, mark and string.
   */
  const pieces: string[] = [
    kind,
    '(',
  ];
  /**
   The addresses it names by a string of its own.
   */
  const local: string[] = [];
  /**
   The arguments the reader keeps.
   */
  const kept = new Map<string, string>();
  /**
   Where the reader stands, how many levels are open, the argument whose value comes next, and whether blanks or a
   comment came after the last piece.
   */
  const walk = {
    at: opened + 1,
    depth: 1,
    argument: '',
    parted: false,
  };
  /**
   Adds one piece, apart from the one before it when something parted them.

   @param piece - the word, mark or string

   @example
   ```ts
   add('name');
   ```
   */
  function add(piece: string,): void {
    if (walk.parted) pieces.push(' ',);
    pieces.push(piece,);
    walk.parted = false;
  }
  while (walk.depth > 0) {
    if (walk.at >= text.length) return NOTHING_FOUND;
    /**
     The character being read.
     */
    const character = text.charAt(walk.at,);
    if (BLANKS.includes(character,)) {
      walk.parted = true;
      walk.at += 1;
      continue;
    }
    if (character === '#') {
      walk.parted = true;
      walk.at = endOfLine({
        text,
        at: walk.at,
      },);
      continue;
    }
    if ((character === '"') || (character === '\'')) {
      /**
       The string that opens here.
       */
      const read = stringAt({
        text,
        at: walk.at,
      },);
      if (!read.present) return NOTHING_FOUND;
      add(text.slice(
        walk.at,
        read.value
          .end,
      ),);
      if (walk.argument !== '') kept.set(
        walk.argument,
        read.value
          .inner,
      );
      walk.argument = '';
      if (read.value
        .inner
        .startsWith(':',)) local.push(read.value
          .inner,);
      walk.at = read.value
        .end;
      continue;
    }
    if (WORD_STARTS.includes(character,)) {
      /**
       Where this word ends.
       */
      const end = endOfRun({
        text,
        at: walk.at,
        set: WORD_CHARACTERS,
      },);
      /**
       The word.
       */
      const word = text.slice(
        walk.at,
        end,
      );
      add(word,);
      walk.argument = (walk.depth === 1) && ((word === 'name') || (word === 'environment')) ? word : '';
      walk.at = end;
      continue;
    }
    if (OPENING.includes(character,)) walk.depth += 1;
    else if (CLOSING.includes(character,)) walk.depth -= 1;
    if (character !== '=') walk.argument = '';
    add(character,);
    walk.at += 1;
  }
  /**
   The declaration's text.
   */
  const own = pieces.join('',);
  /**
   The environment it names, which `pants.toml` spells as a target of the root.
   */
  const environment = kept.get('environment',);
  return present({
    declaration: {
      kind,
      name: kept.get('name',) ?? '',
      text: own,
      references: [
        ...new Set([
          ...folderAddressesIn(own,),
          ...local,
          ...(environment === undefined ? [] : [`//:${environment}`,]),
        ],),
      ],
    },
    end: walk.at,
  },);
}

/**
 Every top-level call of one `BUILD` file, in its order.

 @param text - the file's text

 @returns the declarations, or nothing for a file that holds anything else or that the reader cannot follow

 @example
 ```ts
 buildDeclarationsOf('files(name="sources", sources=["**"])\n');
 ```
 */
export function buildDeclarationsOf(text: string,): Absence<readonly BuildDeclaration[]> {
  /**
   The declarations read so far.
   */
  const declarations: BuildDeclaration[] = [];
  /**
   Where the reader stands.
   */
  const walk = { at: 0, };
  while (walk.at < text.length) {
    /**
     The character being read.
     */
    const character = text.charAt(walk.at,);
    if (BLANKS.includes(character,)) {
      walk.at += 1;
      continue;
    }
    if (character === '#') {
      walk.at = endOfLine({
        text,
        at: walk.at,
      },);
      continue;
    }
    if (!WORD_STARTS.includes(character,)) return NOTHING_FOUND;
    /**
     The call that starts here.
     */
    const read = declarationAt({
      text,
      at: walk.at,
    },);
    if (!read.present) return NOTHING_FOUND;
    declarations.push(read.value
      .declaration,);
    walk.at = read.value
      .end;
  }
  return present(declarations,);
}

//endregion Reading the declarations
