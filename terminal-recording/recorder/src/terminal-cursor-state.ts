/**
 The cursor state of the terminal tracker and the movements that change it.

 A terminal keeps a row and a column, the wrapping position after the last
 column, a saved position and the parameters of the control sequence being
 read. These functions update that state for cursor moves, printed
 characters and saved positions.
 */

import {
  characterColumns,
  clampCoordinate,
} from './terminal-cell-width.ts';

/**
 Parser mode of the control sequence reader.
 */
export type TerminalParserMode = 'normal' | 'escape' | 'csi' | 'osc' | 'osc-escape' | 'charset';

/**
 Cursor and parser state of one terminal tracker.
 */
export type TerminalCursorState = {
  row: number;
  column: number;
  pendingWrap: boolean;
  savedRow: number;
  savedColumn: number;
  savedPendingWrap: boolean;
  state: TerminalParserMode;
  csiPrivate: boolean;
  csiFirst: number;
  csiSecond: number;
  csiParameter: number;
  csiIntermediate: boolean;
};

/**
 Creates a cursor state at the top left of the terminal.

 @returns fresh cursor and parser state

 @example
 ```ts
 const state = createTerminalCursorState();
 ```
 */
export function createTerminalCursorState(): TerminalCursorState {
  return {
    row: 0,
    column: 0,
    pendingWrap: false,
    savedRow: 0,
    savedColumn: 0,
    savedPendingWrap: false,
    state: 'normal',
    csiPrivate: false,
    csiFirst: 0,
    csiSecond: 0,
    csiParameter: 0,
    csiIntermediate: false,
  };
}

/**
 Resets the parameters of the next control sequence.

 @param state - cursor state to reset

 @example
 ```ts
 resetControlSequence(state);
 ```
 */
export function resetControlSequence(state: TerminalCursorState,): void {
  state.csiPrivate = false;
  state.csiFirst = 0;
  state.csiSecond = 0;
  state.csiParameter = 0;
  state.csiIntermediate = false;
}

/**
 Moves the cursor down by rows, clamped at the bottom.

 @param state - cursor state to move

 @param count - rows to move down

 @param rows - terminal height in cells

 @example
 ```ts
 moveDown({ state, count: 1, rows: 24 });
 ```
 */
export function moveDown({
  state,
  count,
  rows,
}: {
  readonly state: TerminalCursorState;
  readonly count: number;
  readonly rows: number;
},): void {
  state.row = clampCoordinate({
    value: state.row + count,
    size: rows,
  },);
  state.pendingWrap = false;
}

/**
 Moves the cursor up by rows, clamped at the top.

 @param state - cursor state to move

 @param count - rows to move up

 @param rows - terminal height in cells

 @example
 ```ts
 moveUp({ state, count: 1, rows: 24 });
 ```
 */
export function moveUp({
  state,
  count,
  rows,
}: {
  readonly state: TerminalCursorState;
  readonly count: number;
  readonly rows: number;
},): void {
  state.row = clampCoordinate({
    value: state.row - count,
    size: rows,
  },);
  state.pendingWrap = false;
}

/**
 Moves the cursor right by columns, clamped at the right edge.

 @param state - cursor state to move

 @param count - columns to move right

 @param columns - terminal width in cells

 @example
 ```ts
 moveRight({ state, count: 1, columns: 80 });
 ```
 */
export function moveRight({
  state,
  count,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly count: number;
  readonly columns: number;
},): void {
  state.column = clampCoordinate({
    value: state.column + count,
    size: columns,
  },);
  state.pendingWrap = false;
}

/**
 Moves the cursor left by columns, clamped at the left edge.

 @param state - cursor state to move

 @param count - columns to move left

 @param columns - terminal width in cells

 @example
 ```ts
 moveLeft({ state, count: 1, columns: 80 });
 ```
 */
export function moveLeft({
  state,
  count,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly count: number;
  readonly columns: number;
},): void {
  state.column = clampCoordinate({
    value: state.column - count,
    size: columns,
  },);
  state.pendingWrap = false;
}

/**
 Saves the cursor position and wrapping state.

 @param state - cursor state to save

 @example
 ```ts
 saveCursor(state);
 ```
 */
export function saveCursor(state: TerminalCursorState,): void {
  state.savedRow = state.row;
  state.savedColumn = state.column;
  state.savedPendingWrap = state.pendingWrap;
}

/**
 Restores the saved cursor position and wrapping state.

 @param state - cursor state to restore

 @param rows - terminal height in cells

 @param columns - terminal width in cells

 @example
 ```ts
 restoreCursor({ state, rows: 24, columns: 80 });
 ```
 */
export function restoreCursor({
  state,
  rows,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly rows: number;
  readonly columns: number;
},): void {
  state.row = clampCoordinate({
    value: state.savedRow,
    size: rows,
  },);
  state.column = clampCoordinate({
    value: state.savedColumn,
    size: columns,
  },);
  state.pendingWrap = state.savedPendingWrap;
}

/**
 Advances the cursor for one printed character.

 @param state - cursor state to advance

 @param codePoint - Unicode code point of the character

 @param rows - terminal height in cells

 @param columns - terminal width in cells

 @example
 ```ts
 printCharacter({ state, codePoint: 0x61, rows: 24, columns: 80 });
 ```
 */
export function printCharacter({
  state,
  codePoint,
  rows,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly codePoint: number;
  readonly rows: number;
  readonly columns: number;
},): void {
  /**
   Cell width the terminal gives this character.
   */
  const width = characterColumns(codePoint,);
  if (state.pendingWrap) {
    state.row = clampCoordinate({
      value: state.row + 1,
      size: rows,
    },);
    state.column = 0;
    state.pendingWrap = false;
  }
  if ((width === 2) && (state.column === (columns > 0 ? columns - 1 : 0))) {
    state.row = clampCoordinate({
      value: state.row + 1,
      size: rows,
    },);
    state.column = 0;
  }
  /**
   Column the cursor reaches after printing this character.
   */
  const next = state.column + width;
  if (next >= columns) {
    state.column = columns > 0 ? columns - 1 : 0;
    state.pendingWrap = true;
  }
  else state.column = next;
}

/**
 Builds the reply that reports the current cursor position.

 @param state - cursor state to report

 @returns `ESC [ row ; column R` with one-based coordinates

 @example
 ```ts
 cursorReport(state); // '\u001B[1;1R'
 ```
 */
export function cursorReport(state: Readonly<TerminalCursorState>,): string {
  return `\u001B[${String(state.row + 1,)};${String(state.column + 1,)}R`;
}
