/**
 Per-property fast-check run count.

 Default keeps the property files cheap when they run as part of the normal
 unit suite; the `fuzz` task raises `MAKE_ASYNCHRONOUS_FORK_FUZZ_RUNS` for
 a longer campaign.

 @module
 */

import { fuzzRunCount, } from '@monochromatic-dev/test-harness-core/ts/fuzz-run-count.ts';

//region Run budget

/**
 Environment variable naming the per-property run-count override.
 */
export const FUZZ_RUNS_ENV_NAME = 'MAKE_ASYNCHRONOUS_FORK_FUZZ_RUNS';

/**
 Run count used when no campaign budget is supplied.
 */
export const DEFAULT_RUNS = 200;

/**
 Number of fast-check runs per property. A missing or empty
 `MAKE_ASYNCHRONOUS_FORK_FUZZ_RUNS` takes {@link DEFAULT_RUNS}; a
 malformed value or zero throws {@link FuzzRunCountError} naming the
 variable, so a campaign that would run no property cannot pass silently.

 @example
 ```ts
 assert(property(arb, predicate), { numRuns: fuzzRuns, });
 ```
 */
export const fuzzRuns: number = fuzzRunCount({
  variable: FUZZ_RUNS_ENV_NAME,
  defaultRuns: DEFAULT_RUNS,
});

/**
 Wall clock the four concurrent properties add per fast-check run: the suite
 runs them at once, so its wall clock is the slowest property's, and the run
 count is what the campaign raises. Measured on this four-CPU host: 200 runs
 took 13.2s, 1000 runs 58.2s and 5000 runs 292.3s, which is 56ms to 58ms per
 added run and linear in the run count.
 */
const MEASURED_RUN_WALL_MS = 56;

/**
 Multiplier over {@link MEASURED_RUN_WALL_MS}: a stall guard has to survive a
 slower runner without hiding a property that never settles. The campaign's own
 two-CPU container needed 319.1s for the 5000-run differential suite where the
 four-CPU host needed 292.3s, so four times the measured cost leaves the slower
 runner far inside the guard.
 */
const SLOW_RUNNER_FACTOR = 4;

/**
 Millisecond floor of one property's timeout, which keeps a short unit-suite
 run far inside the guard while still bounding a property that never settles.
 */
const PROPERTY_TIMEOUT_FLOOR_MS = 60_000;

/**
 Wall clock one run is allowed once {@link SLOW_RUNNER_FACTOR} is applied.
 */
const ALLOWED_RUN_WALL_MS = MEASURED_RUN_WALL_MS * SLOW_RUNNER_FACTOR;

/**
 Wall clock the whole campaign budget is allowed before the floor is added.
 */
const CAMPAIGN_WALL_MS = ALLOWED_RUN_WALL_MS * fuzzRuns;

/**
 Harness timeout for one property, scaled by {@link fuzzRuns} so a raised
 campaign budget cannot exceed a fixed authored limit.

 At the default 200 runs this is 104.8s and at the `fuzz` task's 5000 runs
 1180s, against 13.2s and 292.3s measured here.

 @example
 ```ts
 it({ name, fn, timeout: fuzzPropertyTimeoutMs, });
 ```
 */
export const fuzzPropertyTimeoutMs: number = PROPERTY_TIMEOUT_FLOOR_MS + CAMPAIGN_WALL_MS;

//endregion Run budget
