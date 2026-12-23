/**
 Waits for a stand-in to record the awaited call, under a long last-resort
 bound rather than a short clock the test asserts against.

 The detached stand-in `systemd-run` is `fixture.fake-systemd-run.ts` for
 sandbox cases and the executable `windows-dev-tools-bake` writes for its own
 cases; both record their calls after the delay a detached start can outlive
 the caller by. The Beam stand-in records its own calls the same way.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import type {
  Sandbox,
  SystemdRunCall,
} from './fixture.cli-harness.ts';

//region Bounds

/**
 Milliseconds between two reads of the stand-in's call log.
 */
const POLL_INTERVAL_MS = 20;

/**
 Milliseconds the cases wait for a detached stand-in or another test event to
 record itself before calling it hung. A last resort rather than a bound the
 cases assert against: the stand-in records after its claim delay, and a
 whole-suite run can take several seconds to start that child.
 */
export const WAIT_LAST_RESORT_MS: number = 60_000;

/**
 Milliseconds the harness gives such a case, leaving room for the wait's own
 error to name the missing record before the harness ends the case.
 */
export const WAIT_CASE_TIMEOUT_MS: number = WAIT_LAST_RESORT_MS * 2;

//endregion Bounds

//region Reading calls

/**
 Reads the calls one test's stand-in `systemd-run` recorded.
 */
type ReadSystemdRunCalls = () => Promise<readonly SystemdRunCall[]>;

/**
 Reads a sandbox's recorded stand-in calls through the CLI harness, loading
 the harness only when a wait runs so a test that sets its home before loading
 mvm still loads mvm after that home is set.

 @param sandbox - sandbox whose stand-in recorded calls

 @returns reader for that sandbox's calls
 */
async function sandboxCallReader(sandbox: Sandbox,): Promise<ReadSystemdRunCalls> {
  /**
   The harness's own reader for the stand-in's recorded calls.
   */
  const { systemdRunCalls, } = await import('./fixture.cli-harness.ts');
  return function readSandboxCalls() {
    return systemdRunCalls(sandbox,);
  };
}

//endregion Reading calls

//region Waiting

/**
 Polls recorded stand-in calls until the predicate holds or the last-resort
 bound passes.

 @param check - predicate over recorded calls so far

 @param onTimeout - error to throw when the bound passes without the predicate holding

 @param readCalls - reader for the stand-in's recorded calls

 @returns recorded calls once the predicate holds

 @throws Error from `onTimeout` when the awaited record does not arrive before the bound
 */
async function waitForCallsUnderBound<Call,>({
  check,
  onTimeout,
  readCalls,
}: {
  readonly check: (calls: readonly Call[]) => boolean;
  readonly onTimeout: () => Error;
  readonly readCalls: () => Promise<readonly Call[]>;
},): Promise<readonly Call[]> {
  /**
   When this wait gives up unless the awaited record was read first.
   */
  const deadline = Date.now() + WAIT_LAST_RESORT_MS;
  while (Date.now() < deadline) {
    /**
     Recorded stand-in calls so far.
     */
    // oxlint-disable-next-line no-await-in-loop -- one short poll until the stand-in records the awaited call
    const calls = await readCalls();
    if (check(calls,))
      return calls;
    // oxlint-disable-next-line no-await-in-loop -- one short poll interval between call-log reads
    await wait(POLL_INTERVAL_MS,);
  }
  throw onTimeout();
}

/**
 Waits until a stand-in records calls matching a predicate, and returns every
 recorded call.

 @param options - reader for the stand-in's calls, predicate and name of the missing record

 @returns recorded calls once the predicate holds

 @throws Error when the awaited record does not arrive before the last-resort bound
 */
export function waitForStandInCalls<Call,>({
  check,
  missing,
  readCalls,
}: {
  readonly check: (calls: readonly Call[]) => boolean;
  readonly missing: string;
  readonly readCalls: () => Promise<readonly Call[]>;
},): Promise<readonly Call[]> {
  return waitForCallsUnderBound({
    check,
    onTimeout(): Error {
      return new Error(`the stand-in recorded no ${missing} within ${String(WAIT_LAST_RESORT_MS,)} ms`,);
    },
    readCalls,
  },);
}

/**
 Waits until the detached stand-in `systemd-run` records a start naming a unit,
 and returns its arguments.

 @param options - sandbox whose stand-in recorded calls and unit name to find

 @returns arguments recorded for that unit

 @throws Error when no start naming the unit arrives before the last-resort bound
 */
export function waitForSystemdRunCalls(
  options: {
    readonly sandbox: Sandbox;
    readonly unitName: string;
  },
): Promise<readonly string[]>;
/**
 Waits until the detached stand-in `systemd-run` records a start naming a unit
 through a test-supplied call reader, and returns its arguments.

 @param options - reader for recorded calls and unit name to find

 @returns arguments recorded for that unit

 @throws Error when no start naming the unit arrives before the last-resort bound
 */
export function waitForSystemdRunCalls(
  options: {
    readonly readCalls: ReadSystemdRunCalls;
    readonly unitName: string;
  },
): Promise<readonly string[]>;
/**
 Waits until the detached stand-in `systemd-run` records at least the wanted
 number of starts in a sandbox, and returns every recorded call.

 @param options - sandbox whose stand-in recorded calls and fewest calls to wait for

 @returns every recorded call, oldest first

 @throws Error when fewer starts arrive before the last-resort bound
 */
export function waitForSystemdRunCalls(
  options: {
    readonly atLeast: number;
    readonly readCalls: ReadSystemdRunCalls;
  } | {
    readonly atLeast: number;
    readonly sandbox: Sandbox;
  },
): Promise<readonly SystemdRunCall[]>;
/**
 Implements the overloads: reads through the supplied reader or the sandbox's
 harness and polls until the awaited record appears.

 @param atLeast - fewest starts to wait for, defaulting to one

 @param readCalls - reader for recorded calls, when the test supplies one

 @param sandbox - sandbox whose stand-in recorded calls, when no reader is supplied

 @param unitName - unit name whose recorded arguments are wanted

 @returns recorded arguments or every recorded call

 @throws Error when the awaited record does not arrive before the bound

 @example
 ```ts
 await waitForSystemdRunCalls({ atLeast: 1, sandbox });
 ```
 */
export async function waitForSystemdRunCalls({
  atLeast = 1,
  readCalls,
  sandbox,
  unitName,
}: {
  readonly atLeast?: number;
  readonly readCalls?: ReadSystemdRunCalls;
  readonly sandbox?: Sandbox;
  readonly unitName?: string;
},): Promise<readonly string[] | readonly SystemdRunCall[]> {
  /**
   Reader this wait uses for the stand-in's recorded calls.
   */
  const read = readCalls ?? (sandbox === undefined
    ? undefined
    : await sandboxCallReader(sandbox,));
  if (read === undefined)
    throw new Error('the wait for the stand-in systemd-run needs a sandbox or a call reader',);
  if (unitName !== undefined) {
    /**
     Recorded fake `systemd-run` calls once one names the unit.
     */
    const calls = await waitForCallsUnderBound({
      check: function hasUnitCall(calls,) {
        return calls.some(function isUnitCall(call,) {
          return call.args
            .includes(`--unit=${unitName}`,);
        },);
      },
      onTimeout(): Error {
        return new Error(`the detached stand-in systemd-run wrote no start naming ${unitName} within ${String(WAIT_LAST_RESORT_MS,)} ms`,);
      },
      readCalls: read,
    },);
    /**
     Call naming the unit, now that the wait found one.
     */
    const found = calls.find(function isUnitCall(call,) {
      return call.args
        .includes(`--unit=${unitName}`,);
    },);
    if (found === undefined)
      throw new Error(`the detached stand-in systemd-run recorded a call for no unit while waiting for ${unitName}`,);
    return found.args;
  }
  return await waitForCallsUnderBound({
    check: function hasEnoughStarts(calls,) {
      return calls.length >= atLeast;
    },
    onTimeout(): Error {
      return new Error(`the detached stand-in systemd-run wrote fewer than ${String(atLeast,)} starts within ${String(WAIT_LAST_RESORT_MS,)} ms`,);
    },
    readCalls: read,
  },);
}

//endregion Waiting
