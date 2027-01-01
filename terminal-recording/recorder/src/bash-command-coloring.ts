/**
 Coloring what was typed in a finished bash recording.

 bash prints typed text in one color, while zsh, fish and PowerShell color it
 as it is typed. The recording knows each whole command already, so every
 character gets the color it has in the finished command from the moment it
 appears.

 A typed line is found behind the prompt. A line that differs from what the
 scenario typed, because a program such as `before-enter` changed it, is
 colored as it stands there.
 */

import {
  readLinesOf,
  textsBehindPrompts,
  withoutRowChanges,
  type PrintedCharacter,
} from './bash-read-lines.ts';
import type { CastEvent, } from './cast.ts';
import { recordedShellOf, } from './recorded-shell.ts';
import type { ScenarioStep, } from './scenario.ts';

/**
 What a part of a bash command is, as
 `package/terminal-recording/bash-command-colors` names it.
 */
export type BashCommandPartKind =
  | 'command'
    | 'comment'
    | 'file-descriptor'
    | 'keyword'
    | 'operator'
    | 'option'
    | 'string'
    | 'variable';

/**
 One part of a bash command, with its places counted in characters.
 */
export type BashCommandPart = {
  readonly start: number;
  readonly end: number;
  readonly kind: BashCommandPartKind;
};

/**
 Names the parts of each given bash command, in the same order.
 */
export type BashCommandPartsReader = (
  commands: readonly string[],
) => Promise<readonly (readonly BashCommandPart[])[]>;

/**
 Terminal color parameters for each kind of part. They are the colors the
 start files of the other shells set, so the same command looks alike in every
 shell, and named terminal colors, so a light and a dark theme both fit.
 */
export const BASH_COMMAND_COLORS: Readonly<Record<BashCommandPartKind, string>> = {
  'command': '1;36',
  'comment': '90',
  'file-descriptor': '96',
  'keyword': '1;36',
  'operator': '96',
  'option': '35',
  'string': '33',
  'variable': '92',
};

/**
 Color parameters of a character that keeps bash's own look.
 */
const OWN_LOOK = '';

/**
 One typed line with the color parameters of each of its characters.
 */
type ColoredLine = {
  readonly characters: readonly string[];
  readonly colors: readonly string[];
};

/**
 Joins typed lines into commands. A line that ends in a backslash goes on in
 the next one.

 @param steps - scenario steps in order

 @returns each command as its typed lines
 */
function typedCommandsOf(steps: readonly ScenarioStep[],): readonly (readonly string[])[] {
  /**
   Commands collected so far.
   */
  const commands: string[][] = [];
  /**
   Whether the last typed line goes on in the next one.
   */
  const open = { line: false, };
  for (const step of steps) {
    if (step.kind !== 'type')
      continue;
    if (open.line)
      commands.at(-1,)
        ?.push(step.text,);
    else
      commands.push([step.text,],);
    open.line = step.text
      .endsWith('\\',);
  }
  return commands;
}

/**
 Colors each character of each typed line.

 @param commands - commands as their typed lines

 @param readParts - names the parts of whole commands

 @returns typed lines in order with their colors
 */
async function coloredLinesOf({
  commands,
  readParts,
}: {
  readonly commands: readonly (readonly string[])[];
  readonly readParts: BashCommandPartsReader;
},): Promise<readonly ColoredLine[]> {
  /**
   Parts of each command, read as one text so that a later line keeps its meaning.
   */
  const partsOfCommands = await readParts(commands.map(function joinLines(lines,): string {
    return lines.join('\n',);
  },),);
  return commands.flatMap(function colorCommand(
    lines,
    index,
  ): readonly ColoredLine[] {
    /**
     Characters of the whole command.
     */
    const characters = Array.from(lines.join('\n',),);
    /**
     Color of each character of the whole command.
     */
    const colors = Array.from<string>({ length: characters.length, },)
      .fill(OWN_LOOK,);
    for (const part of partsOfCommands[index] ?? [])
      colors.fill(
        BASH_COMMAND_COLORS[part.kind],
        part.start,
        part.end,
      );
    /**
     Place of the next line in the whole command.
     */
    const next = { start: 0, };
    return lines.map(function colorLine(line,): ColoredLine {
      /**
       Characters of this line.
       */
      const lineCharacters = Array.from(line,);
      /**
       First character of this line in the whole command.
       */
      const { start, } = next;
      next.start = start + lineCharacters.length
        + 1;
      return {
        characters: lineCharacters,
        colors: colors.slice(
          start,
          start + lineCharacters.length,
        ),
      };
    },);
  },);
}

/**
 Finds the typed line that stands at the end of a printed one. The longest one
 counts, because an answer such as `y` that was typed into a program also ends
 a command such as `notify`.

 @param text - prompt and typed text of the printed line

 @param typedLines - typed lines in order

 @param from - place of the first typed line that may still come

 @returns place of the typed line, or -1 when none stands there
 */
function typedLineAtTheEnd({
  text,
  typedLines,
  from,
}: {
  readonly text: string;
  readonly typedLines: readonly ColoredLine[];
  readonly from: number;
},): number {
  /**
   Longest typed line found so far.
   */
  const best = {
    index: -1,
    length: 0,
  };
  for (const [index, { characters, },] of typedLines.entries()) {
    if ((index >= from) && (characters.length > best.length)
      && text.endsWith(characters.join('',),)) {
      best.index = index;
      best.length = characters.length;
    }
  }
  return best.index;
}

/**
 Text that bash's prompt ends with.
 */
const BASH_PROMPT_END = `${recordedShellOf('bash',)
  .promptText} `;

/**
 One line as the terminal shows it, with its colors when a scenario step typed
 it.
 */
type ShownLine = {
  readonly characters: readonly PrintedCharacter[];
  readonly colors?: readonly string[];
};

/**
 Joins printed characters.

 @param characters - printed characters

 @returns their text
 */
function textOf(characters: readonly PrintedCharacter[],): string {
  return characters.map(function characterOf({ character, },): string {
    return character;
  },)
    .join('',);
}

/**
 Whether a text holds only what a reader sees.

 @param text - text of a shown line

 @returns whether every character is a visible one
 */
function isPlainText(text: string,): boolean {
  return (text !== '')
    && Array.from(text,)
      .every(function isVisible(character,): boolean {
        return character >= ' ';
      },);
}

/**
 Finds every line a viewer reads behind a prompt, and the later lines of a
 command that ends its row with a backslash.

 @param events - recording events

 @param typedLines - typed lines in order with their colors

 @returns shown lines in order
 */
function shownLinesOf({
  events,
  typedLines,
}: {
  readonly events: readonly CastEvent[];
  readonly typedLines: readonly ColoredLine[];
},): readonly ShownLine[] {
  /**
   Typed line expected next.
   */
  const expected = { index: 0, };
  return readLinesOf(events,)
    .flatMap(function linesOf(readLine,): readonly ShownLine[] {
    /**
     Texts behind the prompts of this read line.
     */
      const behindPrompts = textsBehindPrompts({
        line: readLine,
        prompt: BASH_PROMPT_END,
      },);
    /**
     The whole read line, for one that goes on after a backslash and has no prompt.
     */
      const printed = withoutRowChanges(readLine,);
    /**
     Lines found, and the typed line that comes after them.
     */
      const after = { index: expected.index, };
    /**
     Lines of this read line.
     */
      const lines = (behindPrompts.length === 0 ? [printed,] : behindPrompts)
        .flatMap(function lineOf(characters,): readonly ShownLine[] {
        /**
         Text of the line, compared with what the scenario typed.
         */
          const text = textOf(characters,);
        /**
         Place of the typed line that stands at the end of this one.
         */
          const found = typedLineAtTheEnd({
            text,
            typedLines,
            from: expected.index,
          },);
        /**
         The typed line itself.
         */
          const typedLine = typedLines[found];
          if ((typedLine !== undefined)
            && ((behindPrompts.length === 0) || (typedLine.characters
              .length
              === characters.length))) {
            after.index = found + 1;
            return [{
              characters: characters.slice(-typedLine.characters
                .length,),
              colors: typedLine.colors,
            },];
          }
          return (behindPrompts.length > 0) && isPlainText(text,) ? [{ characters, },] : [];
        },);
      expected.index = after.index;
      return lines;
    },);
}

/**
 Colors what was typed in a finished bash recording. A line that was recalled
 or edited with other keys is colored as it stands in the end.

 @param events - recording events

 @param steps - scenario steps that typed the commands

 @param readParts - names the parts of whole commands

 @returns events with the same text and times, and the typed text in color

 @example
 ```ts
 const colored = await colorTypedBashCommands({ events: cast.events, steps: scenario.steps, readParts });
 ```
 */
export async function colorTypedBashCommands({
  events,
  steps,
  readParts,
}: {
  readonly events: readonly CastEvent[];
  readonly steps: readonly ScenarioStep[];
  readonly readParts: BashCommandPartsReader;
},): Promise<readonly CastEvent[]> {
  /**
   Typed lines in order with their colors.
   */
  const typedLines = await coloredLinesOf({
    commands: typedCommandsOf(steps,),
    readParts,
  },);
  /**
   Shown lines with the colors a typed line gives them, or without any yet.
   */
  const shownLines = shownLinesOf({
    events,
    typedLines,
  },);
  /**
   Shown lines that no scenario step typed.
   */
  const changedLines = shownLines.filter(function isChanged({ colors, },): boolean {
    return colors === undefined;
  },);
  /**
   Colors of those lines.
   */
  const colorsOfChanged = await coloredLinesOf({
    commands: changedLines.map(function onlyLine({ characters, },): readonly string[] {
      return [textOf(characters,),];
    },),
    readParts,
  },);
  /**
   Color of each colored character by its event and its place there.
   */
  const colorsByEvent = new Map<number, Map<number, string>>();
  for (const shownLine of shownLines) {
    /**
     Color of each character of this line.
     */
    const lineColors = shownLine.colors
      ?? colorsOfChanged[changedLines.indexOf(shownLine,)]
        ?.colors
      ?? [];
    for (const [index, place,] of shownLine.characters
      .entries()) {
      /**
       Color of this character, when it has one.
       */
      const color = lineColors[index];
      if ((color === undefined) || (color === OWN_LOOK))
        continue;
      /**
       Colors of the event this character stands in.
       */
      const colors = colorsByEvent.get(place.event,) ?? new Map<number, string>();
      colors.set(
        place.at,
        color,
      );
      colorsByEvent.set(
        place.event,
        colors,
      );
    }
  }
  return events.map(function colorEvent(
    event,
    index,
  ): CastEvent {
    /**
     Colors of this event's characters.
     */
    const colors = colorsByEvent.get(index,);
    if (colors === undefined)
      return event;
    /**
     Pieces of the colored text.
     */
    const pieces: string[] = [];
    for (let at = 0; at
      < event.data
        .length;) {
      /**
       Whole character standing here.
       */
      const character = String.fromCodePoint(event.data
        .codePointAt(at,)
        ?? 0,);
      /**
       Its color, when it has one.
       */
      const color = colors.get(at,);
      pieces.push(color === undefined ? character : `\u001B[${color}m${character}\u001B[0m`,);
      at += character.length;
    }
    return {
      ...event,
      data: pieces.join('',),
    };
  },);
}
