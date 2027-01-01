// Recognising nextest's own summary separator and summary line in a guest log.

//region Summary lines

/**
 The separator character nextest prints before its summary line.
 */
const SUMMARY_SEPARATOR_CHARACTER: string = '─';

/**
 Whether one line is nextest's separator before the summary.

 @param line - one line of a nextest log

 @returns whether the line holds only the separator character

 @example
 ```ts
 isSummarySeparator('────');
 ```
 */
export function isSummarySeparator(line: string,): boolean {
  if (line.length === 0)
    return false;
  for (const character of line) {
    if (character !== SUMMARY_SEPARATOR_CHARACTER)
      return false;
  }
  return true;
}

/**
 Whether one line is nextest's summary line.

 @param line - one line of a nextest log

 @returns whether the line starts with nextest's summary marker

 @example
 ```ts
 isSummaryLine('     Summary [ 1.000s] 1 tests run: 1 passed, 0 failed');
 ```
 */
export function isSummaryLine(line: string,): boolean {
  return line.trimStart()
    .startsWith('Summary [',);
}

//endregion Summary lines
