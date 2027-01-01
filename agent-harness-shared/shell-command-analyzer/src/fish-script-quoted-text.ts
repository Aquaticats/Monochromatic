/**
 Reads one character inside a single or double quoted fish string.

 The main script scanner hands each character of a quoted region here,
 so fish's quote, escape, and `$(...)` substitution rules live in one place
 apart from command separation.

 @module
 */

import {
  appendToFrameWord,
  freshScriptCommandFrame,
  type ScriptCommandFrame,
} from './script-command-frame.ts';
import {
  BACKSLASH,
  DOLLAR_SIGN,
  DOUBLE_QUOTE,
  PARENTHESIS,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Reads

/**
 Consumes one character inside a single-quoted fish string.

 @param source - fish script text

 @param index - offset of the character being read

 @param frame - frame whose word receives the text

 @returns offset of the next character to read

 @example
 ```ts
 readFishSingleQuotedText({ source: "'a\\'b'", index: 2, frame });
 ```
 */
function readFishSingleQuotedText({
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
  if ((character === BACKSLASH)
    && ((next === SINGLE_QUOTE) || (next === BACKSLASH))) {
    appendToFrameWord({
      frame,
      sourceText: source.slice(
        index,
        index + 2,
      ),
      valueText: next,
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
 Consumes one character inside a double-quoted fish string.

 @param source - fish script text

 @param index - offset of the character being read

 @param frame - frame whose word receives the text

 @param frames - frames still being read, which a `$(...)` substitution pushes onto

 @returns offset of the next character to read

 @example
 ```ts
 readFishDoubleQuotedText({ source: '"a $(pwd)"', index: 3, frame, frames });
 ```
 */
function readFishDoubleQuotedText({
  source,
  index,
  frame,
  frames,
}: {
  readonly source: string;
  readonly index: number;
  readonly frame: ScriptCommandFrame;
  readonly frames: ScriptCommandFrame[];
},): number {
  /**
   Character at the inspected offset.
   */
  const character = source.charAt(index,);
  /**
   Character after it, or empty text at the end.
   */
  const next = source.charAt(index + 1,);
  if ((character === BACKSLASH) && (next.length > 0)) {
    /**
     Whether the escape continues the line with a carriage return and line feed.
     */
    const continuesCrlf = (next === '\r') && (source.charAt(index + 2,) === '\n');
    /**
     Escape sequence source spelling, including a continued line break.
     */
    const escapedSource = continuesCrlf
      ? '\\\r\n'
      : `${BACKSLASH}${next}`;
    /**
     Value the escaped sequence contributes, empty for a continued line.
     */
    const escapedValue = ((next === '\n') || continuesCrlf)
      ? ''
      : (('$"\\'.includes(next,)) ? next : `${BACKSLASH}${next}`);
    appendToFrameWord({
      frame,
      sourceText: escapedSource,
      valueText: escapedValue,
      offset: index,
    },);
    return index + escapedSource.length;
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
  if ((character === DOLLAR_SIGN) && (next === PARENTHESIS)) {
    appendToFrameWord({
      frame,
      sourceText: '$(',
      valueText: '$(',
      offset: index,
    },);
    frames.push(freshScriptCommandFrame({
      contentStart: index + 2,
      ignoredLeadingWords: frame.ignoredLeadingWords,
    },),);
    return index + 2;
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
  readFishDoubleQuotedText,
  readFishSingleQuotedText,
};
