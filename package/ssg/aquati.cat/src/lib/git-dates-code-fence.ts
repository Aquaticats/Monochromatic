/**
 Recognising opening and closing lines of fenced code blocks.

 @module
 */

/**
 Backtick character that opens and closes a backtick fence.
 */
const BACKTICK = '`';

/**
 Tilde character that opens and closes a tilde fence.
 */
const TILDE = '~';

/**
 Fewest marker characters a code fence needs.
 */
const MIN_FENCE_LENGTH = 3;

/**
 Most leading spaces a code fence may carry before its marker.
 */
const MAX_FENCE_INDENT = 3;

/**
 Sentinel for a line that does not open a fenced code block.
 */
export const NO_FENCE: unique symbol = Symbol('line does not open a code fence',);

/**
 Opening fence description of one line.
 */
export type FenceOpening = {
  /**
   Fence marker character, backtick or tilde.
   */
  readonly char: string;
  /**
   Number of consecutive marker characters.
   */
  readonly length: number;
};

/**
 Counts leading spaces of a line, stopping at the first non-space character.
 
 @param line - line text to scan

 @returns number of leading space characters

 @example
 ```ts
 leadingSpaceCount('  ```');
 ```
 */
export function leadingSpaceCount(line: string,): number {
  /**
   First index whose character is not a space.
   */
  let at = 0;
  while ((at < line.length) && (line.charAt(at,) === ' '))
    at += 1;
  return at;
}

/**
 Counts consecutive fence marker characters starting at an index.
 
 @param line - line text to scan

 @param start - index where the marker run begins

 @param char - marker character expected at `start`

 @returns number of consecutive marker characters

 @example
 ```ts
 markerRunLength({ line: '```ts', start: 0, char: '`' });
 ```
 */
export function markerRunLength(
  {
    line,
    start,
    char,
  }: {
    readonly line: string;
    readonly start: number;
    readonly char: string;
  },
): number {
  /**
   Length of the marker run found at `start`.
   */
  let length = 0;
  while (line.charAt(start + length,) === char)
    length += 1;
  return length;
}

/**
 Reads the opening fence of a line, if the line opens a fenced code block.
 
 @param line - line without its trailing carriage return

 @returns fence description, or {@link NO_FENCE}

 @example
 ```ts
 openingFenceOf('```ts');
 ```
 */
export function openingFenceOf(line: string,): FenceOpening | typeof NO_FENCE {
  /**
   Leading spaces before a possible marker.
   */
  const indent = leadingSpaceCount(line,);
  if (indent > MAX_FENCE_INDENT)
    return NO_FENCE;
  /**
   Character at the marker start.
   */
  const char = line.charAt(indent,);
  if ((char !== BACKTICK) && (char !== TILDE))
    return NO_FENCE;
  /**
   Number of consecutive marker characters.
   */
  const length = markerRunLength({
    line,
    start: indent,
    char,
  },);
  if (length < MIN_FENCE_LENGTH)
    return NO_FENCE;
  /**
   Text after the marker run, which an info string may carry.
   */
  const info = line.slice(indent + length,);
  if ((char === BACKTICK) && info.includes(BACKTICK,))
    return NO_FENCE;
  return {
    char,
    length,
  };
}

/**
 Reports whether a line closes the active fenced code block.
 
 @param line - line without its trailing carriage return

 @param fenceChar - active fence's marker character

 @param fenceLength - active fence's marker run length

 @returns `true` when the line closes the fence

 @example
 ```ts
 isClosingFence({ line: '```', fenceChar: '`', fenceLength: 3 });
 ```
 */
export function isClosingFence(
  {
    line,
    fenceChar,
    fenceLength,
  }: {
    readonly line: string;
    readonly fenceChar: string;
    readonly fenceLength: number;
  },
): boolean {
  /**
   Leading spaces before the closing marker.
   */
  const indent = leadingSpaceCount(line,);
  if (indent > MAX_FENCE_INDENT)
    return false;
  if (line.charAt(indent,) !== fenceChar)
    return false;
  /**
   Marker run length on the closing line.
   */
  const run = markerRunLength({
    line,
    start: indent,
    char: fenceChar,
  },);
  if (run < fenceLength)
    return false;
  /**
   Text after the closing marker, which may hold only spaces or tabs.
   */
  const rest = line.slice(indent + run,);
  return trailingSpacesOnly(rest,);
}

/**
 Reports whether text holds only spaces and tabs.
 
 @param text - text after a closing code fence marker

 @returns `true` when every character is a space or tab
 */
function trailingSpacesOnly(text: string,): boolean {
  /**
   Whether every character seen so far is a space or tab.
   */
  let allowed = true;
  for (const character of text) {
    if ((character !== ' ') && (character !== '\t')) {
      allowed = false;
      break;
    }
  }
  return allowed;
}
