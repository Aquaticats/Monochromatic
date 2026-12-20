/**
 Runs every package's `lint:oxlint` after the daily update moves the linter, so a newer Oxlint that turns packages red
 is reported as a fix-forward issue instead of standing unseen on `main`.

 Which packages run is every package whose task listing declares `lint:oxlint`. The suites run only after the update
 committed `pnpm-lock.yaml` and the root importer's locked linter packages moved. Packages already red on the list in
 `known-red-oxlint-packages.ts` are reported as already red and open no issue.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update"), and issue 6986.

 @module
 */

import {
  LINTER_MOVE_PASS_DEADLINE_MS,
  TYPESCRIPT_CHECK_PARALLEL,
  TYPESCRIPT_CHECK_TIMEOUT_MS,
} from './daily-update-check-bounds.ts';
import {
  resultIsRed,
  verdictOf,
} from './daily-update-check-comparison.ts';
import {
  repositoryFileText,
} from './daily-update-check-before-update.ts';
import { runPool, } from './daily-update-check-run.ts';
import {
  PNPM_LOCK_FILE,
  pnpmImporterMoves,
} from './daily-update-lock-moves.ts';
import { OXLINT_TASK, } from './daily-update-package-check-discovery.ts';
import { knownRedOxlintPackageOf, } from './known-red-oxlint-packages.ts';
import type {
  BeforeUpdate,
  CheckComparison,
  CheckEffects,
  CheckResult,
  LockMove,
  MoveSource,
  PackageCheck,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 The root importer key in `pnpm-lock.yaml`, whose dependencies include the linter's catalog rows.
 */
const ROOT_IMPORTER = '.';

/**
 Whether a locked package name is the linter or one of its parts.

 `oxlint`, its semantic engine `tsrs` and its bindings and plugin API `@oxlint/*` all change what a package's
 `lint:oxlint` run reports.

 @param name - the locked package name

 @returns whether a move of this package is a move of the linter

 @example
 ```ts
 isLinterName('oxlint'); // true
 isLinterName('typescript'); // false
 ```
 */
export function isLinterName(name: string,): boolean {
  return (name === 'oxlint')
    || (name === 'tsrs')
    || name.startsWith('oxlint-',)
    || name.startsWith('@oxlint/',);
}

/**
 The linter packages whose locked versions moved in the root importer of `pnpm-lock.yaml`.

 @param before - lock text before the update

 @param after - lock text after the update

 @returns the linter moves, ordered by name; empty when the linter did not move

 @example
 ```ts
 const moves = linterMovesOf({ before, after });
 ```
 */
export function linterMovesOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
}): readonly LockMove[] {
  if (before === after) return [];
  return pnpmImporterMoves({
    before,
    after,
    importer: ROOT_IMPORTER,
  },)
    .filter(function isLinterMove(move,) {
      return isLinterName(move.name,);
    },);
}

/**
 The root importer's linter moves as a move source for a `lint:oxlint` check's failure after the update.

 @param check - the package check that may have failed

 @param checkEffects - the outside world the checks read

 @param commits - the update's commits before and after

 @returns one move source for a `lint:oxlint` check, else no source

 @example
 ```ts
 const sources = await linterMoveSourceFor({ check, checkEffects, commits, },);
 ```
 */
export async function linterMoveSourceFor({
  check,
  checkEffects,
  commits,
}: {
  readonly check: PackageCheck;
  readonly checkEffects: CheckEffects;
  readonly commits: {
    readonly before: string;
    readonly after: string;
  };
},): Promise<readonly MoveSource[]> {
  if (check.task !== OXLINT_TASK) return [];
  return [{
    source: `${PNPM_LOCK_FILE} root importer`,
    moves: linterMovesOf({
      before: await checkEffects.fileAt({
        commit: commits.before,
        path: PNPM_LOCK_FILE,
      },),
      after: await checkEffects.fileAt({
        commit: commits.after,
        path: PNPM_LOCK_FILE,
      },),
    },),
  },];
}

/**
 The `lint:oxlint` checks for every package that declares that task.

 @param packages - repository-relative package directories that declare `lint:oxlint`

 @param timeoutMs - bound each package's lint run is given

 @returns one check per package, ordered by package directory

 @example
 ```ts
 const checks = linterMoveChecks({ packages: ['package/a/b',], timeoutMs: 600_000 });
 ```
 */
export function linterMoveChecks({
  packages,
  timeoutMs = TYPESCRIPT_CHECK_TIMEOUT_MS,
}: {
  readonly packages: readonly string[];
  readonly timeoutMs?: number;
}): readonly PackageCheck[] {
  return [...packages,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)
    .map(function checkOf(packageDirectory,): PackageCheck {
      return {
        package: packageDirectory,
        kind: 'typescript',
        task: OXLINT_TASK,
        timeoutMs,
      };
    },);
}

/**
 Comparison for one package's `lint:oxlint` run after the linter moved.

 @param run - the check and its result

 @returns the comparison, newly red for a failure outside the known-red list, already red for a listed package, and
   unknown for a stop or skip that says nothing

 @example
 ```ts
 const comparison = linterMoveComparison({ run });
 ```
 */
export function linterMoveComparison(run: {
  readonly check: PackageCheck;
  readonly result: CheckResult;
},): CheckComparison {
  /**
   The check and its result.
   */
  const {
    check,
    result,
  } = run;
  if (resultIsRed(result,)) {
    if (knownRedOxlintPackageOf(check.package,)
      .present) {
      return verdictOf({
        after: result,
        verdict: 'already-red',
        reason: 'it fails after the linter moved and is on the known-red Oxlint list',
      },);
    }
    return verdictOf({
      after: result,
      verdict: 'newly-red',
      reason: 'its lint:oxlint fails after the linter moved in the update',
    },);
  }
  if (result.status === 'passed') {
    return verdictOf({
      after: result,
      verdict: 'still-green',
      reason: 'passes after the linter moved',
    },);
  }
  return verdictOf({
    after: result,
    verdict: 'unknown',
    reason: result.status === 'timed-out'
      ? 'timed out before printing an error, so it is unknown whether it passes'
      : 'did not run, so it is unknown whether it passes',
  },);
}

/**
 Runs every package's `lint:oxlint` when the linter moved in this update, and compares each result.

 Runs no package and reads no lock when the update committed no pnpm lock or moved no linter package.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was taken before the update, with the packages that declare `lint:oxlint` and the lock before

 @param reports - what the update groups did

 @param problems - where problems for the owner are collected

 @returns one comparison per package that ran, in package order; none when the linter did not move or the step failed

 @example
 ```ts
 const comparisons = await linterMoveComparisons({ effects, checkEffects, before, reports, problems: [], });
 ```
 */
export async function linterMoveComparisons({
  effects,
  checkEffects,
  before,
  reports,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
}): Promise<readonly CheckComparison[]> {
  try {
    return await runLinterMoveChecks({
      effects,
      checkEffects,
      before,
      reports,
    },);
  }
  catch (error) {
    // A failure here never fails the update or discards the checks already compared: it is told to the owner and the update goes on without it.
    effects.log(`linting every package after the linter moved failed: ${String(error,)}`,);
    problems.push(`Linting every package after the linter moved failed, and the update went on without it: ${String(error,)}`,);
    return [];
  }
}

/**
 Runs and compares every package's `lint:oxlint` when the linter moved.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was taken before the update

 @param reports - what the update groups did

 @returns one comparison per package that ran

 @example
 ```ts
 const comparisons = await runLinterMoveChecks({ effects, checkEffects, before, reports });
 ```
 */
async function runLinterMoveChecks({
  effects,
  checkEffects,
  before,
  reports,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
}): Promise<readonly CheckComparison[]> {
  /**
   Whether this update committed a pnpm lock, which is the only lock whose move can move the linter.
   */
  const pnpmLockCommitted = reports.some(function committedLock(report,) {
    return report.committed
      .includes(PNPM_LOCK_FILE,);
  },);
  if (!pnpmLockCommitted) return [];
  /**
   The pnpm lock after the update.
   */
  const lockAfter = await repositoryFileText({
    effects,
    path: PNPM_LOCK_FILE,
  },);
  /**
   The linter packages that moved in the root importer.
   */
  const moves = linterMovesOf({
    before: before.pnpmLockBefore,
    after: lockAfter,
  },);
  if (moves.length === 0) return [];
  /**
   The checks to run, one for every package that declares `lint:oxlint`.
   */
  const checks = linterMoveChecks({ packages: before.oxlintPackages, },);
  if (checks.length > 0) {
    effects.log(
      `running lint:oxlint for ${String(checks.length,)} package(s) because the linter moved: ${
        moves.map(function named(move,) {
          return `${move.name} ${move.from} to ${move.to}`;
        },)
          .join('; ',)
      }`,
    );
  }
  /**
   What each package's lint run answered.
   */
  const results = await runPool({
    effects: checkEffects,
    checks,
    workers: TYPESCRIPT_CHECK_PARALLEL,
    deadlineAt: checkEffects.now() + LINTER_MOVE_PASS_DEADLINE_MS,
    log: effects.log,
  },);
  return results.map(function comparisonOf(result,): CheckComparison {
    return linterMoveComparison({
      check: result.check,
      result,
    },);
  },);
}
