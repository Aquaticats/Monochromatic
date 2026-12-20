/**
 The packages whose unit tests compare a fork with its original, and the checks that run when one of those originals
 moved in the update.

 Which packages those are is read from what each package declares in its `package.json`, never from a list of names: a
 package that declares both a workspace fork `@monochromatic-dev/upstream-fork-<name>` and the original `<name>` its
 fork replaces compares the two. The suite runs only for a package whose original moved in the pnpm lock, and only after
 the update committed; a lock move that touches none of them runs no suite.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  MOVED_ORIGINAL_TEST_PARALLEL,
  MOVED_ORIGINAL_TEST_TIMEOUT_MS,
} from './daily-update-check-bounds.ts';
import { runPool, } from './daily-update-check-run.ts';
import { pnpmImporterMoves, } from './daily-update-lock-moves.ts';
import { UNIT_TEST_TASK, } from './daily-update-package-check-discovery.ts';
import type {
  CheckEffects,
  CheckResult,
  LockMove,
  PackageCheck,
} from './daily-update-package-check-types.ts';

/**
 Prefix every workspace fork package's name carries.
 */
const WORKSPACE_FORK_PREFIX = '@monochromatic-dev/upstream-fork-';

/**
 Fields of a `package.json` that declare its dependencies.
 */
const DEPENDENCY_FIELDS: readonly string[] = [
  'dependencies',
  'devDependencies',
];

/**
 A package that declares a workspace fork and its original.
 */
export type ForkTestPackage = {
  /**
   Repository-relative package directory.
   */
  readonly package: string;
  /**
   Original upstream packages its workspace forks replace and that it declares, ordered.
   */
  readonly originals: readonly string[];
};

/**
 The names a `package.json` declares as dependencies or devDependencies.

 @param declaration - parsed `package.json` value

 @returns the declared names

 @example
 ```ts
 dependencyNamesOf({ devDependencies: { matcher: 'catalog:', }, },); // ['matcher']
 ```
 */
function dependencyNamesOf(declaration: unknown,): ReadonlySet<string> {
  /**
   Names found so far.
   */
  const names = new Set<string>();
  if (((typeof declaration) !== 'object') || (declaration === null))
    return names;
  for (const field of DEPENDENCY_FIELDS) {
    /**
     The field's value.
     */
    const value: unknown = Reflect.get(
      declaration,
      field,
    );
    if (((typeof value) !== 'object') || (value === null))
      continue;
    for (const name of Object.keys(value,))
      names.add(name,);
  }
  return names;
}

/**
 Parses a package declaration, or answers nothing when its text does not parse.

 @param declaration - text of the package's `package.json`

 @param declarationPath - repository-relative path of the declaration, or empty when the caller knows none

 @returns the parsed value, or `undefined`

 @example
 ```ts
 const parsed = parsedDeclaration({ text: '{"name":"x"}', declarationPath: 'package/a/b/package.json', });
 ```
 */
function parsedDeclaration({
  declaration,
  declarationPath,
}: {
  readonly declaration: string;
  readonly declarationPath: string;
},): unknown {
  try {
    return JSON.parse(declaration,);
  }
  catch (error) {
    // A declaration that does not parse names no dependencies, so no fork it declares can be found.
    process.stderr
      .write(`daily-update: ${
        declarationPath === '' ? 'a package declaration' : `the package declaration ${declarationPath}`
      } did not parse, so it is not read as comparing a fork with its original: ${String(error,)}\n`,);
    return undefined;
  }
}

/**
 The original dependencies a package declares beside a workspace fork of them.

 Reads only the package's own declaration: a workspace fork named `@monochromatic-dev/upstream-fork-<name>` counts when
 the package also declares `<name>` in its dependencies or devDependencies, so a package that only vendors an upstream
 copy is not one the lock can move.

 @param declaration - text of the package's `package.json`, empty when it has none

 @param declarationPath - repository-relative path of the declaration, or empty when the caller knows none

 @returns the original package names, ordered; empty when the package compares no fork with a locked original

 @example
 ```ts
 const originals = forkOriginalsOf({ declaration: '{"devDependencies":{"@monochromatic-dev/upstream-fork-matcher":"workspace:*","matcher":"catalog:"}}', }); // ['matcher']
 ```
 */
export function forkOriginalsOf({
  declaration,
  declarationPath = '',
}: {
  readonly declaration: string;
  readonly declarationPath?: string;
},): readonly string[] {
  if (declaration === '')
    return [];
  /**
   Every dependency name the package declares.
   */
  const names = dependencyNamesOf(parsedDeclaration({
    declaration,
    declarationPath,
  },),);
  /**
   The originals found so far.
   */
  const originals: string[] = [];
  for (const name of names) {
    if ((!name.startsWith(WORKSPACE_FORK_PREFIX,)) || (!names.has(name.slice(WORKSPACE_FORK_PREFIX.length,))))
      continue;
    originals.push(name.slice(WORKSPACE_FORK_PREFIX.length,),);
  }
  return originals.toSorted();
}

/**
 Every package in the given directories that declares a workspace fork and its original, each once.

 @param directories - repository-relative package directories that declare a unit test suite

 @param checkEffects - the outside world, read for each package's declaration

 @returns the packages, ordered as the directories were

 @example
 ```ts
 const packages = await forkTestPackages({ directories: ['package/a/b',], checkEffects, },);
 ```
 */
export async function forkTestPackages({
  directories,
  checkEffects,
}: {
  readonly directories: readonly string[];
  readonly checkEffects: Pick<CheckEffects, 'readDeclaration'>;
},): Promise<readonly ForkTestPackage[]> {
  /**
   What each package's declaration answered.
   */
  const declared = await Promise.all(directories.map(async function originalsAt(directory,): Promise<ForkTestPackage> {
    /**
     The originals its declaration names, none when it compares no fork with a locked original.
     */
    const originals = forkOriginalsOf({
      declaration: await checkEffects.readDeclaration(directory,),
      declarationPath: `${directory}/package.json`,
    },);
    return {
      package: directory,
      originals,
    };
  },),);
  return declared.filter(function hasOriginals(entry,) {
    /**
     The originals this package's declaration names.
     */
    const { originals, } = entry;
    return originals.length > 0;
  },);
}

/**
 The unit test check for each package whose original moved in the pnpm lock, ordered by package.

 @param packages - packages that compare a fork with its original

 @param lockBefore - text of `pnpm-lock.yaml` before the update

 @param lockAfter - text of `pnpm-lock.yaml` after the update

 @param timeoutMs - bound each suite is given

 @returns one check per package whose original moved, each naming the originals that moved

 @example
 ```ts
 const checks = movedForkTests({ packages, lockBefore, lockAfter, timeoutMs: 180_000, },);
 ```
 */
export function movedForkTests({
  packages,
  lockBefore,
  lockAfter,
  timeoutMs = MOVED_ORIGINAL_TEST_TIMEOUT_MS,
}: {
  readonly packages: readonly ForkTestPackage[];
  readonly lockBefore: string;
  readonly lockAfter: string;
  readonly timeoutMs?: number;
}): readonly PackageCheck[] {
  if (lockBefore === lockAfter)
    return [];
  /**
   Checks found so far.
   */
  const checks: PackageCheck[] = [];
  for (const forkTestPackage of packages) {
    /**
     Moves of this package's own locked dependencies.
     */
    const moves: readonly LockMove[] = pnpmImporterMoves({
      before: lockBefore,
      after: lockAfter,
      importer: forkTestPackage.package,
    },);
    /**
     The originals of this package that moved, ordered.
     */
    const moved = forkTestPackage.originals
      .filter(function didMove(original,) {
        return moves.some(function named(move,) {
          return move.name === original;
        },);
      },);
    if (moved.length === 0)
      continue;
    checks.push({
      package: forkTestPackage.package,
      kind: 'typescript',
      task: UNIT_TEST_TASK,
      timeoutMs,
      originalPackages: moved,
    },);
  }
  return checks;
}

/**
 One moved-original unit test suite with how it ended.
 */
export type MovedForkTestRun = {
  /**
   The suite's check.
   */
  readonly check: PackageCheck;
  /**
   How it ended.
   */
  readonly result: CheckResult;
};

/**
 Runs each moved-original unit test suite within its own bound and the step's deadline.

 @param checkEffects - the outside world

 @param checks - the suites to run

 @param deadlineAt - clock time after which a suite that has not started is skipped

 @param log - writes one journal line per suite

 @returns one run per check, in the order given

 @example
 ```ts
 const runs = await runMovedForkTests({ checkEffects, checks, deadlineAt, log, },);
 ```
 */
export async function runMovedForkTests({
  checkEffects,
  checks,
  deadlineAt,
  log,
}: {
  readonly checkEffects: CheckEffects;
  readonly checks: readonly PackageCheck[];
  readonly deadlineAt: number;
  readonly log: (line: string,) => void;
},): Promise<readonly MovedForkTestRun[]> {
  /**
   Results in the order of `checks`.
   */
  const results = await runPool({
    effects: checkEffects,
    checks,
    workers: MOVED_ORIGINAL_TEST_PARALLEL,
    deadlineAt,
    log,
  },);
  /**
   Each check with its result.
   */
  const runs: MovedForkTestRun[] = [];
  for (const [index, check,] of checks.entries()) {
    /**
     This check's result.
     */
    const result = results[index];
    if (result === undefined)
      throw new Error(`the pool returned no result for ${check.package} ${check.task}`,);
    runs.push({
      check,
      result,
    },);
  }
  return runs;
}
