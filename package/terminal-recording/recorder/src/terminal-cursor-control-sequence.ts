/**
 Applies one CSI control sequence or one of its bytes to the cursor state.

 These are the control sequences a terminal uses for cursor movement,
 position queries, saved positions and private modes.
 */

import {
  clampCoordinate,
} from './terminal-cell-width.ts';
import {
  cursorReport,
  moveDown,
  moveLeft,
  moveRight,
  moveUp,
  restoreCursor,
  saveCursor,
  type TerminalCursorState,
} from './terminal-cursor-state.ts';
import {
  CURSOR_POSITION_QUERY_PARAMETER,
  ESCAPE_CODE_POINT,
  FIRST_CONTROL_FINAL_CODE_POINT,
  FIRST_CONTROL_INTERMEDIATE_CODE_POINT,
  FIRST_DIGIT_CODE_POINT,
  LAST_CONTROL_FINAL_CODE_POINT,
  LAST_CONTROL_INTERMEDIATE_CODE_POINT,
  LAST_DIGIT_CODE_POINT,
  PARAMETER_SEPARATOR_CODE_POINT,
  PRIVATE_PARAMETER_CODE_POINT,
} from './terminal-escape-codes.ts';

/**
 Marker a control sequence function returns when the sequence needs no reply.
 */
export const NO_REPLY: unique symbol = Symbol(
  'control sequence carried no CSI 6 n query so no reply follows',
);

/**
 Returns a control sequence parameter, where zero means the default of one.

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
 Applies the final byte of a CSI sequence to the cursor state.

 @param state - cursor state to update

 @param final - final byte character of the control sequence

 @param rows - terminal height in cells

 @param columns - terminal width in cells

 @returns reply text when the sequence asked for the cursor position,
   otherwise {@link NO_REPLY}

 @example
 ```ts
 applyControlSequence({ state, final: 'H', rows: 24, columns: 80 });
 ```
 */
export function applyControlSequence({
  state,
  final,
  rows,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly final: string;
  readonly rows: number;
  readonly columns: number;
},): string | typeof NO_REPLY {
  if (state.csiIntermediate || state.csiPrivate)
    return NO_REPLY;
  if ((final === 'H') || (final === 'f')) {
    state.row = clampCoordinate({
      value: parameterOrOne(state.csiFirst,) - 1,
      size: rows,
    },);
    state.column = clampCoordinate({
      value: parameterOrOne(state.csiSecond,) - 1,
      size: columns,
    },);
    state.pendingWrap = false;
    return NO_REPLY;
  }
  if (final === 'A') {
    moveUp({
      state,
      count: parameterOrOne(state.csiFirst,),
      rows,
    },);
    return NO_REPLY;
  }
  if (final === 'B') {
    moveDown({
      state,
      count: parameterOrOne(state.csiFirst,),
      rows,
    },);
    return NO_REPLY;
  }
  if ((final === 'C') || (final === 'a')) {
    moveRight({
      state,
      count: parameterOrOne(state.csiFirst,),
      columns,
    },);
    return NO_REPLY;
  }
  if (final === 'D') {
    moveLeft({
      state,
      count: parameterOrOne(state.csiFirst,),
      columns,
    },);
    return NO_REPLY;
  }
  if ((final === 'G') || (final === '`')) {
    state.column = clampCoordinate({
      value: parameterOrOne(state.csiFirst,) - 1,
      size: columns,
    },);
    state.pendingWrap = false;
    return NO_REPLY;
  }
  if (final === 'd') {
    state.row = clampCoordinate({
      value: parameterOrOne(state.csiFirst,) - 1,
      size: rows,
    },);
    state.pendingWrap = false;
    return NO_REPLY;
  }
  if (final === 'E') {
    state.row = clampCoordinate({
      value: state.row + parameterOrOne(state.csiFirst,),
      size: rows,
    },);
    state.column = 0;
    state.pendingWrap = false;
    return NO_REPLY;
  }
  if (final === 'e') {
    moveDown({
      state,
      count: parameterOrOne(state.csiFirst,),
      rows,
    },);
    return NO_REPLY;
  }
  if (final === 'F') {
    state.row = clampCoordinate({
      value: state.row - parameterOrOne(state.csiFirst,),
      size: rows,
    },);
    state.column = 0;
    state.pendingWrap = false;
    return NO_REPLY;
  }
  if (final === 's') {
    saveCursor(state,);
    return NO_REPLY;
  }
  if (final === 'u') {
    restoreCursor({
      state,
      rows,
      columns,
    },);
    return NO_REPLY;
  }
  if ((final === 'n') && (state.csiFirst === CURSOR_POSITION_QUERY_PARAMETER))
    return cursorReport(state,);
  return NO_REPLY;
}

/**
 Applies one control sequence byte while the parser is in a CSI sequence.

 @param state - cursor state to update

 @param character - one character of the control sequence

 @param rows - terminal height in cells

 @param columns - terminal width in cells

 @returns reply text for a completed query, otherwise {@link NO_REPLY}

 @example
 ```ts
 applyControlSequenceCharacter({ state, character: '6', rows: 24, columns: 80 });
 ```
 */
export function applyControlSequenceCharacter({
  state,
  character,
  rows,
  columns,
}: {
  readonly state: TerminalCursorState;
  readonly character: string;
  readonly rows: number;
  readonly columns: number;
},): string | typeof NO_REPLY {
  /**
   Code point of this control sequence character.
   */
  const codePoint = character.codePointAt(0,) ?? 0;
  if (codePoint === ESCAPE_CODE_POINT) {
    state.state = 'escape';
    return NO_REPLY;
  }
  if ((codePoint >= FIRST_CONTROL_FINAL_CODE_POINT) && (codePoint <= LAST_CONTROL_FINAL_CODE_POINT)) {
    /**
     Reply the completed control sequence produced, when any.
     */
    const action = applyControlSequence({
      state,
      final: character,
      rows,
      columns,
    },);
    state.state = 'normal';
    return action;
  }
  if ((codePoint >= FIRST_CONTROL_INTERMEDIATE_CODE_POINT) && (codePoint <= LAST_CONTROL_INTERMEDIATE_CODE_POINT)) {
    state.csiIntermediate = true;
    return NO_REPLY;
  }
  if (codePoint === PRIVATE_PARAMETER_CODE_POINT) {
    state.csiPrivate = true;
    return NO_REPLY;
  }
  if ((codePoint >= FIRST_DIGIT_CODE_POINT) && (codePoint <= LAST_DIGIT_CODE_POINT)) {
    /**
     Decimal value of this parameter digit.
     */
    const digit = codePoint - FIRST_DIGIT_CODE_POINT;
    if (state.csiParameter === 0)
      state.csiFirst = (state.csiFirst * 10) + digit;
    else if (state.csiParameter === 1)
      state.csiSecond = (state.csiSecond * 10) + digit;
    return NO_REPLY;
  }
  if (codePoint === PARAMETER_SEPARATOR_CODE_POINT) {
    state.csiParameter += 1;
    return NO_REPLY;
  }
  return NO_REPLY;
}
