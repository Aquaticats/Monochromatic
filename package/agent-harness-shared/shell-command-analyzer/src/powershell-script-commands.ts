/**
 Splits PowerShell script source into its simple commands and their words.

 The reader follows PowerShell's comments, strings, here-strings, escapes,
 line continuation, subexpressions, and pipeline chains.
 Here-string bodies stay inside one word so their lines are never read as commands,
 and parentheses keep an expression's full spelling in the word around them.

 @module
 */

import {
  appendToFrameWord,
  finishScriptCommand,
  finishScriptWord,
  freshScriptCommandFrame,
  type ScriptCommandFrame,
} from './script-command-frame.ts';
import {
  findHereStringEnd,
  hereStringOpeningAt,
  NO_HERE_STRING,
} from './powershell-here-string.ts';
import {
  readPowerShellDoubleQuotedText,
  readPowerShellSingleQuotedText,
} from './powershell-script-quoted-text.ts';
import {
  NOT_A_SEPARATOR,
  readPowerShellSeparator,
} from './powershell-script-separators.ts';
import type { ScriptCommand, } from './script-command-words.ts';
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
 Length of a backtick and a line feed that continue the PowerShell line.
 */
const BACKTICK_LINE_CONTINUATION_LENGTH = 2;

/**
 Length of a backtick and a CRLF that continue the PowerShell line.
 */
const BACKTICK_CRLF_CONTINUATION_LENGTH = 3;

//endregion Constants

//region Reads

/**
 Splits PowerShell script source into its simple commands.

 @param source - PowerShell script text

 @returns commands in source order, with their words and offsets

 @example
 ```ts
 powerShellScriptCommands({ source: 'Remove-Item -Recurse $d\n' });
 ```
 */
function powerShellScriptCommands({ source, }: { readonly source: string; },): readonly ScriptCommand[] {
  /**
   Commands collected from every nesting level.
   */
  const commands: ScriptCommand[] = [];
  /**
   Frames still being read, outermost first.
   */
  const frames: ScriptCommandFrame[] = [freshScriptCommandFrame({ contentStart: 0, },),];

  for (let index = 0; index < source.length;) {
    /**
     Frame currently reading characters.
     */
    const frame = frames.at(-1,);
    if (frame === undefined)
      break;
    /**
     Character at the current offset.
     */
    const character = source.charAt(index,);
    /**
     Character after it, or empty text at the end of the source.
     */
    const next = source.charAt(index + 1,);

    if (frame.quote === SINGLE_QUOTE) {
      index = readPowerShellSingleQuotedText({
        source,
        index,
        frame,
      },);
      continue;
    }

    if (frame.quote === DOUBLE_QUOTE) {
      index = readPowerShellDoubleQuotedText({
        source,
        index,
        frame,
      },);
      continue;
    }

    if (frame.variableBraceDepth > 0) {
      if (character === '}') {
        frame.variableBraceDepth -= 1;
      }
      else if (character === '{') {
        frame.variableBraceDepth += 1;
      }
      appendToFrameWord({
        frame,
        sourceText: character,
        valueText: character,
        offset: index,
      },);
      index += 1;
      continue;
    }
    if ((character === BACKTICK) && (next.length > 0)) {
      if ((next === '\n')
        || ((next === '\r') && (source.charAt(index + 2,) === '\n'))) {
        index += (next === '\n')
          ? BACKTICK_LINE_CONTINUATION_LENGTH
          : BACKTICK_CRLF_CONTINUATION_LENGTH;
        continue;
      }
      appendToFrameWord({
        frame,
        sourceText: `${BACKTICK}${next}`,
        valueText: next,
        offset: index,
      },);
      index += 2;
      continue;
    }
    if (source.startsWith(
      BLOCK_COMMENT_START,
      index,
    )) {
      if (frame.currentSource
        .length
        > 0)
        finishScriptWord({ frame, },);
      /**
       Offset where the block comment ends, or -1 when it never closes.
       */
      const commentEnd = source.indexOf(
        BLOCK_COMMENT_END,
        index + BLOCK_COMMENT_START.length,
      );
      index = (commentEnd === (-1))
        ? source.length
        : commentEnd + BLOCK_COMMENT_END.length;
      continue;
    }
    if ((character === COMMENT_START) && (frame.currentSource
      .length
      === 0)) {
      /**
       Offset of the line break that ends the comment, or -1 when none follows.
       */
      const lineEnd = source.indexOf(
        '\n',
        index,
      );
      index = (lineEnd === (-1)) ? source.length : lineEnd;
      continue;
    }
    if ((frame.currentSource
      .length
      === 0) && (character === HERE_STRING_MARKER)) {
      /**
       Opening data when a here-string starts here.
       */
      const opening = hereStringOpeningAt({
        source,
        index,
      },);
      if (opening !== NO_HERE_STRING) {
        /**
         Where the here-string's closing mark and whole token end.
         */
        const end = findHereStringEnd({
          source,
          contentStart: opening.contentStart,
          quoteCharacter: opening.quoteCharacter,
        },);
        appendToFrameWord({
          frame,
          sourceText: source.slice(
            index,
            end.end,
          ),
          valueText: source.slice(
            opening.contentStart,
            end.closeStart,
          ),
          offset: index,
        },);
        index = end.end;
        continue;
      }
    }
    if (character === SINGLE_QUOTE) {
      appendToFrameWord({
        frame,
        sourceText: SINGLE_QUOTE,
        valueText: '',
        offset: index,
      },);
      frame.quote = SINGLE_QUOTE;
      index += 1;
      continue;
    }
    if (character === DOUBLE_QUOTE) {
      appendToFrameWord({
        frame,
        sourceText: DOUBLE_QUOTE,
        valueText: '',
        offset: index,
      },);
      frame.quote = DOUBLE_QUOTE;
      index += 1;
      continue;
    }
    /**
     Offset after the separator at this character, or the sentinel when it is word content.
     */
    const separatedTo = readPowerShellSeparator({
      source,
      index,
      frame,
      commands,
    },);
    if (separatedTo !== NOT_A_SEPARATOR) {
      index = separatedTo;
      continue;
    }
    if (character === '(') {
      appendToFrameWord({
        frame,
        sourceText: '(',
        valueText: '(',
        offset: index,
      },);
      frames.push(freshScriptCommandFrame({ contentStart: index + 1, },),);
      index += 1;
      continue;
    }
    if (character === ')') {
      if (frames.length > 1) {
        finishScriptCommand({
          frame,
          commands,
          pipeNext: false,
        },);
        frames.pop();
        /**
         Parent frame whose word keeps the nested expression spelling.
         */
        const parent = frames.at(-1,);
        if (parent !== undefined) {
          /**
           Source text between the expression parentheses.
           */
          const innerSource = source.slice(
            frame.contentStart,
            index,
          );
          appendToFrameWord({
            frame: parent,
            sourceText: `${innerSource})`,
            valueText: `${innerSource})`,
            offset: index,
          },);
        }
        index += 1;
        continue;
      }
      appendToFrameWord({
        frame,
        sourceText: ')',
        valueText: ')',
        offset: index,
      },);
      index += 1;
      continue;
    }
    appendToFrameWord({
      frame,
      sourceText: character,
      valueText: character,
      offset: index,
    },);
    index += 1;
  }

  while (frames.length > 0) {
    /**
     Innermost frame still holding words.
     */
    const frame = frames.pop();
    if (frame === undefined)
      break;
    finishScriptCommand({
      frame,
      commands,
      pipeNext: false,
    },);
  }
  return commands;
}

//endregion Reads

export { powerShellScriptCommands, };
