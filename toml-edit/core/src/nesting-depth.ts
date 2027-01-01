/**
 Shared nesting-depth bound for TOML values built from parsed documents and
 from JavaScript inputs.
 
 The package's recursive value walkers operate on trees whose containers were
 capped here at construction, so no document or edit state can carry a value
 deeper than {@link MAX_VALUE_DEPTH}.
 
 @module
 */

import { TomlEditError, } from './errors.ts';

/**
 Maximum number of nested arrays and inline tables one TOML value may hold.
 
 Any real project document nests far less than this bound; a value at this
 depth or deeper is rejected with a clear {@link TomlEditError} instead of
 recursing until the call stack overflows.
 */
export const MAX_VALUE_DEPTH = 512;

/**
 Rejects entry into a value container beyond the nesting bound.
 
 @param depth - Number of value containers enclosing the container being entered
 
 @throws {@link TomlEditError} when `depth` has reached {@link MAX_VALUE_DEPTH}
 
 @example
 ```ts
 assertValueDepth({ depth: 0, }); // allowed
 ```
 */
export function assertValueDepth({ depth, }: { readonly depth: number; },): void {
  if (depth >= MAX_VALUE_DEPTH) {
    throw new TomlEditError(
      `TOML value nesting depth exceeds the maximum of ${String(MAX_VALUE_DEPTH,)}`,
    );
  }
}
