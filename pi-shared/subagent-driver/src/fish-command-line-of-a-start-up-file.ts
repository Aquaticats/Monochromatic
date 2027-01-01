/**
 The commands of a fish start-up file that export a variable, read one logical line at a time.

 `set -gx`, `set --export`, `set -Ux` and `export NAME=value` are the ways fish exports a variable. This file turns each line
 into the variable it assigns and what reading its value gave; the caller keeps the credential-named ones.

 @module
 */

import { carriesCredentialName, } from './environment-without-credentials.ts';
import type { WrittenValue, } from './shell-assignments-of-a-start-up-file.ts';
import {
  isSimpleVariableName,
  writtenFishValue,
} from './fish-syntax-of-a-start-up-file.ts';
import {
  type FishTokenizedLine,
  tokenizeFishLine,
} from './fish-lines-and-tokens-of-a-start-up-file.ts';

//region Constants

/**
 The short option letters of fish's `set` that change no value this reader arms.
 */
const FISH_SET_HARMLESS_LETTERS: ReadonlySet<string> = new Set([
  'g',
  'U',
  'l',
  'f',
  'a',
  'p',
]);

/**
 The long options of fish's `set` that change no value this reader arms.
 */
const FISH_SET_HARMLESS_LONG_OPTIONS: ReadonlySet<string> = new Set([
  '--global',
  '--universal',
  '--function',
  '--local',
  '--append',
  '--path',
]);

//endregion Constants

//region Reading commands

/**
 One line's assignment of a variable and what reading its value gave.
 */
export type FishLineReading = {
  /**
   The variable's own name.
   */
  readonly variable: string;

  /**
   What reading the right-hand side gave.
   */
  readonly read: WrittenValue;
};

/**
 Reads the options of one fish `set` command from its raw words.

 @param words - the raw words after `set`

 @returns the flags and the index of the variable name

 @example
 ```ts
 const parsed = fishSetFlagsOf({ words: ['--export', 'EXAMPLE_TOKEN', 'a value',], },);
 ```
 */
function fishSetFlagsOf({ words, }: { readonly words: readonly string[] },): {
  readonly exported: boolean;
  readonly ignored: boolean;
  readonly unknown: boolean;
  readonly nameIndex: number;
} {
  /**
   The flags read so far and the place the next option stands at.
   */
  const state = {
    exported: false,
    unexported: false,
    ignored: false,
    unknown: false,
    index: 0,
  };
  while (state.index < words.length) {
    /**
     The current raw word.
     */
    const word = words[state.index] ?? '';
    if (word === '--') {
      state.index += 1;
      break;
    }
    if ((!word.startsWith('-',)) || (word === '-')) {
      break;
    }
    if (word.startsWith('--',)) {
      if (word === '--export') {
        state.exported = true;
      }
      else if (word === '--unexport') {
        state.unexported = true;
      }
      else if ((word === '--erase') || (word === '--query')
        || (word === '--show')) {
        state.ignored = true;
      }
      else if (!FISH_SET_HARMLESS_LONG_OPTIONS.has(word,)) {
        state.unknown = true;
      }
      state.index += 1;
      continue;
    }
    for (const letter of word.slice(1,)) {
      if (letter === 'x') {
        state.exported = true;
      }
      else if (letter === 'u') {
        state.unexported = true;
      }
      else if ((letter === 'e') || (letter === 'q')) {
        state.ignored = true;
      }
      else if (!FISH_SET_HARMLESS_LETTERS.has(letter,)) {
        state.unknown = true;
      }
    }
    state.index += 1;
  }
  return {
    exported: state.exported && (!state.unexported),
    ignored: state.ignored,
    unknown: state.unknown,
    nameIndex: state.index,
  };
}

/**
 Parses the value words of a fish command into one value.

 @param valueWords - the raw words after the variable name or equals sign

 @returns the value fish exports, that fish computes it, or why this reader refuses it

 @example
 ```ts
 const read = fishValueOfWords({ valueWords: ['madeup', 'secret',], },);
 ```
 */
function fishValueOfWords({ valueWords, }: { readonly valueWords: readonly string[] },): WrittenValue {
  if (valueWords.length === 0) {
    return { value: '', };
  }
  /**
   The values of each word.
   */
  const values: string[] = [];
  for (const word of valueWords) {
    /**
     What this word holds.
     */
    const read = writtenFishValue({ written: word, },);
    if ('value' in read) {
      values.push(read.value,);
      continue;
    }
    if ('computed' in read) {
      return { computed: true, };
    }
    return read;
  }
  return { value: values.join(' ',), };
}

/**
 Finds the equals sign of an `export NAME=value` word outside its quotes.

 @param token - the raw word

 @returns the equals sign's index, or one less than zero when the word holds none
 */
function equalsPlaceOutsideQuotes({ token, }: { readonly token: string },): number {
  /**
   The search position and the quote the search is inside, empty outside a quote.
   */
  const state = {
    place: 0,
    quote: '',
  };
  while (state.place < token.length) {
    /**
     The character being read.
     */
    const character = token[state.place] ?? '';
    if (state.quote === '') {
      if ((character === '\'') || (character === '"')) {
        state.quote = character;
        state.place += 1;
        continue;
      }
      if (character === '\\') {
        state.place += 2;
        continue;
      }
      if (character === '=') {
        return state.place;
      }
      state.place += 1;
      continue;
    }
    if (character === '\\') {
      state.place += 2;
      continue;
    }
    if (character === state.quote) {
      state.quote = '';
    }
    state.place += 1;
  }
  return -1;
}

/**
 Reads the assignments of a `set` line that exports a credential-named variable.

 @param tokenized - the tokenized line

 @returns the reading of the one credential variable, or none
 */
function setLineReadings({ tokenized, }: { readonly tokenized: FishTokenizedLine },): readonly FishLineReading[] {
  /**
   The flags and where the variable name stands.
   */
  const parsed = fishSetFlagsOf({ words: tokenized.words
    .slice(1,), },);
  /**
   The raw variable name.
   */
  const rawName = tokenized.words[parsed.nameIndex + 1] ?? '';
  if ((!isSimpleVariableName({ name: rawName, },)) || (!carriesCredentialName({ name: rawName, },))) {
    return [];
  }
  if (parsed.ignored || (!parsed.exported)) {
    return [];
  }
  if (tokenized.refused !== '') {
    return [{
      variable: rawName,
      read: { notUnderstood: tokenized.refused, },
    },];
  }
  if (parsed.unknown) {
    return [{
      variable: rawName,
      read: { notUnderstood: 'the line holds a set option this reader does not know', },
    },];
  }
  return [{
    variable: rawName,
    read: fishValueOfWords({ valueWords: tokenized.words
      .slice(parsed.nameIndex + 2,), },),
  },];
}

/**
 Reads the assignments of an `export` line, which may name several variables.

 @param tokenized - the tokenized line

 @returns each credential-named variable and what reading its value gave
 */
function exportLineReadings({ tokenized, }: { readonly tokenized: FishTokenizedLine },): readonly FishLineReading[] {
  /**
   The readings so far and the place the next token stands at.
   */
  const state = {
    readings: [] as FishLineReading[],
    index: 1,
    ignored: false,
  };
  while (state.index
    < tokenized.words
      .length) {
    /**
     The current raw word.
     */
    const token = tokenized.words[state.index] ?? '';
    if (token === '--') {
      state.index += 1;
      break;
    }
    if ((!token.startsWith('-',)) || (token === '-')) {
      break;
    }
    if ((token === '-n') || (token === '--unexport')
      || (token === '-p')
      || (token === '--show')) {
      state.ignored = true;
    }
    state.index += 1;
  }
  if (state.ignored) {
    return [];
  }
  for (; state.index
    < tokenized.words
      .length; state.index += 1) {
    /**
     The current raw word.
     */
    const token = tokenized.words[state.index] ?? '';
    /**
     Where the equals sign stands in the raw word.
     */
    const equals = equalsPlaceOutsideQuotes({ token, },);
    if (equals < 1) {
      continue;
    }
    /**
     The variable name before the equals sign.
     */
    const variable = token.slice(
      0,
      equals,
    );
    if ((!isSimpleVariableName({ name: variable, },)) || (!carriesCredentialName({ name: variable, },))) {
      continue;
    }
    /**
     The raw value after the equals sign.
     */
    const written = token.slice(equals + 1,);
    state.readings
      .push({
        variable,
        read: (tokenized.refused !== '')
          ? { notUnderstood: tokenized.refused, }
          : writtenFishValue({ written, },),
      },);
  }
  return state.readings;
}

/**
 Reads every variable assignment one fish line makes, so the caller can keep the credential-named ones.

 @param line - one logical line

 @returns each variable assigned with what reading its value gave

 @example
 ```ts
 const readings = fishLineReadings({ line: 'set -gx EXAMPLE_TOKEN "a value"', },);
 ```
 */
export function fishLineReadings({ line, }: { readonly line: string },): readonly FishLineReading[] {
  /**
   The tokenized line.
   */
  const tokenized = tokenizeFishLine({ line, },);
  /**
   The first raw word, which names the command.
   */
  const [command = '',] = tokenized.words;
  if (command === 'set') {
    return setLineReadings({ tokenized, },);
  }
  if (command === 'export') {
    return exportLineReadings({ tokenized, },);
  }
  return [];
}

//endregion Reading commands
