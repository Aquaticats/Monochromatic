/**
 How long each browser suite's builds and tests took on a GitHub runner, which is how the plan sizes the shards. A suite
 no run has measured counts as the default.

 @module
 */

/**
 The time counted for a suite no run has measured.
 */
export const DEFAULT_BROWSER_SUITE_MILLISECONDS = 90_000;

/**
 The measured time of each suite, by package folder.
 */
export const BROWSER_SUITE_MILLISECONDS: ReadonlyMap<string, number> = new Map<string, number>();
