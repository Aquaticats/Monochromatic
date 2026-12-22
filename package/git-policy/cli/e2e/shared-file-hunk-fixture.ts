/**
 Independent hunk preparations for two agents editing one shared file:
 the base lines,
 each agent's hunk,
 and the combined text the branch holds when both hunks merge cleanly.

 @module
 */

import {
  joinLines,
  splitLines,
} from './content-fixture.ts';

//region Constants

/**
 Repository path of the shared file.
 */
export const SHARED_PATH = 'shared.txt';

/**
 Lines in the shared file.
 */
export const SHARED_LINES = 60;

/**
 Lines each agent rewrites.
 */
export const HUNK_LINES = 3;

/**
 Range of the first agent's hunk start.
 */
export const FIRST_HUNK = {
  min: 2,
  max: 8,
} as const;

/**
 Range of the second agent's far-apart hunk start.
 */
export const FAR_HUNK = {
  min: 40,
  max: 50,
} as const;

/**
 Lines between the two hunk starts when they overlap,
 so the second hunk starts inside the first hunk for every seeded first start.
 */
const OVERLAPPING_OFFSET = 1;

/**
 Largest seed-line suffix.
 */
export const LINE_SUFFIX_MAX = 9_999;

/**
 Label of the first agent and of its edit.
 */
export const FIRST_AGENT_LABEL = 'first';

/**
 Label of the second agent and of its edit.
 */
export const SECOND_AGENT_LABEL = 'second';

//endregion Constants

//region Types

/**
 Content each agent prepares independently from the base.
 */
export type SharedHunkContent = Readonly<{
  /**
   Base with the first agent's hunk.
   */
  first: string;
  /**
   Base with the second agent's hunk, without the first agent's hunk.
   */
  second: string;
  /**
   Base with both hunks applied.
   */
  combined: string;
}>;

//endregion Types

//region Hunk content

/**
 The second agent's overlapping hunk start for the first agent's hunk start.

 @param firstFrom - first line the first agent rewrites

 @returns first line the second agent rewrites, inside the first agent's hunk

 @example
 ```ts
 overlappingSecondStart(6); // => 7
 ```
 */
export function overlappingSecondStart(firstFrom: number,): number {
  return firstFrom + OVERLAPPING_OFFSET;
}

/**
 Rewrites a block of lines of a file.

 @param baseLines - lines to rewrite

 @param from - first line index

 @param label - text marking whose edit it is

 @returns edited lines

 @example
 ```ts
 editSharedHunk({ baseLines: ['a', 'b'], from: 0, label: 'first' });
 ```
 */
export function editSharedHunk({
  baseLines,
  from,
  label,
}: Readonly<{
  baseLines: readonly string[];
  from: number;
  label: string;
}>,): readonly string[] {
  return baseLines.map(function edit(
    line,
    index,
  ) {
    return (index >= from) && (index < (from
      + HUNK_LINES)) ? `${line} ${label}_edit_${String(index,)}` : line;
  },);
}

/**
 Independently prepares each agent's hunk on the base.

 @param baseLines - base lines before either agent edits

 @param firstFrom - first line the first agent rewrites

 @param secondFrom - first line the second agent rewrites

 @returns both prepared texts and their combination

 @example
 ```ts
 sharedHunkContent({ baseLines, firstFrom: 2, secondFrom: 40 });
 ```
 */
export function sharedHunkContent({
  baseLines,
  firstFrom,
  secondFrom,
}: Readonly<{
  baseLines: readonly string[];
  firstFrom: number;
  secondFrom: number;
}>,): SharedHunkContent {
  /**
   First agent's lines, prepared from the base.
   */
  const firstLines = editSharedHunk({
    baseLines,
    from: firstFrom,
    label: FIRST_AGENT_LABEL,
  },);
  /**
   Second agent's lines, also prepared from the base without the first agent's edit.
   */
  const secondLines = editSharedHunk({
    baseLines,
    from: secondFrom,
    label: SECOND_AGENT_LABEL,
  },);
  /**
   Both hunks on the base.
   */
  const combinedLines = editSharedHunk({
    baseLines: firstLines,
    from: secondFrom,
    label: SECOND_AGENT_LABEL,
  },);
  return {
    first: joinLines(firstLines,)
      .toString('utf8',),
    second: joinLines(secondLines,)
      .toString('utf8',),
    combined: joinLines(combinedLines,)
      .toString('utf8',),
  };
}

/**
 Splits canonical text into lines.

 @param text - canonical text

 @returns lines without terminators

 @example
 ```ts
 linesOf('a\nb\n'); // => ['a', 'b']
 ```
 */
export function linesOf(text: string,): readonly string[] {
  return splitLines(Buffer.from(text,),);
}

//endregion Hunk content
