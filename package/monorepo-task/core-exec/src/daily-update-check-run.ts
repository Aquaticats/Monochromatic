/**
 Runs the daily update's package checks: Rust crates and TypeScript packages in two pools side by side, each pool
 bounded, every check bounded in time, and a deadline for the whole pass.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  RUST_CHECK_PARALLEL,
  TYPESCRIPT_CHECK_PARALLEL,
} from './daily-update-check-bounds.ts';
import {
  causeOf,
  NO_ERROR_IN_OUTPUT,
} from './daily-update-first-error.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import { reproduceCombinedCommand, } from './daily-update-package-check-discovery.ts';
import type {
  CheckEffects,
  CheckKind,
  CheckResult,
  PackageCheck,
} from './daily-update-package-check-types.ts';

/**
 How many checks of each kind run at once.
 */
export const CHECK_PARALLEL: Readonly<Record<CheckKind, number>> = {
  rust: RUST_CHECK_PARALLEL,
  typescript: TYPESCRIPT_CHECK_PARALLEL,
};

/**
 Kinds of package, each with a pool of its own.
 */
export const CHECK_KINDS: readonly CheckKind[] = [
  'rust',
  'typescript',
];

/**
 Runs one check, or skips it when the pass is out of time.

 @param effects - the outside world

 @param check - the check

 @param environment - extra environment for the check, when the pass has one

 @param deadlineAt - clock time after which a check that has not started is skipped

 @param log - writes one journal line

 @returns the result; a check that cannot start is `not-run` with the reason logged

 @example
 ```ts
 const result = await runOneCheck({ effects, check, deadlineAt, log, },);
 ```
 */
export async function runOneCheck({
  effects,
  check,
  environment,
  deadlineAt,
  log,
}: {
  readonly effects: CheckEffects;
  readonly check: PackageCheck;
  readonly environment?: Readonly<Record<string, string>>;
  readonly deadlineAt: number;
  readonly log: (line: string,) => void;
},): Promise<CheckResult> {
  if (effects.now() >= deadlineAt) {
    log(`check skipped, the pass ran out of time: ${check.package} ${check.task}`,);
    return {
      check,
      status: 'not-run',
      seconds: 0,
    };
  }
  try {
    /**
     How the command ended.
     */
    const outcome = await effects.runCheck(
      check,
      environment,
    );
    /**
     The build this check ran first, absent when its package's check reads no built file.
     */
    const built = outcome.build;
    /**
     Status the outcome stands for: a build that did not finish stops the check from meaning anything about the
     package, and a build that ran past the bound says nothing about it either.
     */
    const status = (built !== undefined) && (built.outcome === 'failed')
      ? 'build-failed'
      : outcome.timedOut ? 'timed-out' : outcome.exitCode === 0 ? 'passed' : 'failed';
    /**
     First error the check printed, or the sentinel when it printed none. A check stopped at its time bound keeps the
     error it saw before the stop: that line is often the only thing that says what it was waiting on.
     */
    const found = status === 'passed' ? NO_ERROR_IN_OUTPUT : outcome.firstError ?? NO_ERROR_IN_OUTPUT;
    log(`check ${status} in ${outcome.seconds} s: ${check.package} ${check.task}${
      found === NO_ERROR_IN_OUTPUT ? '' : ` (${found.code === '' ? found.message : found.code})`
    }`,);
    // A build is named on a line of its own, so a red that is the build's is never read as the package's type error.
    if (built !== undefined) {
      /**
       The build's own first error as text, empty when it printed none.
       */
      const buildError = built.firstError === undefined
        ? ''
        : ` (${causeOf(built.firstError,)})`;
      log(`the build ${built.outcome} in ${built.seconds} s: ${built.command}${buildError}`,);
    }
    // The one command a package's own combined task runs is named with it, because that command and not the check's
    // task is what a person reproduces, and because one exit status cannot say which of its two steps failed.
    /**
     The build this check runs, absent when its package's check reads no built file.
     */
    const { build, } = check;
    if (build?.combinedTask !== undefined) {
      log(`the combined task ${
        outcome.timedOut ? 'timed out' : outcome.exitCode === 0 ? 'passed' : 'failed'
      } in ${outcome.seconds} s: ${reproduceCombinedCommand(check,)}${
        found === NO_ERROR_IN_OUTPUT ? '' : ` (${causeOf(found,)})`
      }`,);
    }
    return {
      check,
      status,
      seconds: outcome.seconds,
      ...found === NO_ERROR_IN_OUTPUT ? {} : { firstError: found, },
      ...built === undefined ? {} : { build: built, },
    };
  }
  catch (error) {
    log(`check could not run: ${check.package} ${check.task}: ${String(error,)}`,);
    return {
      check,
      status: 'not-run',
      seconds: 0,
    };
  }
}

/**
 Runs checks with a bounded pool of workers, each taking the next check when its last one ends.

 @param effects - the outside world

 @param checks - checks of one kind, in order

 @param environment - extra environment for every check, when the pass has one

 @param workers - how many run at once

 @param deadlineAt - clock time after which a check that has not started is skipped

 @param log - writes one journal line

 @returns results by position in `checks`

 @example
 ```ts
 const results = await runPool({ effects, checks, workers: 2, deadlineAt, log, },);
 ```
 */
export async function runPool({
  effects,
  checks,
  environment,
  workers,
  deadlineAt,
  log,
}: {
  readonly effects: CheckEffects;
  readonly checks: readonly PackageCheck[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly workers: number;
  readonly deadlineAt: number;
  readonly log: (line: string,) => void;
},): Promise<readonly CheckResult[]> {
  /**
   Results by position, filled as checks end.
   */
  const results: CheckResult[] = [];
  /**
   One cursor all workers take their next position from.
   */
  const positions = checks.entries();
  // Every worker reads from the same cursor, so each position is taken once and a worker starts a check only when its last ended.
  await Promise.all(Array.from(
    { length: Math.min(
      workers,
      checks.length,
    ), },
    async function worker() {
      for await (const done of oneAfterAnother({
        items: positions,
        run: async function runAt([position, check,],) {
          return {
            position,
            result: await runOneCheck({
              effects,
              check,
              ...environment === undefined ? {} : { environment, },
              deadlineAt,
              log,
            },),
          };
        },
      },)) {
        results[done.position] = done.result;
      }
    },
  ),);
  return results;
}

/**
 Runs every check in two pools, one per kind, side by side.

 @param prepareRust - populate the cache after the update while TypeScript checks start

 @param effects - the outside world

 @param checks - the checks

 @param environment - extra environment for every check, when the pass has one

 @param deadlineAt - clock time after which a check that has not started is skipped

 @param log - writes one journal line

 @returns one result per check, in the order of `checks`

 @example
 ```ts
 const results = await runChecks({ effects, checks, deadlineAt: effects.now() + CHECK_PASS_DEADLINE_MS, log, },);
 ```
 */
export async function runChecks({
  prepareRust,
  effects,
  checks,
  environment,
  deadlineAt,
  log,
}: {
  readonly effects: CheckEffects;
  readonly checks: readonly PackageCheck[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly deadlineAt: number;
  readonly log: (line: string,) => void;
  readonly prepareRust?: () => Promise<void>;
},): Promise<readonly CheckResult[]> {
  // The kinds have their own pools and do not depend on each other, so they run side by side.
  /**
   Results per kind.
   */
  const perKind = await Promise.all(CHECK_KINDS.map(async function runKind(kind,) {
    if ((kind === 'rust') && (prepareRust !== undefined))
      await prepareRust();
    return await runPool({
      effects,
      checks: checks.filter(function isKind(check,) {
        return check.kind === kind;
      },),
      ...environment === undefined ? {} : { environment, },
      workers: CHECK_PARALLEL[kind],
      deadlineAt,
      log,
    },);
  },),);
  /**
   Results by key, so the original order can be restored.
   */
  const byKey = new Map(perKind.flat()
    .map(function keyed(result,) {
      return [
        `${result.check
          .package}:${result.check
            .task}`,
        result,
      ] as const;
    },),);
  return checks.flatMap(function inOrder(check,) {
    /**
     The check's result, always present because every check was given to a pool.
     */
    const result = byKey.get(`${check.package}:${check.task}`,);
    return result === undefined ? [] : [result,];
  },);
}
