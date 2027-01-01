/**
 Lexes PowerShell 7 source into word and operator tokens.
 
 The lexer covers command-mode literals, here-strings, comments, redirections
 and the separators and grouping tokens a command line uses. A construct whose
 boundary it cannot find answers an unread reason instead of a guess.
 
 @module
 */

import type {
  PowerShellToken,
  PowerShellTokenRead,
} from './powershell-token-types.ts';
import {
  lineBreaksIn,
  readHereStringEnd,
  skipPowerShellComment,
} from './powershell-balanced-reading.ts';
import {
  isPowerShellDoubleQuote,
  isPowerShellQuote,
  isPowerShellSingleQuote,
} from './powershell-quote-characters.ts';
import { readPowerShellWord, } from './powershell-word-reading.ts';


//region Lexer

/**
 Lexes PowerShell source into word and operator tokens.
 
 @param source - PowerShell command or script text
 
 @returns tokens, or the construct that could not be read
 
 @example
 ```ts
 readPowerShellTokens({ source: 'Remove-Item -Recurse $target' });
 ```
 */
export function readPowerShellTokens({ source, }: { readonly source: string; },): PowerShellTokenRead {
  /**
   Reader position, line counter and tokens collected so far.
   */
  const state = {
    index: 0,
    line: 1,
    tokens: [] as PowerShellToken[],
  };
  while (state.index < source.length) {
    /**
     Character at the current offset.
     */
    const character = source[state.index] ?? '';
    if ((character === ' ') || (character === '\t')
      || (character === '\r')) {
      state.index += 1;
      continue;
    }
    if (character === '\n') {
      state.tokens
        .push({
          kind: 'operator',
          text: '\n',
          start: state.index,
          end: state.index + 1,
          line: state.line,
        },);
      state.line += 1;
      state.index += 1;
      continue;
    }
    if ((character === '`') && (source[state.index + 1] === '\n')) {
      state.line += 1;
      state.index += 2;
      continue;
    }
    if ((character === '`') && (source[state.index + 1] === '\r')
      && (source[state.index + 2] === '\n')) {
      state.line += 1;
      state.index += 3;
      continue;
    }
    if ((character === '<') && (source[state.index + 1] === '#')) {
      /**
       Offset past the block comment.
       */
      const afterComment = skipPowerShellComment({
        source,
        commentOffset: state.index,
      },);
      if (afterComment === (-1))
        return {
          ok: false,
          reason: 'an unterminated block comment',
        };
      state.line += lineBreaksIn(source.slice(
        state.index,
        afterComment,
      ),);
      state.index = afterComment;
      continue;
    }
    if (character === '#') {
      state.index = skipPowerShellComment({
        source,
        commentOffset: state.index,
      },);
      continue;
    }
    if ((character === '@')
      && isPowerShellQuote(source[state.index + 1] ?? '',)) {
      /**
       Offset past the here-string's closing quote.
       */
      const hereEnd = readHereStringEnd({
        source,
        atOffset: state.index,
      },);
      if (hereEnd === (-1))
        return {
          ok: false,
          reason: 'an unterminated here-string',
        };
      /**
       Whole here-string text, opening and closing lines included.
       */
      const hereSource = source.slice(
        state.index,
        hereEnd,
      );
      /**
       Quote character that opens the here-string.
       */
      const quote = source[state.index + 1] ?? '';
      /**
       Here-string body between its opening line and closing quote line.
       */
      const firstNewline = hereSource.indexOf('\n',);
      /**
       Offset just before the closing quote line.
       */
      const closingQuoteOffset = hereEnd - 2
        - state.index;
      state.tokens
        .push({
          kind: 'word',
          source: hereSource,
          value: hereSource.slice(
            firstNewline + 1,
            closingQuoteOffset,
          ),
          literalText: isPowerShellSingleQuote(quote,)
            ? hereSource.slice(
              firstNewline + 1,
              closingQuoteOffset,
            )
            : '',
          expands: isPowerShellDoubleQuote(quote,)
            && hereSource.includes('$',),
          nestedSources: [],
          start: state.index,
          end: hereEnd,
          line: state.line,
        },);
      state.line += lineBreaksIn(hereSource,);
      state.index = hereEnd;
      continue;
    }
    if ((character === '&') && (source[state.index + 1] === '&')) {
      state.tokens
        .push({
          kind: 'operator',
          text: '&&',
          start: state.index,
          end: state.index + 2,
          line: state.line,
        },);
      state.index += 2;
      continue;
    }
    if ((character === '|') && (source[state.index + 1] === '|')) {
      state.tokens
        .push({
          kind: 'operator',
          text: '||',
          start: state.index,
          end: state.index + 2,
          line: state.line,
        },);
      state.index += 2;
      continue;
    }
    if ((character === '+') && (source[state.index + 1] === '=')) {
      state.tokens
        .push({
          kind: 'operator',
          text: '+=',
          start: state.index,
          end: state.index + 2,
          line: state.line,
        },);
      state.index += 2;
      continue;
    }
    if ((((character === '2') || (character === '*'))
      && ((source[state.index + 1] === '>') || (source[state.index + 1] === '<')))
      || (character === '>')
      || (character === '<')) {
      /**
       Offset where the redirection operator itself starts.
       */
      const operatorStart = ((character === '2') || (character === '*'))
        ? state.index + 1
        : state.index;
      /**
       Offset just past the redirection operator and any descriptor target.
       */
      let operatorEnd = operatorStart + 1;
      while ((operatorEnd < source.length)
        && ((source[operatorEnd] === '>')
          || (source[operatorEnd] === '&')
          || (((source[operatorEnd] ?? '') >= '0') && ((source[operatorEnd] ?? '') <= '9')))) {
        operatorEnd += 1;
      }
      state.tokens
        .push({
          kind: 'operator',
          text: source.slice(
            operatorStart,
            operatorEnd,
          ),
          start: state.index,
          end: operatorEnd,
          line: state.line,
        },);
      state.index = operatorEnd;
      continue;
    }
    if (';|&(){},='.includes(character,)) {
      state.tokens
        .push({
          kind: 'operator',
          text: character,
          start: state.index,
          end: state.index + 1,
          line: state.line,
        },);
      state.index += 1;
      continue;
    }
    /**
     Word read from this offset.
     */
    const word = readPowerShellWord({
      source,
      startOffset: state.index,
      startLine: state.line,
    },);
    if (!word.ok)
      return {
        ok: false,
        reason: word.reason,
      };
    state.tokens
      .push(word.token,);
    state.line += lineBreaksIn(word.token
      .source,);
    state.index = word.endOffset;
  }
  return {
    ok: true,
    tokens: state.tokens,
  };
}

//endregion Lexer
