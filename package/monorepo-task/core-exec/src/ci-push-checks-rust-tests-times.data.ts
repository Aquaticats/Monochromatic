/**
 The measured time of each crate's test, fetch included, on a hosted runner.

 Each crate is compiled from nothing, as a push that changed it alone compiles it. A crate no run has measured takes the
 default.

 @module
 */

/**
 The time of a crate no run has measured.
 */
export const DEFAULT_CRATE_TEST_MILLISECONDS = 120_000;

/**
 The measured times, by crate folder.
 */
export const CRATE_TEST_MILLISECONDS: ReadonlyMap<string, number> = new Map();
