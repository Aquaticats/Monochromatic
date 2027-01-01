/**
 Turns a tool's multi-line error output into one bounded line for a failure message.

 Imports nothing, so a step program can import it on the runner's own Node before any workspace dependency is
 installed.

 @module
 */

/**
 Longest piece of a tool's error output kept in one failure message.
 */
export const MAXIMUM_ERROR_TEXT_LENGTH = 400;

/**
 Turns a tool's multi-line output into one bounded line for a failure message.

 @param text - Captured output

 @returns One line of at most {@link MAXIMUM_ERROR_TEXT_LENGTH} characters

 @example
 ```ts
 const detail = shortErrorText(stderr);
 ```
 */
export function shortErrorText(text: string,): string {
  /**
   The output without surrounding spaces.
   */
  const trimmed = text.trim();
  /**
   The output with its line breaks turned into spaces.
   */
  const oneLine = trimmed.replaceAll(
    '\n',
    ' ',
  );
  return oneLine.length <= MAXIMUM_ERROR_TEXT_LENGTH
    ? oneLine
    : `${oneLine.slice(
      0,
      MAXIMUM_ERROR_TEXT_LENGTH,
    )}...`;
}
