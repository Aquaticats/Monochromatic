/**
 Splits fish script source into its simple commands and their words.

 The reader follows fish's quoting, escapes, comments, line continuation,
 and command substitution, which it reads as nested commands while keeping the
 full substitution spelling in the word that surrounds it.
 It is intentionally line-shaped: it finds commands where a shell command can start,
 and leaves a construct it cannot read as a word rather than claiming it runs nothing.

 @module
 */

import type { ScriptCommand, } from './script-command-words.ts';
import {
  appendToFrameWord,
  finishScriptCommand,
  finishScriptWord,
  freshScriptCommandFrame,
  type ScriptCommandFrame,
} from './script-command-frame.ts';
import {
  readFishDoubleQuotedText,
  readFishSingleQuotedText,
} from './fish-script-quoted-text.ts';
import {
  BACKSLASH,
  COMMENT_START,
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Constants

/**
 Characters that separate words.
 */
const WORD_SEPARATORS: ReadonlySet<string> = new Set([
  '\t',
  ' ',
]);

/**
 Words fish accepts before a command as a connector rather than as a program.
 */
const FISH_CONNECTOR_WORDS: ReadonlySet<string> = new Set([
  'and',
  'or',
]);

//endregion Constants

//region Reads

/**
 Splits fish script source into its simple commands.

 @param source - fish script text

 @returns commands in source order, with their words and offsets

 @example
 ```ts
 fishScriptCommands({ source: 'rm -rf $d\n' });
 ```
 */
function fishScriptCommands({ source, }: { readonly source: string; },): readonly ScriptCommand[] {
  /**
   Commands collected from every nesting level.
   */
  const commands: ScriptCommand[] = [];
  /**
   Frames still being read, outermost first.
   */
  const frames: ScriptCommandFrame[] = [freshScriptCommandFrame({
    contentStart: 0,
    ignoredLeadingWords: FISH_CONNECTOR_WORDS,
  },),];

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
      index = readFishSingleQuotedText({
        source,
        index,
        frame,
      },);
      continue;
    }

    if (frame.quote === DOUBLE_QUOTE) {
      index = readFishDoubleQuotedText({
        source,
        index,
        frame,
        frames,
      },);
      continue;
    }

    if (character === BACKSLASH) {
      if ((next === '\r') && (source.charAt(index + 2,) === '\n')) {
        appendToFrameWord({
          frame,
          sourceText: '\\\r\n',
          valueText: '',
          offset: index,
        },);
        index += '\\\r\n'.length;
        continue;
      }
      if ((next === '\n') || (next.length === 0)) {
        appendToFrameWord({
          frame,
          sourceText: `${BACKSLASH}${next}`,
          valueText: (next.length === 0) ? BACKSLASH : '',
          offset: index,
        },);
        index += 1 + next.length;
        continue;
      }
      appendToFrameWord({
        frame,
        sourceText: `${BACKSLASH}${next}`,
        valueText: next,
        offset: index,
      },);
      index += 2;
      continue;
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
    if (WORD_SEPARATORS.has(character,)) {
      finishScriptWord({ frame, },);
      index += 1;
      continue;
    }
    if ((character === '\r') || (character === '\n')) {
      if ((character === '\r') && (next === '\n'))
        index += 1;
      finishScriptCommand({
        frame,
        commands,
        pipeNext: false,
      },);
      index += 1;
      continue;
    }
    if (character === ';') {
      finishScriptCommand({
        frame,
        commands,
        pipeNext: false,
      },);
      index += 1;
      continue;
    }
    if (character === '|') {
      finishScriptCommand({
        frame,
        commands,
        pipeNext: true,
      },);
      index += 1;
      continue;
    }
    if (character === '&') {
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
        index += 1;
        continue;
      }
      finishScriptCommand({
        frame,
        commands,
        pipeNext: false,
      },);
      index += 1;
      continue;
    }
    if (character === '(') {
      appendToFrameWord({
        frame,
        sourceText: '(',
        valueText: '(',
        offset: index,
      },);
      frames.push(freshScriptCommandFrame({
        contentStart: index + 1,
        ignoredLeadingWords: FISH_CONNECTOR_WORDS,
      },),);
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
         Parent frame whose word keeps the substitution spelling.
         */
        const parent = frames.at(-1,);
        if (parent !== undefined) {
          /**
           Source text between the substitution parentheses.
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

export { fishScriptCommands, };
