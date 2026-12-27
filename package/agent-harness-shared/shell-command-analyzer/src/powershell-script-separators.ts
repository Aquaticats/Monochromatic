/**
 Reads the PowerShell characters that end a word or split one command from the next.

 Separators, redirections, pipeline chains, call operators, brace boundaries,
 and variable-name braces all decide where a command starts, so the main scanner
 hands each character here and only handles word content itself.

 @module
 */

import {
  appendToFrameWord,
  finishScriptCommand,
  finishScriptWord,
  type ScriptCommandFrame,
} from './script-command-frame.ts';
import type { ScriptCommand, } from './script-command-words.ts';

//region Constants

/**
 Characters that separate words.
 */
const WORD_SEPARATORS: ReadonlySet<string> = new Set([
  '\t',
  ' ',
]);

/**
 Sentinel returned when the inspected character is word content rather than a separator.
 */
const NOT_A_SEPARATOR: unique symbol = Symbol('this character belongs to a word rather than splitting statements',);

//endregion Constants

//region Reads

/**
 Consumes one character when it separates words or commands.

 @param source - PowerShell script text

 @param index - offset of the character being read

 @param frame - frame whose words and quote state the separator acts on

 @param commands - commands collected so far

 @returns offset of the next character to read, or the sentinel when the character is word content

 @example
 ```ts
 readPowerShellSeparator({ source: '; Remove-Item $d', index: 0, frame, commands });
 ```
 */
function readPowerShellSeparator({
  source,
  index,
  frame,
  commands,
}: {
  readonly source: string;
  readonly index: number;
  readonly frame: ScriptCommandFrame;
  readonly commands: ScriptCommand[];
},): number | typeof NOT_A_SEPARATOR {
  /**
   Character at the inspected offset.
   */
  const character = source.charAt(index,);
  /**
   Character after it, or empty text at the end.
   */
  const next = source.charAt(index + 1,);
  if (WORD_SEPARATORS.has(character,)) {
    finishScriptWord({ frame, },);
    return index + 1;
  }
  if ((character === '\r') || (character === '\n')) {
    /**
     Next offset after a possible CRLF pair.
     */
    let nextIndex = index + 1;
    if ((character === '\r') && (next === '\n'))
      nextIndex += 1;
    finishScriptCommand({
      frame,
      commands,
      pipeNext: false,
    },);
    return nextIndex;
  }
  if (character === ';') {
    finishScriptCommand({
      frame,
      commands,
      pipeNext: false,
    },);
    return index + 1;
  }
  if (character === '|') {
    if (next === '|') {
      finishScriptCommand({
        frame,
        commands,
        pipeNext: false,
      },);
      return index + 2;
    }
    finishScriptCommand({
      frame,
      commands,
      pipeNext: true,
    },);
    return index + 1;
  }
  if (character === '&') {
    if (next === '&') {
      finishScriptCommand({
        frame,
        commands,
        pipeNext: false,
      },);
      return index + 2;
    }
    /**
     Character before the ampersand, which makes it part of a redirection.
     */
    const previous = source.charAt(index - 1,);
    if ((previous === '>') || (previous === '<')
      || (next === '>')) {
      appendToFrameWord({
        frame,
        sourceText: '&',
        valueText: '&',
        offset: index,
      },);
      return index + 1;
    }
    finishScriptCommand({
      frame,
      commands,
      pipeNext: false,
    },);
    return index + 1;
  }
  if ((character === '{')
    && frame.currentSource
      .endsWith('$',)) {
    appendToFrameWord({
      frame,
      sourceText: '{',
      valueText: '{',
      offset: index,
    },);
    frame.variableBraceDepth = 1;
    return index + 1;
  }
  if ((character === '{') || (character === '}')
    || (character === '=')) {
    finishScriptCommand({
      frame,
      commands,
      pipeNext: false,
    },);
    return index + 1;
  }
  return NOT_A_SEPARATOR;
}

//endregion Reads

export {
  NOT_A_SEPARATOR,
  readPowerShellSeparator,
};
