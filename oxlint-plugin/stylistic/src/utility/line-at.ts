import { lineIndexOf, } from './indent-routes.ts';

/**
 Parameters for {@link lineAt}.
 */
export type LineAtParams = {
  /**
   Ascending offset where each source line begins.
   */
  readonly lineStarts: readonly number[];
  /**
   Byte offset into source text.
   */
  readonly offset: number;
};

/**
 Resolves the 1-indexed line number for a byte offset.
 
 Binary-searches the file's recorded line starts, so every statement and
 declarator pair resolves in logarithmic time instead of rescanning the source.
 
 @returns 1-indexed line number
 
 @example
 ```ts
 lineAt({ lineStarts: [0, 4], offset: 4 }) // → 2
 ```
 */
export function lineAt({
  lineStarts,
  offset,
}: LineAtParams,): number {
  return lineIndexOf({
    lineStarts,
    offset,
  },) + 1;
}
