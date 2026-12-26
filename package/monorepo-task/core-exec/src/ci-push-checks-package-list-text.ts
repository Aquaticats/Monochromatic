/**
 The text walk of a list module: strings, comments, brackets and the literal values between them.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The characters the walker tells apart

/**
 The characters that open a string.
 */
const QUOTE_CHARACTERS = '\'"`';

/**
 The characters that open and close a group in a declaration.
 */
const OPENING_CHARACTERS = '([{';

/**
 The characters that close one.
 */
const CLOSING_CHARACTERS = ')]}';

//endregion The characters the walker tells apart

//region Walking text

/**
 A character's quote when it opens a string, or an empty string.

 @param character - one character

 @returns the quote character, or an empty string outside strings

 @example
 ```ts
 quoteOf("'"); // "'"
 ```
 */
export function quoteOf(character: string,): string {
  return QUOTE_CHARACTERS.includes(character,) ? character : '';
}

/**
 One text without its line and block comments, keeping strings whole.

 @param text - the text

 @returns the text without comments

 @example
 ```ts
 withoutComments("const a = 'http://x'; // note"); // "const a = 'http://x'; "
 ```
 */
export function withoutComments(text: string,): string {
  /**
   The text read so far.
   */
  const out: string[] = [];
  /**
   The walk's place, quote and escape state.
   */
  const state = {
    at: 0,
    quote: '',
    escaped: false,
  };
  while (state.at < text.length) {
    /**
     The character here.
     */
    const character = text.charAt(state.at,);
    /**
     The character after it.
     */
    const next = text.charAt(state.at + 1,);
    if (state.quote === '') {
      if ((character === '/') && (next === '/')) {
        state.at += 2;
        while ((state.at < text.length) && (text.charAt(state.at,) !== '\n')) state.at += 1;
        continue;
      }
      if ((character === '/') && (next === '*')) {
        state.at += 2;
        while ((state.at < text.length)
          && (!((text.charAt(state.at,) === '*') && (text.charAt(state.at + 1,) === '/')))) {
          if (text.charAt(state.at,) === '\n') out.push('\n',);
          state.at += 1;
        }
        state.at += 2;
        continue;
      }
      /**
       The quote this character opens, if any.
       */
      const opened = quoteOf(character,);
      if (opened !== '') state.quote = opened;
      out.push(character,);
      state.at += 1;
      continue;
    }
    out.push(character,);
    if (state.escaped) state.escaped = false;
    else if (character === '\\') state.escaped = true;
    else if (character === state.quote) state.quote = '';
    state.at += 1;
  }
  return out.join('',);
}

/**
 Collapse whitespace to one space and trim.

 @param text - the text

 @returns the text without extra whitespace

 @example
 ```ts
 collapsed('  a \n b  '); // 'a b'
 ```
 */
export function collapsed(text: string,): string {
  /**
   The characters read so far.
   */
  const characters: string[] = [];
  /**
   Whether a run of spaces waits for the next character.
   */
  const state = { spacesWaiting: false, };
  for (const character of text) {
    /**
     Whether this character is whitespace.
     */
    const isSpace = (character === ' ')
      || (character === '\t')
      || (character === '\n')
      || (character === '\r');
    if (isSpace) {
      if (characters.length > 0) state.spacesWaiting = true;
      continue;
    }
    if (state.spacesWaiting) {
      characters.push(' ',);
      state.spacesWaiting = false;
    }
    characters.push(character,);
  }
  return characters.join('',);
}

//endregion Walking text

//region Following brackets and literals

/**
 Where the bracket that opens at one place closes.

 @param text - the text

 @param openAt - the opening bracket's place

 @returns the closing bracket's place, or -1 when the text is malformed

 @example
 ```ts
 matchingCloseAt({ text: '[a]', openAt: 0 }); // 2
 ```
 */
export function matchingCloseAt({
  text,
  openAt,
}: {
  readonly text: string;
  readonly openAt: number;
},): number {
  /**
   The opening bracket.
   */
  const open = text.charAt(openAt,);
  /**
   The closing bracket that answers it, or an empty string.
   */
  const close = (open === '[') ? ']' : ((open === '{') ? '}' : '');
  if (close === '') return -1;
  /**
   The walk's place, depth, quote and escape state.
   */
  const state = {
    at: openAt + 1,
    depth: 1,
    quote: '',
    escaped: false,
  };
  while (state.at < text.length) {
    /**
     The character here.
     */
    const character = text.charAt(state.at,);
    if (state.quote !== '') {
      if (state.escaped) state.escaped = false;
      else if (character === '\\') state.escaped = true;
      else if (character === state.quote) state.quote = '';
      state.at += 1;
      continue;
    }
    /**
     The quote this character opens, if any.
     */
    const opened = quoteOf(character,);
    if (opened !== '') state.quote = opened;
    else if (character === open) state.depth += 1;
    else if (character === close) {
      state.depth -= 1;
      if (state.depth === 0) return state.at;
    }
    state.at += 1;
  }
  return -1;
}

/**
 One text split at its top-level commas, with strings and groups whole.

 @param text - the text inside a group

 @returns each part, or nothing when its brackets or strings do not close

 @example
 ```ts
 topLevelPartsOf("a: [1, 2], b: 'x,y'"); // ["a: [1, 2]", "b: 'x,y'"]
 ```
 */
export function topLevelPartsOf(text: string,): Absence<readonly string[]> {
  /**
   The parts read so far.
   */
  const parts: string[] = [];
  /**
   The walk's place, group depths, quote and escape state.
   */
  const state = {
    at: 0,
    start: 0,
    open: 0,
    quote: '',
    escaped: false,
  };
  while (state.at < text.length) {
    /**
     The character here.
     */
    const character = text.charAt(state.at,);
    if (state.quote !== '') {
      if (state.escaped) state.escaped = false;
      else if (character === '\\') state.escaped = true;
      else if (character === state.quote) state.quote = '';
      state.at += 1;
      continue;
    }
    /**
     The quote this character opens, if any.
     */
    const opened = quoteOf(character,);
    if (opened !== '') state.quote = opened;
    else if (OPENING_CHARACTERS.includes(character,)) state.open += 1;
    else if (CLOSING_CHARACTERS.includes(character,)) {
      state.open -= 1;
      if (state.open < 0) return NOTHING_FOUND;
    }
    else if ((character === ',') && (state.open === 0)) {
      parts.push(text.slice(
        state.start,
        state.at,
      ),);
      state.start = state.at + 1;
    }
    state.at += 1;
  }
  if ((state.open !== 0) || (state.quote !== '')) return NOTHING_FOUND;
  parts.push(text.slice(state.start,),);
  return present(parts.map(function trimmed(part: string,): string {
    return part.trim();
  },)
    .filter(function holdsText(part: string,): boolean {
      return part !== '';
    },),);
}

/**
 Where the top-level colon of one property stands.

 @param text - one property's text

 @returns the colon's place, or -1 when it has none

 @example
 ```ts
 topLevelColonOf("folder: 'package/a/core'"); // 6
 ```
 */
export function topLevelColonOf(text: string,): number {
  /**
   The walk's place, group depth, quote and escape state.
   */
  const state = {
    at: 0,
    open: 0,
    quote: '',
    escaped: false,
  };
  while (state.at < text.length) {
    /**
     The character here.
     */
    const character = text.charAt(state.at,);
    if (state.quote !== '') {
      if (state.escaped) state.escaped = false;
      else if (character === '\\') state.escaped = true;
      else if (character === state.quote) state.quote = '';
      state.at += 1;
      continue;
    }
    /**
     The quote this character opens, if any.
     */
    const opened = quoteOf(character,);
    if (opened !== '') state.quote = opened;
    else if (OPENING_CHARACTERS.includes(character,)) state.open += 1;
    else if (CLOSING_CHARACTERS.includes(character,)) state.open -= 1;
    else if ((character === ':') && (state.open === 0)) return state.at;
    state.at += 1;
  }
  return -1;
}

/**
 One quoted string literal value, without its quotes.

 @param text - the value's text

 @returns its value, or nothing when the text is not one string literal

 @example
 ```ts
 stringLiteralOf("'package/a/core'"); // 'package/a/core'
 ```
 */
export function stringLiteralOf(text: string,): Absence<string> {
  /**
   The value without its surrounding spaces.
   */
  const trimmed = text.trim();
  /**
   The quote that opens it.
   */
  const quote = trimmed.charAt(0,);
  if (quoteOf(quote,) === '') return NOTHING_FOUND;
  /**
   The characters of the value read so far.
   */
  const characters: string[] = [];
  /**
   Whether the previous character escaped this one, and the walk's place.
   */
  const state = {
    escaped: false,
    at: 1,
  };
  while (state.at < trimmed.length) {
    /**
     The character here.
     */
    const character = trimmed.charAt(state.at,);
    if (state.escaped) {
      characters.push(character,);
      state.escaped = false;
    }
    else if (character === '\\') state.escaped = true;
    else if (character === quote) {
      /**
       What follows the closing quote.
       */
      const after = trimmed.slice(state.at + 1,);
      if (after.trim() !== '') return NOTHING_FOUND;
      return present(characters.join('',),);
    }
    else characters.push(character,);
    state.at += 1;
  }
  return NOTHING_FOUND;
}

/**
 One array of string literals.

 @param text - the array's text

 @returns each string, or nothing when it is not an array of strings

 @example
 ```ts
 stringArrayOf("['//package/a/b:test']"); // ['//package/a/b:test']
 ```
 */
export function stringArrayOf(text: string,): Absence<readonly string[]> {
  /**
   The array without its surrounding spaces.
   */
  const trimmed = text.trim();
  if ((!trimmed.startsWith('[',)) || (!trimmed.endsWith(']',))) return NOTHING_FOUND;
  /**
   The parts inside it.
   */
  const parts = topLevelPartsOf(trimmed.slice(
    1,
    -1,
  ),);
  if (!parts.present) return NOTHING_FOUND;
  /**
   Each part as a string.
   */
  const values: string[] = [];
  for (const part of parts.value) {
    /**
     The part's string value.
     */
    const value = stringLiteralOf(part,);
    if (!value.present) return NOTHING_FOUND;
    values.push(value.value,);
  }
  return present(values,);
}


//endregion Following brackets and literals
