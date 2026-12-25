/**
 The numbers this package's tests share, kept in a module that imports
 nothing so a stand-in program started as a child process reads them without
 loading the test harness.

 `fixture.test-limits.ts` re-exports them beside the harness's `it` wrapper;
 stand-in programs import this module directly, which keeps each start cheap.

 @module
 */

/**
 Longest one wait inside a case may go on before the case gives up and says what
 never came.
 */
export const LAST_RESORT_MS = 300_000;

/**
 Longest one case that starts processes may take. Twice {@link LAST_RESORT_MS},
 so a wait that gives up reports before its case is ended.
 */
export const HANG_LIMIT_MS: number = LAST_RESORT_MS * 2;

/**
 `--quota-wait-seconds` of a case in which the wait for room must never be what
 decides: the create is accepted, or ends for another reason, long before.
 */
export const UNDECIDING_QUOTA_WAIT_SECONDS: string = String(HANG_LIMIT_MS,);
