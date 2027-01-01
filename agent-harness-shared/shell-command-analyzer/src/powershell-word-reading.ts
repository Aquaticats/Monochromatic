/**
 Reads one PowerShell word, including quotes, escapes, variables and subexpressions.
 
 The returned token keeps both the original source spelling and the value after
 quote removal, and records whether a runtime expression computes part of it.
 
 @module
 */

import type { PowerShellWordToken, } from './powershell-token-types.ts';
import { readBalancedPowerShellGroup, } from './powershell-balanced-reading.ts';
import {
  continuesPowerShellQuote,
  isPowerShellDoubleQuote,
  isPowerShellSingleQuote,
} from './powershell-quote-characters.ts';
import { readVariableSource, } from './powershell-variable-reading.ts';

//region Character classes

/**
 Characters that separate words and operators outside quotes.
 */
const WORD_BOUNDARY_CHARACTERS: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '\r',
  '\n',
  ';',
  '|',
  '&',
  '(',
  ')',
  '{',
  '}',
  ',',
  '=',
  '<',
  '>',
],);


//endregion Character classes

//region Word reading

/**
 Reads one double-quoted region as part of a word.
 
 @param source - whole source text
 
 @param state - mutable word assembled so far
 
 @returns whether the region ended, or false when the quote never closed
 
 @example
 ```ts
 readDoubleQuotedIntoWord({ source: '"a$b"', state, quoteOffset: 0 });
 ```
 */

function readDoubleQuotedIntoWord({
  source,
  state,
  quoteOffset,
}: {
  readonly source: string;
  readonly state: {
    index: number;
    value: string;
    literalText: string;
    expands: boolean;
    nestedSources: string[];
  };
  readonly quoteOffset: number;
},): boolean {
  state.index = quoteOffset + 1;
  while (state.index < source.length) {
    /**
     Character at the inspected offset.
     */
    const character = source[state.index];
    if ((character !== undefined) && isPowerShellDoubleQuote(character,)) {
      /**
       Character following the double quote, which escapes it when it is also a double quote.
       */
      const doubled = source[state.index + 1];
      if ((doubled !== undefined)
        && continuesPowerShellQuote({
          quote: character,
          next: doubled,
        },)) {
        state.value += doubled;
        state.literalText += doubled;
        state.index += 2;
        continue;
      }
      state.index += 1;
      return true;
    }
    if (character === '`') {
      /**
       Escaped character, which is literal text.
       */
      const escaped = source[state.index + 1];
      if (escaped === undefined) {
        state.index += 1;
        continue;
      }
      if (escaped === '\n') {
        state.index += 2;
        continue;
      }
      state.value += escaped;
      state.literalText += escaped;
      state.index += 2;
      continue;
    }
    if ((character === '$') && (source[state.index + 1] === '(')) {
      /**
       Balanced subexpression inside the string.
       */
      const subexpression = readBalancedPowerShellGroup({
        source,
        openOffset: state.index + 1,
        openCharacter: '(',
        closeCharacter: ')',
      },);
      if (!subexpression.ok)
        return false;
      state.value += source.slice(
        state.index,
        subexpression.endOffset,
      );
      state.expands = true;
      state.nestedSources
        .push(subexpression.content,);
      state.index = subexpression.endOffset;
      continue;
    }
    if (character === '$') {
      /**
       Variable expansion read in this double-quoted string.
       */
      const variable = readVariableSource({
        source,
        dollarOffset: state.index,
      },);
      if (variable.found) {
        state.value += variable.source;
        state.expands = true;
        state.index = variable.endOffset;
        continue;
      }
    }
    state.value += character;
    state.literalText += character;
    state.index += 1;
  }
  return false;
}

/**
 Reads one word into a token.
 
 @param source - whole source text
 
 @param startOffset - offset where the word begins
 
 @param startLine - one-based line the word starts on
 
 @returns token read and offset just past it, or an unread reason
 
 @example
 ```ts
 readPowerShellWord({ source: 'Remove-Item "$d"', startOffset: 0, startLine: 1 });
 ```
 */
export function readPowerShellWord({
  source,
  startOffset,
  startLine,
}: {
  readonly source: string;
  readonly startOffset: number;
  readonly startLine: number;
},): {
  readonly ok: true;
  readonly token: PowerShellWordToken;
  readonly endOffset: number
}
  | {
    readonly ok: false;
    readonly reason: string
  } {
  /**
   Mutable word assembled while reading.
   */
  const state = {
    index: startOffset,
    value: '',
    literalText: '',
    expands: false,
    nestedSources: [] as string[],
  };
  while (state.index < source.length) {
    /**
     Character at the inspected offset.
     */
    const character = source[state.index] ?? '';
    if (WORD_BOUNDARY_CHARACTERS.has(character,)) break;
    if (isPowerShellSingleQuote(character,)) {
      state.index += 1;
      /**
       Whether the closing single quote was found.
       */
      let closed = false;
      while (state.index < source.length) {
        /**
         Character inspected inside the single-quoted string.
         */
        const literal = source[state.index] ?? '';
        if (isPowerShellSingleQuote(literal,)) {
          /**
           Character following the single quote, which escapes it when it is also a single quote.
           */
          const doubled = source[state.index + 1];
          if ((doubled !== undefined)
            && continuesPowerShellQuote({
              quote: literal,
              next: doubled,
            },)) {
            state.value += doubled;
            state.literalText += doubled;
            state.index += 2;
            continue;
          }
          state.index += 1;
          closed = true;
          break;
        }
        state.value += literal;
        state.literalText += literal;
        state.index += 1;
      }
      if (!closed) {
        return {
          ok: false,
          reason: 'an unterminated single-quoted string',
        };
      }
      continue;
    }
    if (isPowerShellDoubleQuote(character,)) {
      if (!readDoubleQuotedIntoWord({
        source,
        state,
        quoteOffset: state.index,
      },)) {
        return {
          ok: false,
          reason: 'an unterminated double-quoted string',
        };
      }
      continue;
    }
    if (character === '`') {
      /**
       Character the backtick escapes.
       */
      const escaped = source[state.index + 1];
      if (escaped === '\n') {
        state.index += 2;
        continue;
      }
      if (escaped !== undefined) {
        state.value += escaped;
        state.literalText += escaped;
        state.index += 2;
        continue;
      }
      state.index += 1;
      continue;
    }
    if ((character === '@')
      && ((source[state.index + 1] === '(') || (source[state.index + 1] === '{'))) {
      /**
       Opening character of an array or hashtable subexpression.
       */
      const openCharacter = source[state.index + 1] === '(' ? '(' : '{';
      /**
       Matching closing character.
       */
      const closeCharacter = openCharacter === '(' ? ')' : '}';
      /**
       Balanced array or hashtable expression.
       */
      const group = readBalancedPowerShellGroup({
        source,
        openOffset: state.index + 1,
        openCharacter,
        closeCharacter,
      },);
      if (!group.ok) {
        return {
          ok: false,
          reason: group.reason,
        };
      }
      state.value += source.slice(
        state.index,
        group.endOffset,
      );
      state.expands = true;
      state.nestedSources
        .push(group.content,);
      state.index = group.endOffset;
      continue;
    }
    if ((character === '@') && (state.index === startOffset)) {
      state.value += character;
      state.expands = true;
      state.index += 1;
      continue;
    }
    if (character === '$') {
      /**
       Variable or subexpression after the dollar sign.
       */
      const variable = readVariableSource({
        source,
        dollarOffset: state.index,
      },);
      if (variable.found) {
        state.value += variable.source;
        state.expands = true;
        if ((source[state.index + 1] === '(')) {
          /**
           Balanced subexpression content.
           */
          const group = readBalancedPowerShellGroup({
            source,
            openOffset: state.index + 1,
            openCharacter: '(',
            closeCharacter: ')',
          },);
          if (group.ok)
            state.nestedSources
              .push(group.content,);
        }
        state.index = variable.endOffset;
        continue;
      }
    }
    state.value += character;
    state.literalText += character;
    state.index += 1;
  }
  return {
    ok: true,
    token: {
      kind: 'word',
      source: source.slice(
        startOffset,
        state.index,
      ),
      value: state.value,
      literalText: state.literalText,
      expands: state.expands,
      nestedSources: state.nestedSources,
      start: startOffset,
      end: state.index,
      line: startLine,
    },
    endOffset: state.index,
  };
}

/**
 Lexes PowerShell source into word and operator tokens.
 
 @param source - PowerShell command or script text
 
 @returns tokens, or the construct that could not be read
 
 @example
 ```ts
 readPowerShellTokens({ source: 'Remove-Item -Recurse $target' });
 ```
 */

//endregion Word reading
