/**
 The scripted answer of a fixture's package checks, and the pretend clock those answers move.

 A check runs as its script says for the pass it runs in, and the clock moves by the seconds it reports, so a pass that
 ran out of time is a case the world reaches without waiting.

 @module
 */

import type {
  CheckOutcome,
  PackageCheck,
} from '../dist/final/node/testing-build.mjs';
import {
  firstErrorOf,
  NO_ERROR_IN_OUTPUT,
  storeFailureTextOf,
} from '../dist/final/node/testing.mjs';

import type {
  ScriptedCheck,
  ScriptedCheckRun,
} from './daily-update-checks-fixture-script.ts';

/**
 Milliseconds the pretend clock moves for each second a scripted check reports.
 */
const MILLISECONDS_PER_REPORTED_SECOND = 1_000;

/**
 The one fact about the world a scripted answer writes: the most checks that ran at once.
 */
type PeakRecorder = {
  maximumInFlight: number;
};

/**
 A clock and a runner over one fixture's scripted checks.

 A check of one package and task is answered from the script written for it, and each answer advances the clock by the
 seconds it reports, so the deadline of a pass is reached by what the checks say rather than by a wait.

 @param checks - scripted answer of each check, by task name

 @param state - whether the update has run, which decides the pass

 @param world - the world, whose `checksRun` records each check that ran

 @param peak - where the most checks that ran at once is kept

 @returns the runner and the clock

 @example
 ```ts
 const { runCheck, now, } = scriptedChecks({ checks: {}, state: { updated: false, }, world, peak, },);
 ```
 */
export function scriptedChecks({
  checks,
  state,
  world,
  peak,
}: {
  readonly checks: Readonly<Record<string, ScriptedCheck>>;
  readonly state: { readonly updated: boolean; };
  readonly world: {
    readonly checksRun: ScriptedCheckRun[];
  };
  readonly peak: PeakRecorder;
},): {
  readonly now: () => number;
  readonly runCheck: (check: PackageCheck,) => Promise<CheckOutcome>;
} {
  /**
   Scripted behavior of a check by its task name.
   */
  const scripted = new Map(Object.entries(checks,),);
  /**
   Checks running now and the pretend clock, which moves by the seconds each check reports.
   */
  const running = {
    inFlight: 0,
    clock: 0,
  };
  return {
    now: function now(): number {
      return running.clock;
    },
    runCheck: async function runScriptedCheck(check,): Promise<CheckOutcome> {
      /**
       Key the script is stored under.
       */
      const key = `//${check.package}:${check.task}`;
      /**
       Pass the check runs in.
       */
      const pass = state.updated ? 'after' : 'before';
      world.checksRun
        .push({
          key,
          pass,
          kind: check.kind,
          timeoutMs: check.timeoutMs,
        },);
      running.inFlight += 1;
      peak.maximumInFlight = Math.max(
        peak.maximumInFlight,
        running.inFlight,
      );
      // Yielding lets checks that start together overlap, so the pool bound is what the test observes.
      await Promise.resolve();
      await Promise.resolve();
      running.inFlight -= 1;
      /**
       What the script says for this pass.
       */
      const script = scripted.get(key,)?.[pass];
      /**
       Seconds the check reports.
       */
      const seconds = script?.seconds ?? 1;
      running.clock += seconds * MILLISECONDS_PER_REPORTED_SECOND;
      /**
       The output the scripted check printed.
       */
      const output = script?.output ?? '';
      /**
       The error the scripted output starts, which the package's own reading of an output answers the same way.
       */
      const found = firstErrorOf(output,);
      /**
       A tooling or store failure line the scripted output carries, empty when it carries none.
       */
      const toolFailure = storeFailureTextOf(output,);
      return {
        exitCode: script?.exitCode ?? 0,
        timedOut: script?.timedOut ?? false,
        seconds,
        outputTail: script?.output ?? '',
        printedOutput: output.trim() !== '',
        ...found === NO_ERROR_IN_OUTPUT ? {} : { firstError: found, },
        ...toolFailure === '' ? {} : { toolFailure, },
      };
    },
  };
}
