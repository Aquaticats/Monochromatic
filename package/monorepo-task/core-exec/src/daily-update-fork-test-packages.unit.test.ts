/**
 Controls for the unit tests of fuzz packages whose original moved in the update: which packages are read as comparing
 a workspace fork with its original from their own declarations, when the update runs their unit suites, what a red
 suite reports, what a suite that does not end says, and that a lock move touching none of them runs nothing.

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
  forkOriginalsOf,
  forkTestComparison,
  MOVED_ORIGINAL_TEST_TIMEOUT_MS,
  movedForkTests,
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
 Package directory of the matcher fork's fuzz sidecar.
 */
const MATCHER_FUZZ = 'package/upstream-fork/matcher.fuzz';

/**
 Package directory of the conf fork's fuzz sidecar, which compares with a vendored upstream snapshot rather than a
 locked dependency.
 */
const CONF_FUZZ = 'package/upstream-fork/conf.fuzz';

/**
 Package directory of the deepmerge-ts sidecar, which verifies the upstream package alone and has no workspace fork.
 */
const DEEPMERGE_FUZZ = 'package/upstream-fork/deepmerge-ts.fuzz';

/**
 The declaration of a fuzz package that declares a workspace fork and its original.
 */
const MATCHER_DECLARATION: string = JSON.stringify({
  name: '@monochromatic-dev/upstream-fork-matcher.fuzz',
  devDependencies: {
    '@monochromatic-dev/upstream-fork-matcher': 'workspace:*',
    matcher: 'catalog:',
  },
},);

/**
 The declaration of a fuzz package that declares its workspace fork but no locked original, as `conf.fuzz` does.
 */
const CONF_DECLARATION: string = JSON.stringify({
  name: '@monochromatic-dev/upstream-fork-conf.fuzz',
  devDependencies: {
    '@monochromatic-dev/upstream-fork-conf': 'workspace:*',
  },
},);

/**
 The declaration of a fuzz package that declares an upstream package but no workspace fork, as `deepmerge-ts.fuzz`
 does.
 */
const DEEPMERGE_DECLARATION: string = JSON.stringify({
  name: '@monochromatic-dev/upstream-fork-deepmerge-ts.fuzz',
  devDependencies: {
    'deepmerge-ts': 'catalog:',
  },
},);

/**
 A failed unit-test record the test harness prints: built from `formatRecord` at
 `package/logger/core/src/sink/console.ts:213` and the `failLogger.error` call at
 `package/test-harness/core/src/describe.ts:438`, not a capture of a run.
 */
const FAILED_SUITE_OUTPUT: string = [
  '[error] [2026-12-16T02:25:43.909Z] [upstream matcher parity] [matcher verdicts match upstream matcher on every generated case] [FAIL] (219ms) Error: expected 1 to equal 2',
].join('\n',);

/**
 A pnpm lock text with the matcher and quick-lru fuzz importers.

 @param matcherVersion - version of the original `matcher` locked for the matcher fuzz package

 @param quickLruVersion - version of the original `quick-lru` locked for the quick-lru fuzz package

 @param typescriptVersion - version of `typescript` locked for the matcher fuzz package, which is no original

 @returns lock text

 @example
 ```ts
 pnpmLock({ matcherVersion: '7.0.0', quickLruVersion: '8.0.0', typescriptVersion: '5.9.0', },);
 ```
 */
function pnpmLock({
  matcherVersion,
  quickLruVersion,
  typescriptVersion,
}: {
  readonly matcherVersion: string;
  readonly quickLruVersion: string;
  readonly typescriptVersion: string;
},): string {
  return [
    "lockfileVersion: '9.0'",
    '',
    'importers:',
    '',
    '  package/upstream-fork/matcher.fuzz:',
    '    devDependencies:',
    "      '@monochromatic-dev/upstream-fork-matcher':",
    '        specifier: workspace:*',
    '        version: link:../matcher',
    '      matcher:',
    "        specifier: 'catalog:'",
    `        version: ${matcherVersion}`,
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${typescriptVersion}`,
    '',
    '  package/upstream-fork/quick-lru.fuzz:',
    '    devDependencies:',
    "      '@monochromatic-dev/upstream-fork-quick-lru':",
    '        specifier: workspace:*',
    '        version: link:../quick-lru',
    '      quick-lru:',
    "        specifier: 'catalog:'",
    `        version: ${quickLruVersion}`,
    '',
    'packages:',
    '',
  ].join('\n',);
}

/**
 The lock before an update that moves no original.
 */
const LOCK_BEFORE: string = pnpmLock({
  matcherVersion: '7.0.0',
  quickLruVersion: '8.0.0',
  typescriptVersion: '5.9.0',
},);

/**
 The lock after an update that moves `matcher`.
 */
const LOCK_AFTER_MATCHER: string = pnpmLock({
  matcherVersion: '8.0.0',
  quickLruVersion: '8.0.0',
  typescriptVersion: '5.9.0',
},);

/**
 The lock after an update that moves only `typescript`, which is no original of any fork.
 */
const LOCK_AFTER_TYPESCRIPT: string = pnpmLock({
  matcherVersion: '7.0.0',
  quickLruVersion: '8.0.0',
  typescriptVersion: '6.0.0',
},);

/**
 A fixture with the three fuzz packages' declarations, their unit test tasks, and a pnpm lock move.

 @param after - what the matcher fuzz suite answers after the update

 @param lockAfter - the pnpm lock the update lands

 @returns the effects and the world they act on

 @example
 ```ts
 const { effects, checkEffects, world, } = updateMovingLock({ after: PASSES, lockAfter: LOCK_AFTER_MATCHER, },);
 ```
 */
function updateMovingLock({
  after,
  lockAfter,
}: {
  readonly after: ScriptedPass;
  readonly lockAfter: string;
},): ReturnType<typeof fixture> {
  return fixture({
    tracked: {
      'chromapm.lock.json': '{"tools":{}}',
      'pnpm-lock.yaml': LOCK_BEFORE,
      [`${MATCHER_FUZZ}/package.json`]: MATCHER_DECLARATION,
      [`${CONF_FUZZ}/package.json`]: CONF_DECLARATION,
      [`${DEEPMERGE_FUZZ}/package.json`]: DEEPMERGE_DECLARATION,
    },
    checks: {
      [`//${MATCHER_FUZZ}:test:unit`]: { before: PASSES, after, },
      [`//${CONF_FUZZ}:test:unit`]: { before: PASSES, after: PASSES, },
      [`//${DEEPMERGE_FUZZ}:test:unit`]: { before: PASSES, after: PASSES, },
    },
    edits: {
      'pants --no-pantsd export-codegen //:deps.update': { 'pnpm-lock.yaml': lockAfter, },
    },
  },);
}

/**
 The unit test checks the fixture ran after the update.

 @param world - the fixture world

 @returns each check recorded, keeping only unit test suites

 @example
 ```ts
 const ran = unitSuitesRun(world,);
 ```
 */
function unitSuitesRun(world: ReturnType<typeof fixture>['world'],): readonly {
  readonly key: string;
  readonly pass: string;
  readonly timeoutMs: number
}[] {
  return world.checksRun.filter(function isUnitSuite(run,) {
    return run.key.endsWith(':test:unit',);
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: forkOriginalsOf.name,
      children: [
        it({
          name: 'reads the original of a workspace fork from the package declaration and ignores a package that declares only one side',
          fn: async () => {
            expect(forkOriginalsOf({ declaration: MATCHER_DECLARATION, }),).toEqual(['matcher',],);
            expect(forkOriginalsOf({ declaration: CONF_DECLARATION, }),).toEqual([],);
            expect(forkOriginalsOf({ declaration: DEEPMERGE_DECLARATION, }),).toEqual([],);
            expect(forkOriginalsOf({ declaration: '', }),).toEqual([],);
          },
        },),
        it({
          name: 'reads a workspace fork from the dependencies field too, ignores one whose original is not declared and orders several originals',
          fn: async () => {
            const twoForks = JSON.stringify({
              dependencies: {
                '@monochromatic-dev/upstream-fork-zeta': 'workspace:*',
                zeta: '^1.0.0',
              },
              devDependencies: {
                '@monochromatic-dev/upstream-fork-alpha': 'workspace:*',
                alpha: 'catalog:',
              },
            },);
            const originalOnly = JSON.stringify({ devDependencies: { matcher: 'catalog:', }, },);
            expect(forkOriginalsOf({ declaration: twoForks, }),).toEqual(['alpha', 'zeta',],);
            expect(forkOriginalsOf({ declaration: originalOnly, }),).toEqual([],);
            expect(forkOriginalsOf({ declaration: '{"name":"x"}', }),).toEqual([],);
          },
        },),
        it({
          name: 'reads nothing from a declaration that does not parse, and names the failure on standard error',
          fn: async () => {
            expect(forkOriginalsOf({ declaration: '{not json', }),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: movedForkTests.name,
      children: [
        it({
          name: 'returns no check when the lock is unchanged or when the moved dependency is not an original',
          fn: async () => {
            const packages = [{ package: MATCHER_FUZZ, originals: ['matcher',], },];
            expect(movedForkTests({ packages, lockBefore: LOCK_BEFORE, lockAfter: LOCK_BEFORE, },),).toEqual([],);
            expect(movedForkTests({ packages, lockBefore: LOCK_BEFORE, lockAfter: LOCK_AFTER_TYPESCRIPT, },),).toEqual([],);
          },
        },),
        it({
          name: 'names every original of the package that moved in the check it returns',
          fn: async () => {
            const [check,] = movedForkTests({
              packages: [{ package: MATCHER_FUZZ, originals: ['quick-lru', 'matcher',], },],
              lockBefore: LOCK_BEFORE,
              lockAfter: LOCK_AFTER_MATCHER,
            },);
            expect(check?.originalPackages,).toEqual(['matcher',],);
            expect(check?.task,).toBe('test:unit',);
            expect(check?.timeoutMs,).toBe(MOVED_ORIGINAL_TEST_TIMEOUT_MS,);
          },
        },),
      ],
    },),
    describe({
      name: forkTestComparison.name,
      children: [
        it({
          name: 'calls a failed suite and a stopped suite that printed an error newly red, a pass still green, and a stop that printed none or a skipped suite unknown',
          fn: async () => {
            const check: PackageCheck = {
              package: MATCHER_FUZZ,
              kind: 'typescript',
              task: 'test:unit',
              timeoutMs: MOVED_ORIGINAL_TEST_TIMEOUT_MS,
              originalPackages: ['matcher',],
            };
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
            expect(forkTestComparison({ check, result: resultOf({},), },).verdict,).toBe('newly-red',);
            expect(forkTestComparison({
              check,
              result: resultOf({
                status: 'timed-out',
                firstError: { code: '', message: 'm', excerpt: 'error: m', },
              },),
            },).verdict,).toBe('newly-red',);
            expect(
              forkTestComparison({ check, result: resultOf({ status: 'passed', },), },).verdict,
            ).toBe('still-green',);
            expect(
              forkTestComparison({ check, result: resultOf({ status: 'timed-out', },), },).verdict,
            ).toBe('unknown',);
            expect(
              forkTestComparison({ check, result: resultOf({ status: 'not-run', },), },).verdict,
            ).toBe('unknown',);
          },
        },),
      ],
    },),
    describe({
      name: runUpdateWithChecks.name,
      children: [
        it({
          name: 'runs the unit suite of a fuzz package whose original moved, and no other package\'s, with the measured bound and the update kept',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_MATCHER,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            expect(world.commits[0]?.paths,).toContain('pnpm-lock.yaml',);
            const ran = unitSuitesRun(world,);
            expect(ran.map((run,) => `${run.pass}:${run.key}`,),).toEqual([`after://${MATCHER_FUZZ}:test:unit`,],);
            expect(ran[0]?.timeoutMs,).toBe(MOVED_ORIGINAL_TEST_TIMEOUT_MS,);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications,).toEqual([],);
          },
        },),
        it({
          name: 'runs nothing and asks gh for nothing when the pnpm lock moved something other than an original',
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
            expect(world.commits.length,).toBe(1,);
            expect(unitSuitesRun(world,),).toEqual([],);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications,).toEqual([],);
          },
        },),
        it({
          name: 'opens the fix-forward issue for a red suite whose original moved and tells the owner in one notification',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: { exitCode: 1, output: FAILED_SUITE_OUTPUT, },
              lockAfter: LOCK_AFTER_MATCHER,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            const creates = world.ghCalls.filter(function isCreate(call,) {
              return call.args[1] === 'create';
            },);
            expect(creates.length,).toBe(1,);
            expect(creates[0]?.args,).toContain('needs-triage',);
            expect(creates[0]?.args.join(' ',),).toContain(`${MATCHER_FUZZ}: test:unit`,);
            const body = creates[0]?.stdin ?? '';
            expect(body,).toContain(`its original \`matcher\` moved in this update`,);
            expect(body,).toContain('`matcher` 7.0.0 to 8.0.0',);
            expect(body,).toContain(`pants --no-pantsd export-codegen //${MATCHER_FUZZ}:test.unit`,);
            expect(body,).toContain('[FAIL]',);
            expect(body,).toContain('toolchain daily update report',);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain(MATCHER_FUZZ,);
            expect(world.notifications[0]?.body,).toContain('issue opened',);
            expect(world.pending,).toEqual([],);
          },
        },),
        it({
          name: 'keeps the update and tells the owner when reading the fork packages fails',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: PASSES,
              lockAfter: LOCK_AFTER_MATCHER,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects: {
                ...checkEffects,
                readDeclaration: () => Promise.reject(new Error('declaration store unavailable',),),
              },
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            expect(world.ghCalls,).toEqual([],);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain('Testing the fuzz packages whose original moved failed',);
            expect(world.notifications[0]?.body,).toContain('declaration store unavailable',);
          },
        },),
        it({
          name: 'stops a suite that does not end at its bound, names it in the notification and opens no issue',
          fn: async () => {
            const { effects, checkEffects, world, } = updateMovingLock({
              after: { exitCode: 1, timedOut: true, seconds: 180, },
              lockAfter: LOCK_AFTER_MATCHER,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            const ran = unitSuitesRun(world,);
            expect(ran.length,).toBe(1,);
            expect(ran[0]?.timeoutMs,).toBe(MOVED_ORIGINAL_TEST_TIMEOUT_MS,);
            expect(world.ghCalls,).toEqual([],);
            expect(result.checks.unknown.map((entry,) => entry.check.package,),).toEqual([MATCHER_FUZZ,],);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain(`${MATCHER_FUZZ} test:unit`,);
            expect(world.notifications[0]?.body,).toContain('timed out before printing an error',);
          },
        },),
      ],
    },),
  ],
},);
