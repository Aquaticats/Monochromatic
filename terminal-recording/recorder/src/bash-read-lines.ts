/**
 Finding what bash printed while it read each line of a recording.

 bash turns bracketed paste on before each prompt and off when Enter is
 pressed. What stands between the two is the prompt followed by the typed text.
 Text a prompt program paints between saving and restoring the cursor stands
 elsewhere on the screen and is passed over.
 */

import type { CastEvent, } from './cast.ts';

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
 Sequence that erases the row from the cursor on. It is kept among the printed
 characters, because it says which of them are gone.
 */
const ROW_ERASED = '\u001B[K';

/**
 Character that moves the cursor one place back.
 */
const CURSOR_BACK = '\b';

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
export type PrintedCharacter = {
  readonly character: string;
  readonly event: number;
  readonly at: number;
};

/**
 Collects the characters bash printed while it read each line.

 @param events - recording events

 @returns printed characters of each read line, prompt included

 @example
 ```ts
 const [firstLine,] = readLinesOf(cast.events);
 ```
 */
export function readLinesOf(events: readonly CastEvent[],): readonly (readonly PrintedCharacter[])[] {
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
        else if ((sequence === ROW_ERASED) && (!state.elsewhere))
          state.line
            ?.push({
              character: sequence,
              event,
              at,
            },);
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

 @example
 ```ts
 const printed = withoutRowChanges(readLine);
 ```
 */
export function withoutRowChanges(line: readonly PrintedCharacter[],): readonly PrintedCharacter[] {
  return line.filter(function isText(
    { character, },
    index,
  ): boolean {
    return (character !== '\r') && (character !== '\n')
      && (character !== ROW_ERASED)
      && (!((character === ' ') && (line[index + 1]
        ?.character
        === '\r')));
  },);
}

/**
 Finds each text that stands behind a prompt in one read line. A program that
 changes the typed line, such as `before-enter`, prints the prompt again with
 the new line behind it, so there may be several. Text that Backspace took away
 is left out.

 @param line - printed characters of one read line

 @param prompt - text the prompt ends with

 @returns characters behind each prompt, without what goes on at the next row

 @example
 ```ts
 const [typed, rewritten,] = textsBehindPrompts({ line, prompt: 'ba ❯ ' });
 ```
 */
export function textsBehindPrompts({
  line,
  prompt,
}: {
  readonly line: readonly PrintedCharacter[];
  readonly prompt: string;
},): readonly (readonly PrintedCharacter[])[] {
  /**
   Characters of the prompt's end.
   */
  const promptCharacters = Array.from(prompt,);
  /**
   Texts whose row ended.
   */
  const texts: PrintedCharacter[][] = [];
  /**
   Text being read, once a prompt was seen, and where the cursor stands in it.
   */
  const open: {
    text?: PrintedCharacter[];
    cursor: number
  } = { cursor: 0, };
  for (const [index, printed,] of line.entries()) {
    if (open.text !== undefined) {
      /**
       Character after this one.
       */
      const next = line[index + 1]
        ?.character;
      if ((printed.character === '\r') && (open.text
        .at(-1,)
        ?.character
        === ' ')
        && (next !== undefined)
        && (next !== '\r')
        && (next !== '\n')
        && (next !== ROW_ERASED)) {
        // A blank and a carriage return only go on at the start of the next row.
        open.text
          .pop();
        open.cursor = open.text
          .length;
        continue;
      }
      if (printed.character === CURSOR_BACK) {
        open.cursor = Math.max(
          0,
          open.cursor - 1,
        );
        continue;
      }
      if (printed.character === ROW_ERASED) {
        open.text
          .splice(open.cursor,);
        continue;
      }
      if ((printed.character !== '\r') && (printed.character !== '\n')) {
        open.text[open.cursor] = printed;
        open.cursor += 1;
        continue;
      }
      delete open.text;
    }
    if (promptCharacters.every(function standsHere(
      character,
      place,
    ): boolean {
      return line[((index + 1) - promptCharacters.length) + place]
        ?.character
        === character;
    },)) {
      open.text = [];
      open.cursor = 0;
      texts.push(open.text,);
    }
  }
  return texts;
}
