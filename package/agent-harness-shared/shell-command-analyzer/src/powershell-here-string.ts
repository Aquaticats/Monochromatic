/**
 Reports whether PowerShell script text holds a here-string.

 A PowerShell here-string opens with `@'` or `@"` at the end of a line,
 and its text ends at a line whose first characters are `'@` or `"@`.
 Its body is text like a Bash here-document body, so the same file guard refuses
 adding one to a script: a body holding its own closing line turns the rest into commands.

 @module
 */

import {
  BACKTICK,
  BLOCK_COMMENT_END,
  BLOCK_COMMENT_START,
  COMMENT_START,
  DOUBLE_QUOTE,
  HERE_STRING_MARKER,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Constants

/**
 Length of a here-string opening whose line ends with a line feed only.
 */
const HERE_STRING_LF_OPENING_LENGTH = 3;

/**
 Length of a here-string opening whose line ends with a carriage return and line feed.
 */
const HERE_STRING_CRLF_OPENING_LENGTH = 4;

/**
 Offset of the line feed in a here-string opening line ended by a carriage return and line feed.
 */
const HERE_STRING_CRLF_LF_OFFSET = 3;

/**
 Characters that can stand directly before a here-string as a token starts.
 */
const HERE_STRING_PRECEDING_CHARACTERS: ReadonlySet<string> = new Set([
  '\t',
  '\n',
  '\r',
  ' ',
  '&',
  '(',
  '+',
  ',',
  ';',
  '=',
  '[',
  '{',
  '|',
]);

//endregion Constants

//region Types

/**
 Opening of a here-string found at one offset.
 */
type HereStringOpening = {
  /**
   Quote character that starts and ends the here-string.
   */
  readonly quoteCharacter: string;
  /**
   Offset of the first body character, just after the opening line break.
   */
  readonly contentStart: number;
};

//endregion Types

//region Here-strings

/**
 Sentinel returned when no here-string starts at an offset.
 */
const NO_HERE_STRING: unique symbol = Symbol('markup did not open a multiline quoted block',);

/**
 Reads a here-string opening at one offset.

 @param source - PowerShell script text

 @param index - offset of the `@` character

 @returns opening data, or the sentinel when no here-string starts there

 @example
 ```ts
 hereStringOpeningAt({ source: "$x = @'\nbody\n'@", index: 5 });
 ```
 */
function hereStringOpeningAt({
  source,
  index,
}: {
  readonly source: string;
  readonly index: number;
},): HereStringOpening | typeof NO_HERE_STRING {
  if (source.charAt(index,) !== HERE_STRING_MARKER)
    return NO_HERE_STRING;
  /**
   Quote character after the marker.
   */
  const quoteCharacter = source.charAt(index + 1,);
  if ((quoteCharacter !== SINGLE_QUOTE) && (quoteCharacter !== DOUBLE_QUOTE))
    return NO_HERE_STRING;
  if (source.charAt(index + 2,) === '\n') {
    return {
      quoteCharacter,
      contentStart: index + HERE_STRING_LF_OPENING_LENGTH,
    };
  }
  if ((source.charAt(index + 2,) === '\r')
    && (source.charAt(index + HERE_STRING_CRLF_LF_OFFSET,) === '\n')) {
    return {
      quoteCharacter,
      contentStart: index + HERE_STRING_CRLF_OPENING_LENGTH,
    };
  }
  return NO_HERE_STRING;
}

/**
 Finds where one here-string ends.

 @param source - PowerShell script text

 @param contentStart - offset of the first body character

 @param quoteCharacter - quote character that opened the here-string

 @returns offsets where the closing mark begins and where the here-string ends

 @example
 ```ts
 findHereStringEnd({ source: "$x = @'\nbody\n'@", contentStart: 8, quoteCharacter: "'" });
 ```
 */
function findHereStringEnd({
  source,
  contentStart,
  quoteCharacter,
}: {
  readonly source: string;
  readonly contentStart: number;
  readonly quoteCharacter: string;
},): {
  readonly closeStart: number;
  readonly end: number
} {
  for (let lineStart = contentStart; lineStart < source.length;) {
    if ((source.charAt(lineStart,) === quoteCharacter)
      && (source.charAt(lineStart + 1,) === HERE_STRING_MARKER)) {
      return {
        closeStart: lineStart,
        end: lineStart + 2,
      };
    }
    /**
     Offset of the line break ending the inspected line, or -1 when none follows.
     */
    const lineEnd = source.indexOf(
      '\n',
      lineStart,
    );
    if (lineEnd === (-1))
      break;
    lineStart = lineEnd + 1;
  }
  return {
    closeStart: source.length,
    end: source.length,
  };
}

//endregion Here-strings

//region Readers

/**
 Skips one single-quoted PowerShell string, where a doubled quote is its escape.

 @param text - PowerShell script text

 @param index - offset of the opening quote

 @returns offset just after the closing quote, or the text's end when it never closes

 @example
 ```ts
 skipSingleQuotedPowerShellString({ text: "'a''b' x", index: 0 });
 ```
 */
function skipSingleQuotedPowerShellString({
  text,
  index,
}: {
  readonly text: string;
  readonly index: number;
},): number {
  for (let cursor = index + 1; cursor < text.length;) {
    if (text.charAt(cursor,) === SINGLE_QUOTE) {
      if (text.charAt(cursor + 1,) === SINGLE_QUOTE) {
        cursor += 2;
        continue;
      }
      return cursor + 1;
    }
    cursor += 1;
  }
  return text.length;
}

/**
 Skips one double-quoted PowerShell string, where a backtick escapes the next character.

 @param text - PowerShell script text

 @param index - offset of the opening quote

 @returns offset just after the closing quote, or the text's end when it never closes

 @example
 ```ts
 skipDoubleQuotedPowerShellString({ text: '"a`"b" x', index: 0 });
 ```
 */
function skipDoubleQuotedPowerShellString({
  text,
  index,
}: {
  readonly text: string;
  readonly index: number;
},): number {
  for (let cursor = index + 1; cursor < text.length;) {
    /**
     Character at the inspected offset.
     */
    const character = text.charAt(cursor,);
    if (character === BACKTICK) {
      cursor += 2;
      continue;
    }
    if (character === DOUBLE_QUOTE)
      return cursor + 1;
    cursor += 1;
  }
  return text.length;
}

/**
 Reports whether a here-string token starts at one offset.

 @param text - PowerShell script text

 @param index - offset of the `@` character

 @returns whether `@'` or `@"` stands at a token boundary and ends its line

 @example
 ```ts
 powerShellHereStringStartsAt({ text: "$x = @'\\nbody\\n'@\\n", index: 5 }); // true
 ```
 */
function powerShellHereStringStartsAt({
  text,
  index,
}: {
  readonly text: string;
  readonly index: number;
},): boolean {
  /**
   Character directly before the marker, or empty text at the start.
   */
  const previous = text.charAt(index - 1,);
  if ((index > 0) && (!HERE_STRING_PRECEDING_CHARACTERS.has(previous,)))
    return false;
  /**
   Character after the marker.
   */
  const quoteCharacter = text.charAt(index + 1,);
  if ((quoteCharacter !== SINGLE_QUOTE) && (quoteCharacter !== DOUBLE_QUOTE))
    return false;
  return (text.charAt(index + 2,) === '\n')
    || ((text.charAt(index + 2,) === '\r')
      && (text.charAt(index + HERE_STRING_CRLF_LF_OFFSET,) === '\n'));
}

/**
 Reports whether PowerShell script text holds a here-string.

 @param text - whole text of a PowerShell script or module

 @returns whether an unquoted, uncommented here-string opens in the text

 @example
 ```ts
 holdsPowerShellHereString("$x = @'\\nbody\\n'@\\n"); // true
 holdsPowerShellHereString("Write-Output '@'\\n"); // false
 ```
 */
function holdsPowerShellHereString(text: string,): boolean {
  for (let index = 0; index < text.length;) {
    /**
     Character at the inspected offset.
     */
    const character = text.charAt(index,);
    if (text.startsWith(
      BLOCK_COMMENT_START,
      index,
    )) {
      /**
       Offset where the block comment ends, or -1 when it never closes.
       */
      const commentEnd = text.indexOf(
        BLOCK_COMMENT_END,
        index + BLOCK_COMMENT_START.length,
      );
      if (commentEnd === (-1))
        return false;
      index = commentEnd + BLOCK_COMMENT_END.length;
      continue;
    }
    if (character === COMMENT_START) {
      /**
       Offset of the line break ending the comment, or -1 when none follows.
       */
      const lineEnd = text.indexOf(
        '\n',
        index,
      );
      index = (lineEnd === (-1)) ? text.length : lineEnd;
      continue;
    }
    if (character === SINGLE_QUOTE) {
      index = skipSingleQuotedPowerShellString({
        text,
        index,
      },);
      continue;
    }
    if (character === DOUBLE_QUOTE) {
      index = skipDoubleQuotedPowerShellString({
        text,
        index,
      },);
      continue;
    }
    if ((character === HERE_STRING_MARKER)
      && powerShellHereStringStartsAt({
        text,
        index,
      },)) {
      return true;
    }
    index += 1;
  }
  return false;
}

//endregion Readers

export {
  findHereStringEnd,
  hereStringOpeningAt,
  holdsPowerShellHereString,
  NO_HERE_STRING,
};
export type { HereStringOpening, };
