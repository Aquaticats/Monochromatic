/**
 Tracks the terminal cursor from recorded output and answers the cursor
 position query `ESC [ 6 n` with its row and column.

 The recording pseudo-terminal has no terminal emulator behind it, so a
 program such as PowerShell's PSReadLine that asks where the cursor stands
 would wait forever without an answer. The tracker reads the control
 sequences a terminal understands far enough to know the cursor position and
 leaves every other sequence untouched.
 */

import {
  clampCoordinate,
} from './terminal-cell-width.ts';
import {
  applyControlSequenceCharacter,
  NO_REPLY,
} from './terminal-cursor-control-sequence.ts';
import {
  createTerminalCursorState,
  moveDown,
  moveUp,
  printCharacter,
  resetControlSequence,
  restoreCursor,
  saveCursor,
} from './terminal-cursor-state.ts';
import {
  BACKSPACE_CODE_POINT,
  BELL_CODE_POINT,
  CARRIAGE_RETURN_CODE_POINT,
  DELETE_CODE_POINT,
  ESCAPE_CODE_POINT,
  FIRST_C1_CONTROL_CODE_POINT,
  FIRST_PRINTABLE_CODE_POINT,
  LINE_FEED_CODE_POINT,
  TAB_CODE_POINT,
} from './terminal-escape-codes.ts';

/**
 Cell size of a tab stop, the terminal convention behind `\t`.
 */
const TAB_STOP_COLUMNS = 8;

/**
 Answerer created by {@link createTerminalCursorAnswerer}.
 */
export type TerminalCursorAnswerer = {
  readonly feed: (text: string) => readonly string[];
};

/**
 Creates a cursor tracker that answers `ESC [ 6 n` queries from the output
 it is fed.

 @param columns - terminal width in cells

 @param rows - terminal height in cells

 @returns answerer whose `feed` returns one reply for each query in the text

 @example
 ```ts
 const answerer = createTerminalCursorAnswerer({ columns: 80, rows: 24 });
 const replies = answerer.feed('prompt$ \u001B[6n');
 ```
 */
export function createTerminalCursorAnswerer({
  columns,
  rows,
}: {
  readonly columns: number;
  readonly rows: number;
},): TerminalCursorAnswerer {
  /**
   Cursor and parser state of this answerer.
   */
  const state = createTerminalCursorState();

  /**
   Feeds one output chunk and collects answers to its cursor queries.

   @param text - output text from the recorded terminal

   @returns one cursor report for each `ESC [ 6 n` in the text

   @example
   ```ts
   const answerer = createTerminalCursorAnswerer({ columns: 80, rows: 24 });
   answerer.feed('\u001B[6n'); // ['\u001B[1;1R']
   ```
   */
  function feed(text: string,): readonly string[] {
    /**
     Cursor reports produced by queries in this chunk.
     */
    const replies: string[] = [];
    for (const character of text) {
      /**
       Code point of the current output character.
       */
      const codePoint = character.codePointAt(0,) ?? 0;
      if (state.state === 'normal') {
        if (codePoint === ESCAPE_CODE_POINT) {
          state.state = 'escape';
          continue;
        }
        if (codePoint === CARRIAGE_RETURN_CODE_POINT) {
          state.column = 0;
          state.pendingWrap = false;
          continue;
        }
        if (codePoint === LINE_FEED_CODE_POINT) {
          moveDown({
            state,
            count: 1,
            rows,
          },);
          continue;
        }
        if (codePoint === BACKSPACE_CODE_POINT) {
          state.column = clampCoordinate({
            value: state.column - 1,
            size: columns,
          },);
          state.pendingWrap = false;
          continue;
        }
        if (codePoint === TAB_CODE_POINT) {
          state.column = clampCoordinate({
            value: (Math.floor(state.column / TAB_STOP_COLUMNS,) + 1) * TAB_STOP_COLUMNS,
            size: columns,
          },);
          state.pendingWrap = false;
          continue;
        }
        /**
         Whether this code point is a control character and prints nothing.
         */
        const isControl = (codePoint < FIRST_PRINTABLE_CODE_POINT)
          || ((codePoint >= DELETE_CODE_POINT) && (codePoint < FIRST_C1_CONTROL_CODE_POINT));
        if (isControl)
          continue;
        printCharacter({
          state,
          codePoint,
          rows,
          columns,
        },);
        continue;
      }
      if (state.state === 'escape') {
        if (character === '[') {
          resetControlSequence(state,);
          state.state = 'csi';
          continue;
        }
        if (character === ']') {
          state.state = 'osc';
          continue;
        }
        /**
         Whether this escape sequence names a character set.
         */
        const opensCharset = (character === '(')
          || (character === ')')
          || (character === '*')
          || (character === '+');
        if (opensCharset) {
          state.state = 'charset';
          continue;
        }
        if (character === '7') {
          saveCursor(state,);
          state.state = 'normal';
          continue;
        }
        if (character === '8') {
          restoreCursor({
            state,
            rows,
            columns,
          },);
          state.state = 'normal';
          continue;
        }
        if (character === 'D') {
          moveDown({
            state,
            count: 1,
            rows,
          },);
          state.state = 'normal';
          continue;
        }
        if (character === 'M') {
          moveUp({
            state,
            count: 1,
            rows,
          },);
          state.state = 'normal';
          continue;
        }
        if (character === 'E') {
          moveDown({
            state,
            count: 1,
            rows,
          },);
          state.column = 0;
          state.state = 'normal';
          continue;
        }
        if (character === 'c') {
          state.row = 0;
          state.column = 0;
          state.pendingWrap = false;
          state.state = 'normal';
          continue;
        }
        state.state = 'normal';
        continue;
      }
      if (state.state === 'osc') {
        if (codePoint === BELL_CODE_POINT) {
          state.state = 'normal';
          continue;
        }
        if (codePoint === ESCAPE_CODE_POINT) {
          state.state = 'osc-escape';
          continue;
        }
        continue;
      }
      if (state.state === 'osc-escape') {
        if (character === '\\') {
          state.state = 'normal';
          continue;
        }
        state.state = codePoint === ESCAPE_CODE_POINT ? 'osc-escape' : 'osc';
        continue;
      }
      if (state.state === 'charset') {
        state.state = 'normal';
        continue;
      }
      /**
       Reply produced by this control sequence character, when any.
       */
      const reply = applyControlSequenceCharacter({
        state,
        character,
        rows,
        columns,
      },);
      if (reply !== NO_REPLY)
        replies.push(reply,);
    }
    return replies;
  }

  return { feed, };
}
