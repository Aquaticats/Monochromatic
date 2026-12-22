/**
 Adjacent-edit content for one shared file:
 the first agent rewrites one line and the second agent edits the line after it,
 the line before it,
 or inserts a line directly after it,
 so the second agent's captured bytes hold both edits.

 @module
 */

import { joinLines, } from './content-fixture.ts';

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
 Range of the first agent's edited line.
 */
export const FIRST_LINE = {
  min: 10,
  max: 50,
} as const;

/**
 Where the second agent's edit sits relative to the first:
 the line after it,
 the line before it,
 or a new line inserted directly after it.
 */
export const PLACEMENTS = [
  'after',
  'before',
  'insert',
] as const;

/**
 One placement of the second agent's edit.
 */
export type AdjacentPlacement = (typeof PLACEMENTS)[number];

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
 Intended content of the first and second agents.
 */
export type AdjacentEditContent = Readonly<{
  /**
   Base with the first agent's line edit.
   */
  first: string;
  /**
   Base with the first agent's edit and the second agent's adjacent edit.
   */
  second: string;
}>;

//endregion Types

//region Content

/**
 Rewrites one line through the first agent's edit.

 @param lines - lines before the edit

 @param at - line index the first agent rewrites

 @returns edited lines

 @example
 ```ts
 applyFirstLineEdit({ lines: ['a', 'b'], at: 0 });
 ```
 */
export function applyFirstLineEdit({
  lines,
  at,
}: Readonly<{
  lines: readonly string[];
  at: number;
}>,): readonly string[] {
  return lines.with(
    at,
    `${FIRST_AGENT_LABEL} edit ${String(at,)}`,
  );
}

/**
 Applies the second agent's adjacent edit to the lines already holding the first agent's edit.

 @param lines - lines after the first agent's edit

 @param at - line index the first agent edited

 @param placement - where the second agent edits relative to `at`

 @returns edited lines

 @example
 ```ts
 applySecondLineEdit({ lines: ['first edit 0', 'b'], at: 0, placement: 'after' });
 ```
 */
export function applySecondLineEdit({
  lines,
  at,
  placement,
}: Readonly<{
  lines: readonly string[];
  at: number;
  placement: AdjacentPlacement;
}>,): readonly string[] {
  if (placement === 'insert')
    return lines.toSpliced(
      at + 1,
      0,
      `${SECOND_AGENT_LABEL} insert ${String(at + 1,)}`,
    );
  /**
   Line the second agent rewrites.
   */
  const target = placement === 'after' ? at + 1 : at - 1;
  return lines.with(
    target,
    `${SECOND_AGENT_LABEL} edit ${String(target,)}`,
  );
}

/**
 Builds the first agent's captured content and the second agent's content holding both edits.

 @param baseLines - base lines before either agent edits

 @param at - line index the first agent edits

 @param placement - where the second agent edits relative to `at`

 @returns both intended contents

 @example
 ```ts
 adjacentEditContent({ baseLines, at: 20, placement: 'after' });
 ```
 */
export function adjacentEditContent({
  baseLines,
  at,
  placement,
}: Readonly<{
  baseLines: readonly string[];
  at: number;
  placement: AdjacentPlacement;
}>,): AdjacentEditContent {
  /**
   Lines with the first agent's edit only.
   */
  const firstLines = applyFirstLineEdit({
    lines: baseLines,
    at,
  },);
  return {
    first: joinLines(firstLines,)
      .toString('utf8',),
    second: joinLines(applySecondLineEdit({
      lines: firstLines,
      at,
      placement,
    },),)
      .toString('utf8',),
  };
}

//endregion Content
