/**
 The syntax a value of a top-level `BUILD` assignment is read with: its reserved words, numbers, bracketed lists and
 dictionaries, and where each piece ends.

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
  shown,
  stoppedAt,
  stringAt,
  type ReadResult,
} from './ci-push-checks-build-file-text.ts';

//region Constants

/**
 The words that mark a statement or a comprehension rather than a value.
 */
export const RESERVED_WORDS: readonly string[] = [
  'and',
  'as',
  'assert',
  'async',
  'await',
  'class',
  'def',
  'del',
  'elif',
  'else',
  'except',
  'finally',
  'for',
  'from',
  'global',
  'if',
  'import',
  'in',
  'is',
  'lambda',
  'nonlocal',
  'not',
  'or',
  'pass',
  'raise',
  'return',
  'try',
  'while',
  'with',
  'yield',
];

/**
 The characters a number is written with.
 */
const NUMBER_CHARACTERS = '0123456789._';

//endregion Constants

//region What an assignment holds

/**
 One name's value, as declarations that use the name read it.
 */
export type BuildVariable = {
  /**
   Its words, marks and strings with one space between every two, as a declaration's text is written.
   */
  readonly pieces: readonly string[];
  /**
   Every `:name` address a string of its value writes.
   */
  readonly references: readonly string[];
  /**
   Its text when the value is a string or strings joined by `+`, else nothing.
   */
  readonly stringValue?: string;
};

//endregion What an assignment holds

//region Reading one value

/**
 Whether a character is a digit.

 @param character - one character

 @returns whether it is a digit

 @example
 ```ts
 isDigit('7'); // true
 ```
 */
export function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Where a number that starts at one place ends.

 @param text - the text

 @param at - where its first character stands

 @returns the place after its last number character

 @example
 ```ts
 endOfNumber({ text: '12,', at: 0 }); // 2
 ```
 */
export function endOfNumber({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  return endOfRun({
    text,
    at,
    set: NUMBER_CHARACTERS,
  },);
}

/**
 Where the next piece of a value starts, past blanks and comments.

 @param text - the text

 @param at - where the search starts

 @returns where the next piece stands

 @example
 ```ts
 skipTrivia({ text: ' # c\n+', at: 0 }); // 5
 ```
 */
export function skipTrivia({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   How far the search has gone.
   */
  const walk = { at, };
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
    break;
  }
  return walk.at;
}

/**
 Whether a word stands before an assignment mark or an argument's own name.

 @param text - the text

 @param wordEnd - where the word ends

 @returns whether an `=` follows, alone

 @example
 ```ts
 isNamed({ text: 'args=', wordEnd: 4 }); // true
 ```
 */
function isNamed({
  text,
  wordEnd,
}: {
  readonly text: string;
  readonly wordEnd: number;
},): boolean {
  /**
   Where the next mark or word stands.
   */
  const after = endOfRun({
    text,
    at: wordEnd,
    set: BLANKS,
  },);
  return (text.charAt(after,) === '=') && (text.charAt(after + '='.length,) !== '=');
}

/**
 A bracketed value and where it ends.
 */
type BracketRead = {
  /**
   Its words, marks and strings.
   */
  readonly pieces: readonly string[];
  /**
   Every `:name` address its strings write.
   */
  readonly references: readonly string[];
  /**
   Where it ends.
   */
  readonly end: number;
};

/**
 One bracketed list or dictionary that opens at one place.

 @param text - the text

 @param at - where its opening bracket stands

 @param variables - the names already assigned

 @returns the value, or where its reading stopped

 @example
 ```ts
 bracketAt({ text: '["a"]', at: 0, variables: new Map() });
 ```
 */
export function bracketAt({
  text,
  at,
  variables,
}: {
  readonly text: string;
  readonly at: number;
  readonly variables: ReadonlyMap<string, BuildVariable>;
},): ReadResult<BracketRead> {
  /**
   The pieces of its text.
   */
  const pieces: string[] = [text.charAt(at,),];
  /**
   The `:name` addresses its strings write.
   */
  const references: string[] = [];
  /**
   How many brackets are open and where the reader stands.
   */
  const walk = {
    at: at + 1,
    depth: 1,
  };
  while (walk.depth > 0) {
    if (walk.at >= text.length) return stoppedAt(at,);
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
      if (read.value
        .inner
        .startsWith(':',)) references.push(read.value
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
       The variable it names, when it is one.
       */
      const variable = isNamed({
        text,
        wordEnd: end,
      },)
        ? undefined
        : variables.get(word,);
      if (variable !== undefined) {
        pieces.push(...variable.pieces,);
        references.push(...variable.references,);
      } else if (RESERVED_WORDS.includes(word,)) return stoppedAt(walk.at,);
      else pieces.push(word,);
      walk.at = end;
      continue;
    }
    if (isDigit(character,)
      || ((character === '-') && isDigit(text.charAt(walk.at + 1,),))) {
      /**
       Where the number ends.
       */
      const end = endOfNumber({
        text,
        at: walk.at + (character === '-' ? 1 : 0),
      },);
      pieces.push(text.slice(
        walk.at,
        end,
      ),);
      walk.at = end;
      continue;
    }
    if (OPENING.includes(character,)) walk.depth += 1;
    else if (CLOSING.includes(character,)) walk.depth -= 1;
    if (((character === ']') || (character === '}')) && (pieces.at(-1,) === ',')) pieces.pop();
    pieces.push(character,);
    walk.at += 1;
  }
  return shown({
    pieces,
    references,
    end: walk.at,
  },);
}

//endregion Reading one value
