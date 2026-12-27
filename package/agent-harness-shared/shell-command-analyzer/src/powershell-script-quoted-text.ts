/**
 Reads one character inside a single or double quoted PowerShell string.

 The main script scanner hands each character of a quoted region here,
 so the quoting and escape rules live in one place apart from command separation.

 @module
 */

import {
  appendToFrameWord,
  type ScriptCommandFrame,
} from './script-command-frame.ts';
import {
  BACKTICK,
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Reads

/**
 Consumes one character inside a single-quoted PowerShell string.

 @param source - PowerShell script text

 @param index - offset of the character being read

 @param frame - frame whose word receives the text

 @returns offset of the next character to read

 @example
 ```ts
 readPowerShellSingleQuotedText({ source: "'it''s'", index: 3, frame });
 ```
 */
function readPowerShellSingleQuotedText({
  source,
  index,
  frame,
}: {
  readonly source: string;
  readonly index: number;
  readonly frame: ScriptCommandFrame;
},): number {
  /**
   Character at the inspected offset.
   */
  const character = source.charAt(index,);
  /**
   Character after it, or empty text at the end.
   */
  const next = source.charAt(index + 1,);
  if ((character === SINGLE_QUOTE) && (next === SINGLE_QUOTE)) {
    appendToFrameWord({
      frame,
      sourceText: `${SINGLE_QUOTE}${SINGLE_QUOTE}`,
      valueText: SINGLE_QUOTE,
      offset: index,
    },);
    return index + 2;
  }
  if (character === SINGLE_QUOTE) {
    appendToFrameWord({
      frame,
      sourceText: SINGLE_QUOTE,
      valueText: '',
      offset: index,
    },);
    frame.quote = '';
    return index + 1;
  }
  appendToFrameWord({
    frame,
    sourceText: character,
    valueText: character,
    offset: index,
  },);
  return index + 1;
}

/**
 Consumes one character inside a double-quoted PowerShell string.

 @param source - PowerShell script text

 @param index - offset of the character being read

 @param frame - frame whose word receives the text

 @returns offset of the next character to read

 @example
 ```ts
 readPowerShellDoubleQuotedText({ source: '"a`"b"', index: 3, frame });
 ```
 */
function readPowerShellDoubleQuotedText({
  source,
  index,
  frame,
}: {
  readonly source: string;
  readonly index: number;
  readonly frame: ScriptCommandFrame;
},): number {
  /**
   Character at the inspected offset.
   */
  const character = source.charAt(index,);
  /**
   Character after it, or empty text at the end.
   */
  const next = source.charAt(index + 1,);
  if ((character === BACKTICK) && (next.length > 0)) {
    appendToFrameWord({
      frame,
      sourceText: `${BACKTICK}${next}`,
      valueText: next,
      offset: index,
    },);
    return index + 2;
  }
  if (character === DOUBLE_QUOTE) {
    appendToFrameWord({
      frame,
      sourceText: DOUBLE_QUOTE,
      valueText: '',
      offset: index,
    },);
    frame.quote = '';
    return index + 1;
  }
  appendToFrameWord({
    frame,
    sourceText: character,
    valueText: character,
    offset: index,
  },);
  return index + 1;
}

//endregion Reads

export {
  readPowerShellDoubleQuotedText,
  readPowerShellSingleQuotedText,
};
