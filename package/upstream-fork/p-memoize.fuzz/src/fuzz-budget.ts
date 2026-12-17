/**
 Per-property fast-check run count.

 Default keeps the property files cheap when they run as part of the normal
 unit suite; the `fuzz` task raises `P_MEMOIZE_FORK_FUZZ_RUNS` for a longer
 campaign.

 @module
 */

import { fuzzRunCount, } from '@monochromatic-dev/test-harness-core/ts/fuzz-run-count.ts';

//region Run budget

/**
 Environment variable naming the per-property run-count override.
 */
export const FUZZ_RUNS_ENV_NAME = 'P_MEMOIZE_FORK_FUZZ_RUNS';

/**
 Run count used when no campaign budget is supplied.
 */
export const DEFAULT_RUNS = 200;

/**
 Number of fast-check runs per property. A missing or empty
 `P_MEMOIZE_FORK_FUZZ_RUNS` takes {@link DEFAULT_RUNS}; a malformed value or zero
 throws {@link FuzzRunCountError} naming the variable, so a campaign that
 would run no property cannot pass silently.

 @example
 ```ts
 assert(property(arb, predicate), { numRuns: fuzzRuns, });
 ```
 */
export const fuzzRuns: number = fuzzRunCount({
  variable: FUZZ_RUNS_ENV_NAME,
  defaultRuns: DEFAULT_RUNS,
});

//endregion Run budget
