/**
 The declarations of a `BUILD` file, read as Python reads them as far as telling one declaration from the next, and its
 strings from its comments, needs.

 The root `BUILD` holds scripts in strings of many lines, so a reader that starts a target at every call that stands at
 the start of a line would cut a target where its script calls a function, and a change after the cut would be seen by no
 one. This reader follows strings, comments and brackets, and reads top-level assignments so a declaration that names a
 variable carries its value. A file it cannot follow answers nothing, with the line and word where it stopped, which its
 caller must treat as a change to everything.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  BLANKS,
  CLOSING,
  OPENING,
  WORD_CHARACTERS,
  WORD_STARTS,
  endOfLine,
  endOfRun,
  folderAddressesIn as addressesIn,
  lineOf,
  shown,
  stoppedAt,
  stringAt,
  wordAt,
  type ReadResult,
} from './ci-push-checks-build-file-text.ts';
import {
  assignmentAt,
} from './ci-push-checks-build-file-variables.ts';
import {
  RESERVED_WORDS,
  type BuildVariable,
} from './ci-push-checks-build-file-value-syntax.ts';

export {
  folderAddressesIn,
} from './ci-push-checks-build-file-text.ts';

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
   Its words, marks and strings with one space between every two, without comments and without the comma that may close a
   list or the call, so that two declarations that differ only in their layout or their comments read the same.
   */
  readonly text: string;
  /**
   Every address it names: `:name`, `//folder:name`, and the target of the environment it runs in.
   */
  readonly references: readonly string[];
};

/**
 What reading one `BUILD` file answered: its declarations, or the line and word where the reader stopped.
 */
export type BuildDeclarationsRead =
  | {
    readonly present: true;
    /**
     The declarations the file holds.
     */
    readonly value: readonly BuildDeclaration[];
  }
    | {
      readonly present: false;
      /**
       The line the reader stopped on, from one.
       */
      readonly line: number;
      /**
       The word or character it stopped on, or an empty string at the text's end.
       */
      readonly word: string;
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

 @param variables - the names already assigned

 @returns the declaration, or where its reading stopped

 @example
 ```ts
 declarationAt({ text: 'files(name="a")', at: 0, variables: new Map() });
 ```
 */
function declarationAt({
  text,
  at,
  variables,
}: {
  readonly text: string;
  readonly at: number;
  readonly variables: ReadonlyMap<string, BuildVariable>;
},): ReadResult<ReadDeclaration> {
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
  if (text.charAt(opened,) !== '(') return stoppedAt(at,);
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
   The addresses it names by a string of its own or a variable's.
   */
  const local: string[] = [];
  /**
   The arguments the reader keeps.
   */
  const kept = new Map<string, string>();
  /**
   Where the reader stands, how many levels are open and the argument whose value comes next.
   */
  const walk = {
    at: opened + 1,
    depth: 1,
    argument: '',
  };
  while (walk.depth > 0) {
    if (walk.at >= text.length) return stoppedAt(walk.at,);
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
    if ((character === '"') || (character === '\'')) {
      /**
       The string that opens here.
       */
      const read = stringAt({
        text,
        at: walk.at,
      },);
      if (!read.present) return stoppedAt(read.at,);
      pieces.push(text.slice(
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
      /**
       Where the next non-blank character stands.
       */
      const after = endOfRun({
        text,
        at: end,
        set: BLANKS,
      },);
      /**
       Whether the word is an argument's own name.
       */
      const named = (text.charAt(after,) === '=') && (text.charAt(after + '='.length,) !== '=');
      /**
       The variable it names, when it names one and is no argument's name.
       */
      const variable = named ? undefined : variables.get(word,);
      if (variable !== undefined) {
        pieces.push(...variable.pieces,);
        local.push(...variable.references,);
        if (walk.argument !== '') {
          if (variable.stringValue !== undefined) kept.set(
            walk.argument,
            variable.stringValue,
          );
          walk.argument = '';
        }
      } else {
        pieces.push(word,);
        walk.argument = (walk.depth === 1) && ((word === 'name') || (word === 'environment')) ? word : '';
      }
      walk.at = end;
      continue;
    }
    if (OPENING.includes(character,)) walk.depth += 1;
    else if (CLOSING.includes(character,)) walk.depth -= 1;
    if (character !== '=') walk.argument = '';
    // A comma before the end of a list, or of the call, says nothing. Before the end of an inner round bracket it makes a
    // tuple of one, so there it stays.
    if (((character === ']')
      || (character === '}')
      || ((character === ')') && (walk.depth === 0)))
      && (pieces.at(-1,) === ',')) pieces.pop();
    pieces.push(character,);
    walk.at += 1;
  }
  /**
   The declaration's text.
   */
  const own = pieces.join(' ',);
  /**
   The environment it names, which `pants.toml` spells as a target of the root.
   */
  const environment = kept.get('environment',);
  return shown({
    declaration: {
      kind,
      name: kept.get('name',) ?? '',
      text: own,
      references: [
        ...new Set([
          ...addressesIn(own,),
          ...local,
          ...(environment === undefined ? [] : [`//:${environment}`,]),
        ],),
      ],
    },
    end: walk.at,
  },);
}

/**
 Why a `BUILD` file could not be followed, with the line and word where the reader stopped.

 @param text - the file's text

 @param at - where the reader stopped

 @returns the absent answer

 @example
 ```ts
 failureAt({ text: 'for x in y', at: 0 });
 ```
 */
function failureAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): BuildDeclarationsRead {
  return {
    present: false,
    line: lineOf({
      text,
      at,
    },),
    word: wordAt({
      text,
      at,
    },),
  };
}

/**
 Each file text already read, so repeated reads of one `BUILD` file parse it once.
 */
const READS_BY_TEXT = new Map<string, BuildDeclarationsRead>();

/**
 Every top-level call of one `BUILD` file, in its order.

 @param text - the file's text

 @returns the declarations, or the line and word where the reader stopped

 @example
 ```ts
 buildDeclarationsOf('files(name="sources", sources=["**"])\n');
 ```
 */
export function buildDeclarationsOf(text: string,): BuildDeclarationsRead {
  /**
   What this text held when it was read before.
   */
  const cached = READS_BY_TEXT.get(text,);
  if (cached !== undefined) return cached;
  /**
   What this text holds, read now.
   */
  const read = readBuildDeclarationsOf(text,);
  READS_BY_TEXT.set(
    text,
    read,
  );
  return read;
}

/**
 Reads every top-level call of one `BUILD` file, without the cache.

 @param text - the file's text

 @returns the declarations, or the line and word where the reader stopped
 */
function readBuildDeclarationsOf(text: string,): BuildDeclarationsRead {
  /**
   The declarations read so far.
   */
  const declarations: BuildDeclaration[] = [];
  /**
   The names assigned at the top level so far.
   */
  const variables = new Map<string, BuildVariable>();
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
    if (!WORD_STARTS.includes(character,)) return failureAt({
      text,
      at: walk.at,
    },);
    /**
     Where the first word ends.
     */
    const wordEnd = endOfRun({
      text,
      at: walk.at,
      set: WORD_CHARACTERS,
    },);
    /**
     The first word.
     */
    const word = text.slice(
      walk.at,
      wordEnd,
    );
    if (RESERVED_WORDS.includes(word,)) return failureAt({
      text,
      at: walk.at,
    },);
    /**
     Where the next non-blank character stands.
     */
    const after = endOfRun({
      text,
      at: wordEnd,
      set: BLANKS,
    },);
    if (text.charAt(after,) === '(') {
      /**
       The call that starts here.
       */
      const read = declarationAt({
        text,
        at: walk.at,
        variables,
      },);
      if (!read.present) return failureAt({
        text,
        at: read.at,
      },);
      declarations.push(read.value
        .declaration,);
      walk.at = read.value
        .end;
      continue;
    }
    if ((text.charAt(after,) === '=') && (text.charAt(after + '='.length,) !== '=')) {
      /**
       The assignment that starts here.
       */
      const read = assignmentAt({
        text,
        at: walk.at,
        wordEnd,
        variables,
      },);
      if (!read.present) return failureAt({
        text,
        at: read.at,
      },);
      variables.set(
        word,
        read.value
          .variable,
      );
      walk.at = read.value
        .end;
      continue;
    }
    return failureAt({
      text,
      at: walk.at,
    },);
  }
  return {
    present: true,
    value: declarations,
  };
}

//endregion Reading the declarations
