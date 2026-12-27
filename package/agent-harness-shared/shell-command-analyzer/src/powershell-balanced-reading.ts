/**
 Reads balanced groups, quoted regions, here-strings and comments in PowerShell source.
 
 The PowerShell lexer and word reader share these scanners so a closing
 character inside a quote, comment or here-string never ends a group early.
 
 @module
 */

import {
  continuesPowerShellQuote,
  isPowerShellDoubleQuote,
  isPowerShellQuote,
  isPowerShellSingleQuote,
} from './powershell-quote-characters.ts';

//region Helpers

/**
 Counts line breaks in a slice of source.
 
 @param text - source slice whose line breaks are counted
 
 @returns number of line breaks in the slice
 
 @example
 ```ts
 lineBreaksIn('a\nb');
 ```
 */
export function lineBreaksIn(text: string,): number {
  /**
   Line breaks counted so far.
   */
  const state = { count: 0 };
  for (const character of text) {
    if (character === '\n')
      state.count += 1;
  }
  return state.count;
}

/**
 Reads a balanced group whose opening character is at one offset.
 
 Quotes, comments, backtick escapes and nested groups of the same pair are skipped,
 so a closing character inside them never ends the group.
 
 @param source - whole PowerShell source text
 
 @param openOffset - offset of the opening character
 
 @param openCharacter - `(` or `{`
 
 @param closeCharacter - `)` or `}`
 
 @returns content between the group characters and offset just past its close, or a reason
 
 @example
 ```ts
 readBalancedPowerShellGroup({ source: '(Get-Date)', openOffset: 0, openCharacter: '(', closeCharacter: ')' });
 ```
 */
export function readBalancedPowerShellGroup({
  source,
  openOffset,
  openCharacter,
  closeCharacter,
}: {
  readonly source: string;
  readonly openOffset: number;
  readonly openCharacter: '(' | '{';
  readonly closeCharacter: ')' | '}';
},): {
  readonly ok: true;
  readonly content: string;
  readonly endOffset: number
}
  | {
    readonly ok: false;
    readonly reason: string
  } {
  /**
   Nesting depth of this group pair.
   */
  const state = {
    depth: 1,
    offset: openOffset + 1,
  };
  while (state.offset < source.length) {
    /**
     Character at the inspected offset.
     */
    const character = source[state.offset];
    if (character === '`') {
      state.offset += 2;
      continue;
    }
    if ((character !== undefined) && isPowerShellSingleQuote(character,)) {
      /**
       Offset just past the closing single quote.
       */
      const singleEnd = readSingleQuotedEnd({
        source,
        quoteOffset: state.offset,
      },);
      if (singleEnd === (-1))
        return {
          ok: false,
          reason: 'an unterminated single-quoted string',
        };
      state.offset = singleEnd;
      continue;
    }
    if ((character !== undefined) && isPowerShellDoubleQuote(character,)) {
      /**
       Offset just past the closing double quote.
       */
      const doubleEnd = readDoubleQuotedEnd({
        source,
        quoteOffset: state.offset,
      },);
      if (doubleEnd === (-1))
        return {
          ok: false,
          reason: 'an unterminated double-quoted string',
        };
      state.offset = doubleEnd;
      continue;
    }
    if ((character === '@')
      && isPowerShellQuote(source[state.offset + 1] ?? '',)) {
      /**
       Offset just past the closing line of a here-string, or -1 when it never closes.
       */
      const hereEnd = readHereStringEnd({
        source,
        atOffset: state.offset,
      },);
      if (hereEnd === (-1))
        return {
          ok: false,
          reason: 'an unterminated here-string',
        };
      state.offset = hereEnd;
      continue;
    }
    if (character === '#') {
      while ((state.offset < source.length) && (source[state.offset] !== '\n')) state.offset += 1;
      continue;
    }
    if (character === openCharacter) {
      state.depth += 1;
      state.offset += 1;
      continue;
    }
    if (character === closeCharacter) {
      state.depth -= 1;
      if (state.depth === 0) {
        return {
          ok: true,
          content: source.slice(
            openOffset + 1,
            state.offset,
          ),
          endOffset: state.offset + 1,
        };
      }
      state.offset += 1;
      continue;
    }
    state.offset += 1;
  }
  return {
    ok: false,
    reason: `an unclosed \`${openCharacter}\``,
  };
}

//endregion Helpers

//region Quoted regions

/**
 Finds the end of a single-quoted PowerShell string.
 
 @param source - whole source text
 
 @param quoteOffset - offset of the opening quote
 
 @returns offset just past the closing quote, or -1 when it never closes
 
 @example
 ```ts
 readSingleQuotedEnd({ source: "'a''b'", quoteOffset: 0 });
 ```
 */
function readSingleQuotedEnd({
  source,
  quoteOffset,
}: {
  readonly source: string;
  readonly quoteOffset: number;
},): number {
  /**
   Offset inspected inside the string.
   */
  const state = { offset: quoteOffset + 1 };
  while (state.offset < source.length) {
    /**
     Character inspected inside the single-quoted string.
     */
    const character = source[state.offset] ?? '';
    if (isPowerShellSingleQuote(character,)) {
      /**
       Character following the quote, which escapes it when it is also a single quote.
       */
      const next = source[state.offset + 1];
      if ((next !== undefined)
        && continuesPowerShellQuote({
          quote: character,
          next,
        },)) {
        state.offset += 2;
        continue;
      }
      return state.offset + 1;
    }
    state.offset += 1;
  }
  return (-1);
}

/**
 Finds the end of a double-quoted PowerShell string.
 
 @param source - whole source text
 
 @param quoteOffset - offset of the opening quote
 
 @returns offset just past the closing quote, or -1 when it never closes
 
 @example
 ```ts
 readDoubleQuotedEnd({ source: '"a`"b"', quoteOffset: 0 });
 ```
 */
function readDoubleQuotedEnd({
  source,
  quoteOffset,
}: {
  readonly source: string;
  readonly quoteOffset: number;
},): number {
  /**
   Offset inspected inside the string.
   */
  const state = { offset: quoteOffset + 1 };
  while (state.offset < source.length) {
    if (source[state.offset] === '`') {
      state.offset += 2;
      continue;
    }
    /**
     Character inspected inside the double-quoted string.
     */
    const character = source[state.offset] ?? '';
    if (isPowerShellDoubleQuote(character,)) {
      /**
       Character following the quote, which escapes it when it is also a double quote.
       */
      const next = source[state.offset + 1];
      if ((next !== undefined)
        && continuesPowerShellQuote({
          quote: character,
          next,
        },)) {
        state.offset += 2;
        continue;
      }
      return state.offset + 1;
    }
    if ((source[state.offset] === '$') && (source[state.offset + 1] === '(')) {
      /**
       Balanced subexpression inside the string.
       */
      const subexpression = readBalancedPowerShellGroup({
        source,
        openOffset: state.offset + 1,
        openCharacter: '(',
        closeCharacter: ')',
      },);
      if (!subexpression.ok)
        return (-1);
      state.offset = subexpression.endOffset;
      continue;
    }
    state.offset += 1;
  }
  return (-1);
}

/**
 Finds the end of a PowerShell here-string.
 
 @param source - whole source text
 
 @param atOffset - offset of the opening `@'` or `@"`
 
 @returns offset just past the closing line's quote, or -1 when the opening or closing is missing
 
 @example
 ```ts
 readHereStringEnd({ source: "@'\ntext\n'@", atOffset: 0 });
 ```
 */
export function readHereStringEnd({
  source,
  atOffset,
}: {
  readonly source: string;
  readonly atOffset: number;
},): number {
  /**
   Quote character the here-string uses.
   */
  const quote = source[atOffset + 1] ?? '';
  if (!isPowerShellQuote(quote,))
    return (-1);
  /**
   Offset of the line break ending the opening line.
   */
  const state = {
    openingEnd: atOffset + 2,
    lineStart: 0,
  };
  while ((state.openingEnd < source.length)
    && ((source[state.openingEnd] === ' ') || (source[state.openingEnd] === '\t'))) {
    state.openingEnd += 1;
  }
  if (source[state.openingEnd] === '\r')
    state.openingEnd += 1;
  if (source[state.openingEnd] !== '\n')
    return (-1);
  state.openingEnd += 1;
  /**
   Offset of the next line's first character.
   */
  state.lineStart = state.openingEnd;
  while (state.lineStart <= source.length) {
    if (continuesPowerShellQuote({
      quote,
      next: source[state.lineStart] ?? '',
    },)
      && (source[state.lineStart + 1] === '@'))
      return state.lineStart + 2;
    /**
     Offset of the next line break.
     */
    const newline = source.indexOf(
      '\n',
      state.lineStart,
    );
    if (newline === (-1))
      return (-1);
    state.lineStart = newline + 1;
  }
  return (-1);
}

//endregion Quoted regions

//region Comments

/**
 Skips a line or block comment starting at one offset.
 
 @param source - whole source text
 
 @param commentOffset - offset of the comment's first character
 
 @returns offset just past the comment, or -1 for an unclosed block comment
 
 @example
 ```ts
 skipPowerShellComment({ source: '# note\necho', commentOffset: 0 });
 ```
 */
export function skipPowerShellComment({
  source,
  commentOffset,
}: {
  readonly source: string;
  readonly commentOffset: number;
},): number {
  if (source[commentOffset] === '<') {
    /**
     Offset of the block comment's closing marker.
     */
    const closeOffset = source.indexOf(
      '#>',
      commentOffset + 2,
    );
    return (closeOffset === (-1))
      ? (-1)
      : closeOffset + 2;
  }
  /**
   Offset of the next line break.
   */
  const newline = source.indexOf(
    '\n',
    commentOffset,
  );
  return (newline === (-1))
    ? source.length
    : newline;
}
