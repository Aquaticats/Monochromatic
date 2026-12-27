/**
 Tracks the terminal cursor from recorded output and answers the cursor
 position query `ESC [ 6 n` with its row and column.

 The recording pseudo-terminal has no terminal emulator behind it, so a
 program such as PowerShell's PSReadLine that asks where the cursor stands
 would wait forever without an answer. The tracker reads the control
 sequences a terminal understands far enough to know the cursor position and
 leaves every other sequence untouched.
 */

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
 Whether a code point is drawn in two terminal columns.

 @param codePoint - Unicode code point of one printed character

 @returns 2 for a wide character, otherwise 1

 @example
 ```ts
 characterColumns('a'.codePointAt(0) ?? 0); // 1
 ```
 */
function characterColumns(codePoint: number,): number {
  if (
    ((codePoint >= 0x1100) && (codePoint <= 0x115f))
    || ((codePoint >= 0x2e80) && (codePoint <= 0xa4cf))
    || ((codePoint >= 0xac00) && (codePoint <= 0xd7a3))
    || ((codePoint >= 0xf900) && (codePoint <= 0xfaff))
    || ((codePoint >= 0xfe10) && (codePoint <= 0xfe19))
    || ((codePoint >= 0xfe30) && (codePoint <= 0xfe6f))
    || ((codePoint >= 0xff00) && (codePoint <= 0xff60))
    || ((codePoint >= 0xffe0) && (codePoint <= 0xffe6))
    || ((codePoint >= 0x1f300) && (codePoint <= 0x1faff))
    || ((codePoint >= 0x20000) && (codePoint <= 0x3fffd))
  )
    return 2;
  return 1;
}

/**
 Clamps a cursor row or column to the terminal's own range.

 @param value - candidate coordinate

 @param size - number of cells in that direction

 @returns coordinate from zero to `size - 1`

 @example
 ```ts
 clampCoordinate(-1, 24); // 0
 ```
 */
function clampCoordinate(value: number, size: number,): number {
  const last = Math.max(0, size - 1,);
  if (value < 0)
    return 0;
  if (value > last)
    return last;
  return value;
}

/**
 Creates a cursor tracker that answers `ESC [ 6 n` queries from the output
 it is fed.

 @param columns - terminal width in cells

 @param rows - terminal height in cells

 @returns answerer whose `feed` returns one reply for each query in the text

 @example
 ```ts
 const answerer = createTerminalCursorAnswerer({ columns: 80, rows: 24 });
 const replies = answerer.feed('prompt$ \u001b[6n');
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
   Cursor row counted from zero at the top.
   */
  let row = 0;
  /**
   Cursor column counted from zero at the left.
   */
  let column = 0;
  /**
   Whether the last printed character filled the row and the next one wraps.
   */
  let pendingWrap = false;
  /**
   Saved cursor row for `ESC 7` and `ESC [ s`.
   */
  let savedRow = 0;
  /**
   Saved cursor column for `ESC 7` and `ESC [ s`.
   */
  let savedColumn = 0;
  /**
   Saved wrapping state beside the saved cursor coordinates.
   */
  let savedPendingWrap = false;
  /**
   Parser state: `normal`, `escape`, `csi`, `osc`, `osc-escape` or
   `charset`.
   */
  let state = 'normal';
  /**
   Whether the current control sequence carries private `?` parameters.
   */
  let csiPrivate = false;
  /**
   First numeric parameter of the current control sequence.
   */
  let csiFirst = 0;
  /**
   Second numeric parameter of the current control sequence.
   */
  let csiSecond = 0;
  /**
   Parameter position the next digit belongs to.
   */
  let csiParameter = 0;
  /**
   Whether the current control sequence had an intermediate byte.
   */
  let csiIntermediate = false;

  /**
   Resets the parameters of the next control sequence.
   */
  function resetControlSequence(): void {
    csiPrivate = false;
    csiFirst = 0;
    csiSecond = 0;
    csiParameter = 0;
    csiIntermediate = false;
  }

  /**
   Returns a control sequence parameter, where zero means the default of
   one.

   @param value - parsed parameter or zero when absent

   @returns the parameter, or one when absent

   @example
   ```ts
   parameterOrOne(0); // 1
   ```
   */
  function parameterOrOne(value: number,): number {
    return value === 0 ? 1 : value;
  }

  /**
   Moves the cursor down by rows, clamped at the bottom.

   @param count - rows to move down

   @example
   ```ts
   moveDown(1);
   ```
   */
  function moveDown(count: number,): void {
    row = clampCoordinate(row + count, rows,);
    pendingWrap = false;
  }

  /**
   Moves the cursor up by rows, clamped at the top.

   @param count - rows to move up

   @example
   ```ts
   moveUp(1);
   ```
   */
  function moveUp(count: number,): void {
    row = clampCoordinate(row - count, rows,);
    pendingWrap = false;
  }

  /**
   Moves the cursor right by columns, clamped at the right edge.

   @param count - columns to move right

   @example
   ```ts
   moveRight(1);
   ```
   */
  function moveRight(count: number,): void {
    column = clampCoordinate(column + count, columns,);
    pendingWrap = false;
  }

  /**
   Moves the cursor left by columns, clamped at the left edge.

   @param count - columns to move left

   @example
   ```ts
   moveLeft(1);
   ```
   */
  function moveLeft(count: number,): void {
    column = clampCoordinate(column - count, columns,);
    pendingWrap = false;
  }

  /**
   Saves the cursor position and wrapping state.

   @example
   ```ts
   saveCursor();
   ```
   */
  function saveCursor(): void {
    savedRow = row;
    savedColumn = column;
    savedPendingWrap = pendingWrap;
  }

  /**
   Restores the saved cursor position and wrapping state.

   @example
   ```ts
   restoreCursor();
   ```
   */
  function restoreCursor(): void {
    row = clampCoordinate(savedRow, rows,);
    column = clampCoordinate(savedColumn, columns,);
    pendingWrap = savedPendingWrap;
  }

  /**
   Advances the cursor for one printed character.

   @param codePoint - Unicode code point of the character

   @example
   ```ts
   printCharacter(0x61);
   ```
   */
  function printCharacter(codePoint: number,): void {
    const width = characterColumns(codePoint,);
    if (pendingWrap) {
      row = clampCoordinate(row + 1, rows,);
      column = 0;
      pendingWrap = false;
    }
    if ((width === 2) && (column === Math.max(0, columns - 1,))) {
      row = clampCoordinate(row + 1, rows,);
      column = 0;
    }
    const next = column + width;
    if (next >= columns) {
      column = Math.max(0, columns - 1,);
      pendingWrap = true;
    }
    else column = next;
  }

  /**
   Builds the reply that reports the current cursor position.

   @returns `ESC [ row ; column R` with one-based coordinates

   @example
   ```ts
   cursorReport(); // '\u001b[1;1R'
   ```
   */
  function cursorReport(): string {
    return `\u001b[${String(row + 1,)};${String(column + 1,)}R`;
  }

  /**
   Applies the final byte of a CSI sequence to the cursor state.

   @param final - final byte character of the control sequence

   @returns reply text when the sequence asked for the cursor position,
     absent for every other sequence

   @example
   ```ts
   applyControlSequence('H');
   ```
   */
  function applyControlSequence(final: string,): string | undefined {
    if (csiIntermediate || csiPrivate)
      return undefined;
    if ((final === 'H') || (final === 'f')) {
      row = clampCoordinate(parameterOrOne(csiFirst,) - 1, rows,);
      column = clampCoordinate(parameterOrOne(csiSecond,) - 1, columns,);
      pendingWrap = false;
      return undefined;
    }
    if (final === 'A') {
      moveUp(parameterOrOne(csiFirst,),);
      return undefined;
    }
    if (final === 'B') {
      moveDown(parameterOrOne(csiFirst,),);
      return undefined;
    }
    if ((final === 'C') || (final === 'a')) {
      moveRight(parameterOrOne(csiFirst,),);
      return undefined;
    }
    if (final === 'D') {
      moveLeft(parameterOrOne(csiFirst,),);
      return undefined;
    }
    if ((final === 'G') || (final === '`')) {
      column = clampCoordinate(parameterOrOne(csiFirst,) - 1, columns,);
      pendingWrap = false;
      return undefined;
    }
    if (final === 'd') {
      row = clampCoordinate(parameterOrOne(csiFirst,) - 1, rows,);
      pendingWrap = false;
      return undefined;
    }
    if (final === 'E') {
      row = clampCoordinate(row + parameterOrOne(csiFirst,), rows,);
      column = 0;
      pendingWrap = false;
      return undefined;
    }
    if (final === 'e') {
      moveDown(parameterOrOne(csiFirst,),);
      return undefined;
    }
    if (final === 'F') {
      row = clampCoordinate(row - parameterOrOne(csiFirst,), rows,);
      column = 0;
      pendingWrap = false;
      return undefined;
    }
    if (final === 's') {
      saveCursor();
      return undefined;
    }
    if (final === 'u') {
      restoreCursor();
      return undefined;
    }
    if ((final === 'n') && (csiFirst === 6))
      return cursorReport();
    return undefined;
  }

  /**
   Applies one control sequence byte while the parser is in a CSI sequence.

   @param character - one character of the control sequence

   @returns reply text for a completed query, otherwise undefined

   @example
   ```ts
   applyControlSequenceCharacter('6');
   ```
   */
  function applyControlSequenceCharacter(character: string,): string | undefined {
    const codePoint = character.codePointAt(0,) ?? 0;
    if (codePoint === 0x1b) {
      state = 'escape';
      return undefined;
    }
    if ((codePoint >= 0x40) && (codePoint <= 0x7e)) {
      const action = applyControlSequence(character,);
      state = 'normal';
      return action;
    }
    if ((codePoint >= 0x20) && (codePoint <= 0x2f)) {
      csiIntermediate = true;
      return undefined;
    }
    if (codePoint === 0x3f) {
      csiPrivate = true;
      return undefined;
    }
    if ((codePoint >= 0x30) && (codePoint <= 0x39)) {
      const digit = codePoint - 0x30;
      if (csiParameter === 0)
        csiFirst = (csiFirst * 10) + digit;
      else if (csiParameter === 1)
        csiSecond = (csiSecond * 10) + digit;
      return undefined;
    }
    if (codePoint === 0x3b) {
      csiParameter += 1;
      return undefined;
    }
    return undefined;
  }

  /**
   Feeds one output chunk and collects answers to its cursor queries.

   @param text - output text from the recorded terminal

   @returns one cursor report for each `ESC [ 6 n` in the text

   @example
   ```ts
   const answerer = createTerminalCursorAnswerer({ columns: 80, rows: 24 });
   answerer.feed('\u001b[6n'); // ['\u001b[1;1R']
   ```
   */
  function feed(text: string,): readonly string[] {
    const replies: string[] = [];
    for (const character of text) {
      const codePoint = character.codePointAt(0,) ?? 0;
      if (state === 'normal') {
        if (codePoint === 0x1b) {
          state = 'escape';
          continue;
        }
        if (codePoint === 0x0d) {
          column = 0;
          pendingWrap = false;
          continue;
        }
        if (codePoint === 0x0a) {
          moveDown(1,);
          continue;
        }
        if (codePoint === 0x08) {
          column = clampCoordinate(column - 1, columns,);
          pendingWrap = false;
          continue;
        }
        if (codePoint === 0x09) {
          const nextStop = ((Math.floor(column / TAB_STOP_COLUMNS,) + 1) * TAB_STOP_COLUMNS);
          column = clampCoordinate(nextStop, columns,);
          pendingWrap = false;
          continue;
        }
        if (codePoint < 0x20 || ((codePoint >= 0x7f) && (codePoint < 0xa0)))
          continue;
        printCharacter(codePoint,);
        continue;
      }
      if (state === 'escape') {
        if (character === '[') {
          resetControlSequence();
          state = 'csi';
          continue;
        }
        if (character === ']') {
          state = 'osc';
          continue;
        }
        if ((character === '(') || (character === ')') || (character === '*') || (character === '+')) {
          state = 'charset';
          continue;
        }
        if (character === '7') {
          saveCursor();
          state = 'normal';
          continue;
        }
        if (character === '8') {
          restoreCursor();
          state = 'normal';
          continue;
        }
        if (character === 'D') {
          moveDown(1,);
          state = 'normal';
          continue;
        }
        if (character === 'M') {
          moveUp(1,);
          state = 'normal';
          continue;
        }
        if (character === 'E') {
          moveDown(1,);
          column = 0;
          state = 'normal';
          continue;
        }
        if (character === 'c') {
          row = 0;
          column = 0;
          pendingWrap = false;
          state = 'normal';
          continue;
        }
        state = 'normal';
        continue;
      }
      if (state === 'osc') {
        if (codePoint === 0x07) {
          state = 'normal';
          continue;
        }
        if (codePoint === 0x1b) {
          state = 'osc-escape';
          continue;
        }
        continue;
      }
      if (state === 'osc-escape') {
        if (character === '\\') {
          state = 'normal';
          continue;
        }
        state = codePoint === 0x1b ? 'osc-escape' : 'osc';
        continue;
      }
      if (state === 'charset') {
        state = 'normal';
        continue;
      }
      const reply = applyControlSequenceCharacter(character,);
      if (reply !== undefined)
        replies.push(reply,);
    }
    return replies;
  }

  return { feed, };
}
