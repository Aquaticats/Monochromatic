// The columns of one `strace --summary-only` row, read in one pass so the counters of the idle-cost measurement can
// take the columns they need.
// What: the words of a row, with no empty word for the whitespace between or around them, and the shape of the
// columns a call row states.
// Why: the measurement collected the row through `trim().split(/\s+/)` and tested two of its columns through
// patterns, and the repository lint bans a pattern where a walk over the row reads the same text.
// Tested in strace-summary.test.ts.
import {
  isAsciiDigit,
  isDecimalNumberCharacter,
  isWhitespace
} from './scan-characters.ts';

/**
 Columns one summary row holds.
 
 A row that holds only whitespace answers no columns, where a pattern split answered one empty column; the caller
 asks for at least the five columns a call row states, so neither answer reaches its counters.
 
 @param line - One line of `strace --summary-only` output.
 
 @returns The columns of that line, in the order strace printed them.
 
 @example
 ```ts
 reportedColumns(' 65.42    0.000123      4    123  openat'); // ['65.42', '0.000123', '4', '123', 'openat']
 ```
 */
export function reportedColumns(line: string): string[] {
  /**
   The columns value.
   */
  const columns: string[] = [];
  /**
   The cursor value.
   */
  let cursor = 0;
  while (cursor < line.length) {
    while ((cursor < line.length) && isWhitespace(line[cursor] ?? '')) cursor++;
    /**
     The column start value.
     */
    const columnStart = cursor;
    while ((cursor < line.length) && (!isWhitespace(line[cursor] ?? ''))) cursor++;
    if (cursor > columnStart) columns.push(line.slice(
      columnStart,
      cursor
    ));
  }
  return columns;
}

/**
 Whether a column states a plain decimal number strace prints.
 
 @param column - One column of a summary row.
 
 @returns Whether every character of the column is an ASCII digit or the decimal point, and there is one.
 
 @example
 ```ts
 isPrintedDecimal('0.000123'); // true
 isPrintedDecimal('1e3'); // false
 ```
 */
export function isPrintedDecimal(column: string): boolean {
  if (column.length === 0) return false;
  for (const character of column) {
    if (!isDecimalNumberCharacter(character)) return false;
  }
  return true;
}

/**
 Whether a column states the whole number of calls strace prints.
 
 @param column - One column of a summary row.
 
 @returns Whether every character of the column is an ASCII digit, and there is one.
 
 @example
 ```ts
 isPrintedWholeNumber('123'); // true
 isPrintedWholeNumber('1.5'); // false
 ```
 */
export function isPrintedWholeNumber(column: string): boolean {
  if (column.length === 0) return false;
  for (const character of column) {
    if (!isAsciiDigit(character)) return false;
  }
  return true;
}
