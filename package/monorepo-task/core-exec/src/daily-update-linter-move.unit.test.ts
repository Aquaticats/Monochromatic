/**
 Controls for linting every package after the daily update moves the linter: which lock move counts, which packages
 run, what a red package reports, that a known-red package opens no issue, and that the update is kept.

 Every effect is the scripted fixture, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CheckResult,
  dailyUpdateGroups,
  type FirstError,
  KNOWN_RED_OXLINT_PACKAGES,
  linterMoveChecks,
  linterMoveComparison,
  linterMoveComparisons,
  linterMovesOf,
  type PackageCheck,
  runUpdateWithChecks,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  PASSES,
  type ScriptedPass,
} from './daily-update-checks-fixture.ts';

/**
 The root importer key the lock's linter versions live under.
 */
const ROOT_IMPORTER = '.';

/**
 One package whose Oxlint task the fixture offers.
 */
const PACKAGE_A = 'package/linter-fixture/one';

/**
 A second package whose Oxlint task the fixture offers.
 */
const PACKAGE_B = 'package/linter-fixture/two';

/**
 A failed oxlint output with its closing summary, built the way Oxlint prints one.
 */
const FAILED_OXLINT_OUTPUT = [
  '  x typescript(TS2305): Module "x" has no exported member "y".',
  'Found 2 warnings and 1 errors.',
].join('\n',);

/**
 A pnpm lock text with the root importer's linter packages and one package importer.

 @param oxlintVersion - locked version of `oxlint` in the root importer

 @param pluginVersion - locked version of `@oxlint/plugins` in the root importer

 @param typescriptVersion - locked version of `typescript` in the root importer

 @returns the lock text

 @example
 ```ts
 const lock = pnpmLock({ oxlintVersion: '1.96.0', pluginVersion: '1.96.0', typescriptVersion: '6.0.0' });
 ```
 */
function pnpmLock({
  oxlintVersion,
  pluginVersion,
  typescriptVersion,
  tsrsVersion = '7.0.0',
}: {
  readonly oxlintVersion: string;
  readonly pluginVersion: string;
  readonly typescriptVersion: string;
  readonly tsrsVersion?: string;
},): string {
  return [
    "lockfileVersion: '9.0'",
    '',
    'importers:',
    '',
    `  ${ROOT_IMPORTER}:`,
    '    dependencies:',
    '      oxlint:',
    "        specifier: 'catalog:'",
    `        version: ${oxlintVersion}`,
    "      '@oxlint/plugins':",
    "        specifier: 'catalog:'",
    `        version: ${pluginVersion}`,
    '      tsrs:',
    "        specifier: 'catalog:'",
    `        version: ${tsrsVersion}`,
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${typescriptVersion}`,
    '',
    `  ${PACKAGE_A}:`,
    '    devDependencies:',
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${typescriptVersion}`,
    '',
    'packages:',
    '',
  ].join('\n',);
}

/**
 The lock before an update that moves no linter package.
 */
const LOCK_BEFORE: string = pnpmLock({
  oxlintVersion: '1.96.0',
  pluginVersion: '1.96.0',
  typescriptVersion: '6.0.0',
},);

/**
 The lock after an update that moves `oxlint`.
 */
const LOCK_AFTER_OXLINT: string = pnpmLock({
  oxlintVersion: '1.97.0',
  pluginVersion: '1.96.0',
  typescriptVersion: '6.0.0',
},);

/**
 The lock after an update that moves only `typescript`.
 */
const LOCK_AFTER_TYPESCRIPT: string = pnpmLock({
  oxlintVersion: '1.96.0',
  pluginVersion: '1.96.0',
  typescriptVersion: '6.1.0',
},);

/**
 The lock after an update that moves only the type-aware lint engine `tsrs`.
 */
const LOCK_AFTER_TSRS: string = pnpmLock({
  oxlintVersion: '1.96.0',
  pluginVersion: '1.96.0',
  typescriptVersion: '6.0.0',
  tsrsVersion: '7.1.0',
},);

/**
 A fixture with two packages that declare `lint:oxlint`, their type checks, and a pnpm lock move.

 @param after - what the Oxlint task answers after the update

 @param lockAfter - the pnpm lock the update lands

 @param extraChecks - checks to add or replace, keyed by task name

 @returns the effects and the world they act on

 @example
 ```ts
 const { effects, checkEffects, world } = updateMovingLock({ after: PASSES, lockAfter: LOCK_AFTER_OXLINT });
 ```
 */
function updateMovingLock({
  after,
  lockAfter,
  extraChecks = {},
}: {
  readonly after: ScriptedPass;
  readonly lockAfter: string;
  readonly extraChecks?: Readonly<Record<string, { readonly before: ScriptedPass; readonly after: ScriptedPass }>>;
},): ReturnType<typeof fixture> {
  return fixture({
    tracked: {
      'chromapm.lock.json': '{"tools":{}}',
      'pnpm-lock.yaml': LOCK_BEFORE,
    },
    checks: {
      [`//${PACKAGE_A}:lint:types`]: { before: PASSES, after: PASSES, },
      [`//${PACKAGE_A}:lint:oxlint`]: { before: PASSES, after, },
      [`//${PACKAGE_B}:lint:oxlint`]: { before: PASSES, after, },
      ...extraChecks,
    },
    edits: {
      'pants --no-pantsd export-codegen //:deps.update': { 'pnpm-lock.yaml': lockAfter, },
    },
  },);
}

/**
 The Oxlint checks the fixture ran after the update.

 @param world - the fixture world

 @returns each recorded run whose task is `lint:oxlint`

 @example
 ```ts
 const ran = oxlintRuns(world);
 ```
 */
function oxlintRuns(world: ReturnType<typeof fixture>['world'],): readonly {
  readonly key: string;
  readonly pass: string
}[] {
  return world.checksRun.filter(function isOxlint(run,) {
    return run.key.endsWith(':lint:oxlint',);
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: linterMovesOf.name,
      children: [
        it({
          name: 'names a moved root linter package, including its plugins, and ignores another dependency and an unchanged lock',
          fn: async () => {
            expect(linterMovesOf({ before: LOCK_BEFORE, after: LOCK_BEFORE, },),).toStrictEqual([],);
            expect(linterMovesOf({ before: LOCK_BEFORE, after: LOCK_AFTER_TYPESCRIPT, },),).toStrictEqual([],);
            expect(linterMovesOf({ before: LOCK_BEFORE, after: LOCK_AFTER_TSRS, },),).toStrictEqual([{
              name: 'tsrs',
              from: '7.0.0',
              to: '7.1.0',
            },],);
            expect(linterMovesOf({ before: LOCK_BEFORE, after: LOCK_AFTER_OXLINT, },),).toStrictEqual([{
              name: 'oxlint',
              from: '1.96.0',
              to: '1.97.0',
            },],);
            /**
             The lock after a move of the plugin API alone.
             */
            const pluginMoved = pnpmLock({
              oxlintVersion: '1.96.0',
              pluginVersion: '1.97.0',
              typescriptVersion: '6.0.0',
            },);
            expect(linterMovesOf({ before: LOCK_BEFORE, after: pluginMoved, },),).toStrictEqual([{
              name: '@oxlint/plugins',
              from: '1.96.0',
              to: '1.97.0',
            },],);
          },
        },),
      ],
    },),
    describe({
      name: linterMoveChecks.name,
      children: [
        it({
          name: 'makes one TypeScript lint:oxlint check per package, ordered, with the type check bound',
          fn: async () => {
            const checks = linterMoveChecks({ packages: [PACKAGE_B, PACKAGE_A,], },);
            expect(checks.map(function packageOf(check,) {
              return check.package;
            },),).toStrictEqual([PACKAGE_A, PACKAGE_B,],);
            expect(checks.every(function isOxlint(check,) {
              return (check.task === 'lint:oxlint') && (check.kind === 'typescript') && (check.timeoutMs > 0);
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: linterMoveComparison.name,
      children: [
        it({
          name: 'calls a failed lint newly red, a listed package already red, a pass still green, and a stop or skip unknown',
          fn: async () => {
            const check: PackageCheck = {
              package: PACKAGE_A,
              kind: 'typescript',
              task: 'lint:oxlint',
              timeoutMs: 600_000,
            };
            /**
             One check result with the given status and first error.
             */
            const resultOf = ({
              status = 'failed',
              firstError,
            }: {
              readonly status?: CheckResult['status'];
              readonly firstError?: FirstError
            },): CheckResult => ({
              check,
              status,
              seconds: 1,
              ...(firstError === undefined ? {} : { firstError, }),
            });
            expect(linterMoveComparison({ check, result: resultOf({},), },).verdict,).toBe('newly-red',);
            expect(linterMoveComparison({
              check,
              result: resultOf({
                status: 'timed-out',
                firstError: { code: '', message: 'm', excerpt: 'error: m', },
              },),
            },).verdict,).toBe('newly-red',);
            expect(linterMoveComparison({ check, result: resultOf({ status: 'passed', },), },).verdict,).toBe('still-green',);
            expect(linterMoveComparison({ check, result: resultOf({ status: 'timed-out', },), },).verdict,).toBe('unknown',);
            expect(linterMoveComparison({ check, result: resultOf({ status: 'not-run', },), },).verdict,).toBe('unknown',);
            /**
             The first package on the known-red list, when the tree carries any.
             */
            const [red,] = KNOWN_RED_OXLINT_PACKAGES;
            if (red !== undefined) {
              expect(linterMoveComparison({
                check: {
                  ...check,
                  package: red.package,
                },
                result: resultOf({},),
              },).verdict,).toBe('already-red',);
            }
          },
        },),
      ],
    },),
    describe({
      name: runUpdateWithChecks.name,
      children: [
        it({
          name: 'runs lint:oxlint for every package that declares it after the linter moves, and no other package\'s task',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_OXLINT,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            expect(world.commits[0]?.paths,).toContain('pnpm-lock.yaml',);
            expect(oxlintRuns(world,).map(function keyOf(run,) {
              return `${run.pass}:${run.key}`;
            },),).toStrictEqual([
              `after://${PACKAGE_A}:lint:oxlint`,
              `after://${PACKAGE_B}:lint:oxlint`,
            ],);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain('the last full Rust pass ran at');
          },
        },),
        it({
          name: 'runs no Oxlint task and asks gh for nothing when the pnpm lock moved only another package',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_TYPESCRIPT,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(oxlintRuns(world,),).toEqual([],);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications.length,).toBe(1,);
          },
        },),
        it({
          name: 'opens one fix-forward issue for a package whose lint fails after the linter moved, naming the linter move and the command',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: { exitCode: 1, output: FAILED_OXLINT_OUTPUT, },
              lockAfter: LOCK_AFTER_OXLINT,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = world.ghCalls.filter(function isCreate(call,) {
              return call.args[1] === 'create';
            },);
            expect(creates.length,).toBe(2,);
            expect(creates[0]?.args,).toContain('needs-triage',);
            expect(creates[0]?.args.join(' ',),).toContain(`${PACKAGE_A}: lint:oxlint`,);
            const body = creates[0]?.stdin ?? '';
            expect(body,).toContain('`oxlint` 1.96.0 to 1.97.0',);
            expect(body,).toContain(`pants --no-pantsd export-codegen //${PACKAGE_A}:lint.oxlint`,);
            expect(world.notifications.length,).toBe(1,);
          },
        },),
        it({
          name: 'keeps the update and tells the owner when reading the linter packages fails',
          fn: async () => {
            const { effects, checkEffects, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_OXLINT,
            },);
            /**
             The problems the failed linter step reports to the owner.
             */
            const problems: string[] = [];
            /**
             What the step answered when its clock could not be read for it.
             */
            const comparisons = await linterMoveComparisons({
              effects,
              checkEffects: {
                ...checkEffects,
                now: function brokenClock() {
                  throw new Error('clock unavailable',);
                },
              },
              before: {
                headBefore: 'c0',
                externalBefore: new Map(),
                checks: [],
                unitTestPackages: [],
                oxlintPackages: [PACKAGE_A,],
                pnpmLockBefore: pnpmLock({
                  oxlintVersion: '1.95.0',
                  pluginVersion: '1.96.0',
                  typescriptVersion: '6.0.0',
                },),
                checkState: {
                  kind: 'present',
                  failedPackages: [],
                  lastFullRustPassAt: '2026-12-20T00:14:00.000Z',
                },
              },
              reports: [{
                name: 'dependencies',
                outcome: 'landed',
                committed: ['pnpm-lock.yaml',],
                commit: 'c1',
                problems: [],
                heldTools: [],
              },],
              problems,
            },);
            expect(comparisons,).toStrictEqual([],);
            expect(problems.length,).toBe(1,);
            expect(problems[0],).toContain('Linting every package after the linter moved failed',);
            expect(problems[0],).toContain('clock unavailable',);
          },
        },),
        it({
          name: 'treats a failing package on the known-red list as already red, so it opens no issue',
          fn: async () => {
            const [red,] = KNOWN_RED_OXLINT_PACKAGES;
            if (red === undefined) {
              // No package is listed on this tree, so there is no already-red entry to classify.
              return;
            }
            const { effects, checkEffects, world, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_OXLINT,
              extraChecks: {
                [`//${red.package}:lint:oxlint`]: { before: PASSES, after: { exitCode: 1, output: FAILED_OXLINT_OUTPUT, }, },
              },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications.length,).toBe(1,);
            expect(result.checks.alreadyRed.map(function packageOf(entry,) {
              return entry.check.package;
            },),).toContain(red.package,);
          },
        },),
        it({
          name: 'stops a lint run that does not end at its bound, names it in the notification and opens no issue',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: { exitCode: 1, timedOut: true, seconds: 600, },
              lockAfter: LOCK_AFTER_OXLINT,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.ghCalls,).toEqual([],);
            expect(result.checks.unknown.map(function packageOf(entry,) {
              return entry.check.package;
            },),).toStrictEqual([PACKAGE_A, PACKAGE_B,],);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain(`${PACKAGE_A} lint:oxlint`,);
          },
        },),
      ],
    },),
  ],
},);
