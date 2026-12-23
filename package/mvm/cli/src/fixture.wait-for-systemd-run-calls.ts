/**
 Waits for the detached stand-in `systemd-run` to record its start, under a
 long last-resort bound rather than a short clock the test asserts against.

 The stand-in is `fixture.fake-systemd-run.ts` for sandbox cases and the
 executable `windows-dev-tools-bake` writes for its own cases; both record
 their calls after the delay a detached start can outlive the caller by.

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
  /**
   When this wait gives up unless the awaited start was recorded first.
   */
  const deadline = Date.now() + WAIT_LAST_RESORT_MS;
  while (Date.now() < deadline) {
    /**
     Recorded fake `systemd-run` calls so far.
     */
    // oxlint-disable-next-line no-await-in-loop -- one short poll until the detached fake records its start
    const calls = await read();
    if (unitName !== undefined) {
      /**
       Call naming the unit, when recorded.
       */
      const found = calls.find(function isUnitCall(call,) {
        return call.args
          .includes(`--unit=${unitName}`,);
      },);
      if (found !== undefined)
        return found.args;
    }
    else if (calls.length >= atLeast)
      return calls;
    // oxlint-disable-next-line no-await-in-loop -- one short poll interval between call-log reads
    await wait(POLL_INTERVAL_MS,);
  }
  if (unitName !== undefined)
    throw new Error(`the detached stand-in systemd-run wrote no start naming ${unitName} within ${String(WAIT_LAST_RESORT_MS,)} ms`,);
  throw new Error(`the detached stand-in systemd-run wrote fewer than ${String(atLeast,)} starts within ${String(WAIT_LAST_RESORT_MS,)} ms`,);
}

//endregion Waiting
