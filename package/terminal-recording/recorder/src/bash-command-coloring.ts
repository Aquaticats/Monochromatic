/**
 Coloring what was typed in a finished bash recording.

 bash prints typed text in one color, while zsh, fish and PowerShell color it
 as it is typed. The recording knows each whole command already, so every
 character gets the color it has in the finished command from the moment it
 appears.

 bash turns bracketed paste on before each prompt and off when Enter is
 pressed. What stands between the two is the prompt followed by the typed text,
 so a typed line is found at the end of it. Text a prompt program paints
 between saving and restoring the cursor stands elsewhere on the screen and is
 passed over.
 */

import type { CastEvent, } from './cast.ts';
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
 Sequence with which bash opens the reading of a line.
 */
const LINE_READING_STARTS = '\u001B[?2004h';

/**
 Sequence with which bash ends it.
 */
const LINE_READING_ENDS = '\u001B[?2004l';

/**
 Sequence that saves the cursor before text is painted elsewhere.
 */
const CURSOR_SAVED = '\u001B7';

/**
 Sequence that puts the cursor back.
 */
const CURSOR_RESTORED = '\u001B8';

/**
 Character that starts every control sequence.
 */
const ESCAPE = '\u001B';

/**
 Character that ends a terminal title.
 */
const BELL = '\u0007';

/**
 Length of an escape with one character behind it.
 */
const SHORT_SEQUENCE_LENGTH = 2;

/**
 Finds the control sequence that starts at a place of a text.

 @param text - terminal output

 @param at - place to look at

 @returns the sequence, or empty text when an ordinary character stands there
 */
function controlSequenceAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): string {
  if (text[at] !== ESCAPE)
    return '';
  /**
   Character that says which kind of sequence it is.
   */
  const kind = text[at + 1];
  if ((kind !== '[') && (kind !== ']')) {
    return text.slice(
      at,
      at + SHORT_SEQUENCE_LENGTH,
    );
  }
  for (let end = at + SHORT_SEQUENCE_LENGTH; end < text.length; end += 1) {
    /**
     Character that may end the sequence.
     */
    const character = text[end] ?? '';
    if ((kind === ']') ? (character === BELL) : ((character >= '@') && (character <= '~'))) {
      return text.slice(
        at,
        end + 1,
      );
    }
  }
  return text.slice(at,);
}

/**
 One printed character and where it stands in the recording.
 */
type PrintedCharacter = {
  readonly character: string;
  readonly event: number;
  readonly at: number;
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
 Collects the characters bash printed while it read each line.

 @param events - recording events

 @returns printed characters of each read line, prompt included
 */
function readLinesOf(events: readonly CastEvent[],): readonly (readonly PrintedCharacter[])[] {
  /**
   Lines whose reading ended.
   */
  const lines: PrintedCharacter[][] = [];
  /**
   Line being read, and whether the cursor stands elsewhere.
   */
  const state: {
    line?: PrintedCharacter[];
    elsewhere: boolean;
  } = { elsewhere: false, };
  for (const [event, {
    code,
    data,
  },] of events.entries()) {
    if (code !== 'o')
      continue;
    for (let at = 0; at < data.length;) {
      /**
       Control sequence standing here, or empty text.
       */
      const sequence = controlSequenceAt({
        text: data,
        at,
      },);
      if (sequence !== '') {
        if (sequence === LINE_READING_STARTS)
          state.line = [];
        else if ((sequence === LINE_READING_ENDS) && (state.line !== undefined)) {
          lines.push(state.line,);
          delete state.line;
        }
        else if (sequence === CURSOR_SAVED)
          state.elsewhere = true;
        else if (sequence === CURSOR_RESTORED)
          state.elsewhere = false;
        at += sequence.length;
        continue;
      }
      /**
       Whole character standing here, also when it takes two code units.
       */
      const character = String.fromCodePoint(data.codePointAt(at,) ?? 0,);
      if (!state.elsewhere)
        state.line
          ?.push({
            character,
            event,
            at,
          },);
      at += character.length;
    }
  }
  return lines;
}

/**
 Removes what bash prints to go on at the start of the next screen row, a
 blank and a carriage return, and the line end of Enter.

 @param line - printed characters of one read line

 @returns prompt and typed characters
 */
function withoutRowChanges(line: readonly PrintedCharacter[],): readonly PrintedCharacter[] {
  return line.filter(function isText(
    { character, },
    index,
  ): boolean {
    return (character !== '\r') && (character !== '\n')
      && (!((character === ' ') && (line[index + 1]
        ?.character
        === '\r')));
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
 Colors what was typed in a finished bash recording.

 A line that was not typed as the scenario says, such as one recalled with the
 Up key, keeps bash's own look.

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
   Color of each colored character by its event and its place there.
   */
  const colorsByEvent = new Map<number, Map<number, string>>();
  /**
   Typed line expected next.
   */
  const expected = { index: 0, };
  for (const readLine of readLinesOf(events,)) {
    /**
     Prompt and typed text of this line.
     */
    const printed = withoutRowChanges(readLine,);
    /**
     Text of the line, compared with what the scenario typed.
     */
    const text = printed.map(function characterOf({ character, },): string {
      return character;
    },)
      .join('',);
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
    if (typedLine === undefined)
      continue;
    expected.index = found + 1;
    for (const [index, place,] of printed.slice(-typedLine.characters
      .length,)
      .entries()) {
      /**
       Color of this character, when it has one.
       */
      const color = typedLine.colors[index];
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
