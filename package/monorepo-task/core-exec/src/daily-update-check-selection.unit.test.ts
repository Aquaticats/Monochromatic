/**
 Controls for the daily update checking only what it moved: the recorded failed package list, the selection from the
 update's own lock moves and workspace dependents, the weekly full Rust pass, the TypeScript compiler move, and the
 unknown results that never count as a break.

 Every update effect is the scripted fixture, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdtempDisposable,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  dailyUpdateGroups,
  decodeCheckState,
  encodeCheckState,
  FAILED_PACKAGES_PATH,
  type PackageCheck,
  readCheckState,
  resultOutcomeOf,
  runUpdateWithChecks,
  selectChecksFromFacts,
  writeCheckState,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_WALL_NOW,
  PASSES,
} from './daily-update-checks-fixture.ts';

//region Fixtures

/**
 A full Rust pass time one day before the fixture's wall clock, so the weekly pass is not due.
 */
const RECENT_RUST_PASS = '2026-12-20T00:14:00.000Z';

/**
 A Pants store failure line copied from
 `doc/troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md`,
 section "Symptom".
 */
const STORE_FAILURE_LINE =
  'IntrinsicError: Snapshot failed: Failed to digest inputs: Throw { val: Error making env for store at "~/.cache/pants/lmdb_store/files/f": MDB_INVALID: File is not an LMDB file';

/**
 A Cargo lock text with one crate at a version.

 @param version - version of the crate

 @returns the lock text
 */
function cargoLock(version: string,): string {
  return `[[package]]\nname = "zbus"\nversion = "${version}"\n`;
}

/**
 A pnpm lock text with a root importer and two package importers.

 @param versions - locked version of the named root dependencies and the first package's typescript

 @returns the lock text
 */
function pnpmLock({
  typescript = '7.1.2',
  oxlint = '1.98.0',
  movedPackage = '1.0.0',
}: {
  readonly typescript?: string;
  readonly oxlint?: string;
  readonly movedPackage?: string;
},): string {
  return [
    "lockfileVersion: '9.0'",
    '',
    'importers:',
    '',
    '  .:',
    '    dependencies:',
    '      oxlint:',
    "        specifier: 'catalog:'",
    `        version: ${oxlint}`,
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${typescript}`,
    '',
    '  package/a/core:',
    '    devDependencies:',
    '      zbus:',
    "        specifier: 'catalog:'",
    `        version: ${movedPackage}`,
    '',
    'packages:',
    '',
  ].join('\n',);
}

/**
 A minimal check of one package.

 @param packageDirectory - package directory

 @param kind - check kind

 @returns the check

 @example
 ```ts
 checkOf({ packageDirectory: 'package/a/core', kind: 'rust', });
 ```
 */
function checkOf({
  packageDirectory,
  kind,
}: {
  readonly packageDirectory: string;
  readonly kind: PackageCheck['kind'];
},): PackageCheck {
  return {
    package: packageDirectory,
    kind,
    task: kind === 'rust' ? 'lint:clippy' : 'lint:types',
    timeoutMs: 1_000,
  };
}

/**
 A declaration of one workspace package.

 @param name - package name

 @param dependencies - workspace dependencies by name

 @returns declaration text
 */
function declarationOf(name: string, dependencies: readonly string[] = [],): string {
  return JSON.stringify({
    name,
    dependencies: Object.fromEntries(dependencies.map(function entry(dependency,) {
      return [dependency, 'workspace:*',];
    },),),
  },);
}

/**
 Facts selecting over a moved Cargo lock and the workspace graph of three packages.

 @param options - the changed lock path and the toolchain lock pair

 @returns the facts

 @example
 ```ts
 const facts = selectionFacts({});
 ```
 */
function selectionFacts({
  cargoLocks = new Map([['package/a/core', { before: cargoLock('1.0.0',), after: cargoLock('1.1.0',), },],]),
  pnpmLockPair = { before: '', after: '', },
  toolchainLock = { before: '{"tools":{}}', after: '{"tools":{}}', },
  changedPaths = ['package/a/core/Cargo.lock',],
  checks = [
    checkOf({ packageDirectory: 'package/a/core', kind: 'rust', }),
    checkOf({ packageDirectory: 'package/b/mid', kind: 'typescript', }),
    checkOf({ packageDirectory: 'package/c/top', kind: 'typescript', }),
    checkOf({ packageDirectory: 'package/d/other', kind: 'rust', }),
  ],
}: {
  readonly cargoLocks?: ReadonlyMap<string, { readonly before: string; readonly after: string; }>;
  readonly pnpmLockPair?: { readonly before: string; readonly after: string; };
  readonly toolchainLock?: { readonly before: string; readonly after: string; };
  readonly changedPaths?: readonly string[];
  readonly checks?: readonly PackageCheck[];
} = {},) {
  return {
    checks,
    state: {
      kind: 'present' as const,
      failedPackages: [],
      lastFullRustPassAt: RECENT_RUST_PASS,
    },
    nowIso: FIXTURE_WALL_NOW,
    changedPaths,
    pnpmLock: pnpmLockPair,
    toolchainLock,
    manifests: [
      { path: 'package/a/core/package.json', text: declarationOf('@scope/core',), },
      { path: 'package/a/core/Cargo.toml', text: '[package]\nname = "core"\n', },
      { path: 'package/b/mid/package.json', text: declarationOf('@scope/mid', ['@scope/core',],), },
      { path: 'package/c/top/package.json', text: declarationOf('@scope/top', ['@scope/mid',],), },
      { path: 'package/d/other/package.json', text: declarationOf('@scope/other',), },
      { path: 'package/d/other/Cargo.toml', text: '[package]\nname = "other"\n', },
    ],
    cargoLocks,
  };
}

/**
 The selected package directories of a selection.

 @param selection - the selection

 @returns the package directories, ordered and distinct
 */
function selectedPackages(selection: ReturnType<typeof selectChecksFromFacts>,): readonly string[] {
  return [...new Set(selection.selected.map(function packageOf(entry,) {
    return entry.package;
  },),),].toSorted();
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Point 1: the recorded failed package list
    describe({
      name: 'the recorded failed package list',
      children: [
        it({
          name: 'lives under the checkout cache, round-trips by rename and reads a lost file as missing',
          fn: async () => {
            await using disposable = await mkdtempDisposable(join(
              scratchRoot(),
              'daily-update-check-state-',
            ),);
            /**
             Absolute path of the state file in the disposable folder.
             */
            const path = join(
              disposable.path,
              '.cache',
              'chromapm-daily-update-failed-packages.json',
            );
            expect((await readCheckState(path,)).kind,).toBe('missing',);
            await writeCheckState({
              path,
              state: {
                failedPackages: ['package/b/two', 'package/a/one', 'package/a/one',],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
            },);
            expect(await readCheckState(path,),).toEqual({
              kind: 'present',
              failedPackages: ['package/a/one', 'package/b/two',],
              lastFullRustPassAt: RECENT_RUST_PASS,
            },);
            const cacheFiles = await readdir(join(
              disposable.path,
              '.cache',
            ),);
            expect(cacheFiles,).toEqual(['chromapm-daily-update-failed-packages.json',],);
            expect(decodeCheckState('not json',).kind,).toBe('unreadable',);
            expect(decodeCheckState('{"failedPackages":["not/a/package"],"lastFullRustPassAt":"2026-12-21T00:00:00.000Z"}',).kind,).toBe(
              'unreadable',
            );
            expect(encodeCheckState({
              failedPackages: ['package/b/two', 'package/a/one',],
              lastFullRustPassAt: RECENT_RUST_PASS,
            },),).toBe(expectedStateText());
          },
        },),
        it({
          name: 'is rebuilt by one full pass when missing, and that first run selects every check and writes the list',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': '{"tools":{"rust":{"version":"nightly-1"}}}', },
              checks: {
                '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, },
                '//package/e/f:lint:types': { before: PASSES, after: PASSES, },
              },
              edits: {
                'pants --no-pantsd run //:chromapm.update': {
                  'chromapm.lock.json': '{"tools":{"rust":{"version":"nightly-2"}}}',
                },
              },
            },);
            const logLines: string[] = [];
            const result = await runUpdateWithChecks({
              effects: {
                ...effects,
                log: function keep(line,) {
                  logLines.push(line,);
                },
              },
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.checks.fullPass,).toBe(true,);
            expect(result.checks.selected.length,).toBe(2,);
            expect(result.checks.selected[0]?.reasons.join(' ',),).toContain('no list of failed packages yet');
            expect(world.checksRun.map((run,) => run.key,).toSorted(),).toEqual([
              '//package/a/b:lint:clippy',
              '//package/e/f:lint:types',
            ],);
            const written = world.files.get(`/repo/${FAILED_PACKAGES_PATH}`,);
            expect(written,).toBeDefined();
            expect(decodeCheckState(written ?? '',),).toEqual({
              kind: 'present',
              failedPackages: [],
              lastFullRustPassAt: FIXTURE_WALL_NOW,
            },);
            expect(result.checks.notice,).toContain('Selected 2 package check(s)');
            expect(result.checks.notice,).toContain('skipped 0');
            expect(result.checks.notice,).toContain('the last full Rust pass ran at');
            expect(result.checks.unknown,).toEqual([],);
            expect(world.notifications,).toEqual([],);
            expect(logLines.some((line,) => line.startsWith('selected check package/a/b')),).toBe(true,);
            expect(logLines.some((line,) => line.startsWith('the last full Rust pass ran at')),).toBe(true,);
          },
        },),
        it({
          name: 'checks a listed package on every run and opens no new issue when it is red before and after',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': '{"tools":{}}', },
              checkState: {
                failedPackages: ['package/a/b',],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
              checks: {
                '//package/a/b:lint:clippy': {
                  before: PASSES,
                  after: { exitCode: 101, output: 'error[E0277]: old trouble', },
                },
              },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.checks.selected.map((entry,) => entry.package,),).toEqual(['package/a/b',],);
            expect(result.checks.alreadyRed.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            expect(world.ghCalls,).toEqual([],);
            const written = decodeCheckState(world.files.get(`/repo/${FAILED_PACKAGES_PATH}`,) ?? '',);
            expect(written,).toEqual({
              kind: 'present',
              failedPackages: ['package/a/b',],
              lastFullRustPassAt: RECENT_RUST_PASS,
            },);
          },
        },),
        it({
          name: 'sees a recovery, drops the package from the list and opens an issue when it breaks again later',
          fn: async () => {
            const recovered = fixture({
              tracked: { 'chromapm.lock.json': '{"tools":{}}', },
              checkState: {
                failedPackages: ['package/a/b',],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, }, },
            },);
            const recoveredResult = await runUpdateWithChecks({
              effects: recovered.effects,
              checkEffects: recovered.checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(recoveredResult.checks.recovered.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            const recoveredState = decodeCheckState(
              recovered.world.files.get(`/repo/${FAILED_PACKAGES_PATH}`,) ?? '',
            );
            expect(recoveredState.kind,).toBe('present',);
            if (recoveredState.kind !== 'present') return;
            expect(recoveredState.failedPackages,).toEqual([],);
            const broken = fixture({
              tracked: {
                'chromapm.lock.json': '{"tools":{}}',
                'package/a/b/Cargo.lock': cargoLock('1.0.0',),
              },
              checkState: {
                failedPackages: recoveredState.failedPackages,
                lastFullRustPassAt: recoveredState.lastFullRustPassAt,
              },
              checks: {
                '//package/a/b:lint:clippy': {
                  before: PASSES,
                  after: { exitCode: 101, output: 'error[E0277]: broke again', },
                },
              },
              edits: {
                'launcher exec -- cargo-shadow update': {
                  'package/a/b/Cargo.lock': cargoLock('1.1.0',),
                },
              },
            },);
            const brokenResult = await runUpdateWithChecks({
              effects: broken.effects,
              checkEffects: broken.checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(brokenResult.checks.newlyRed.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            expect(broken.world.ghCalls.filter((call,) => call.args[1] === 'create',).length,).toBe(1,);
          },
        },),
      ],
    },),
    //endregion Point 1: the recorded failed package list
    //region Point 2: the three update groups stay as they are
    describe({
      name: 'the update groups',
      children: [
        it({
          name: 'still run all three groups in the same order and run no check when the run selects none',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': '{"tools":{}}', },
              checkState: {
                failedPackages: [],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, }, },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.ran,).toContain('pants --no-pantsd run //:chromapm.update');
            expect(world.ran,).toContain('pants --no-pantsd run //:chromapm.update.global');
            expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update');
            expect(world.ran.indexOf('pants --no-pantsd run //:chromapm.update',),).toBeLessThan(
              world.ran.indexOf('pants --no-pantsd run //:chromapm.update.global',),
            );
            expect(world.ran.indexOf('pants --no-pantsd run //:chromapm.update.global',),).toBeLessThan(
              world.ran.indexOf('pants --no-pantsd export-codegen //:deps.update',),
            );
            expect(world.checksRun,).toEqual([],);
            expect(result.checks.skipped.map((entry,) => entry.package,),).toEqual(['package/a/b',],);
          },
        },),
      ],
    },),
    //endregion Point 2: the three update groups stay as they are
    //region Point 3: selection from what the update moved
    describe({
      name: 'the selection',
      children: [
        it({
          name: 'selects a moved package and every package that depends on it through other packages',
          fn: async () => {
            const selection = selectChecksFromFacts(selectionFacts(),);
            expect(selectedPackages(selection,),).toEqual([
              'package/a/core',
              'package/b/mid',
              'package/c/top',
            ],);
            expect(selection.skipped.map((entry,) => entry.package,),).toEqual(['package/d/other',],);
            expect(selection.selected.find((entry,) => entry.package === 'package/c/top',)?.reasons.join(' ',),).toContain(
              'depends on package/a/core',
            );
          },
        },),
        it({
          name: 'selects a TypeScript package whose own pnpm importer block moved and its dependents',
          fn: async () => {
            const selection = selectChecksFromFacts(selectionFacts({
              cargoLocks: new Map(),
              changedPaths: ['pnpm-lock.yaml',],
              pnpmLockPair: {
                before: pnpmLock({ movedPackage: '1.0.0', },),
                after: pnpmLock({ movedPackage: '1.1.0', },),
              },
            },),);
            expect(selectedPackages(selection,),).toContain('package/a/core');
            expect(selection.selected.find((entry,) => entry.package === 'package/a/core',)?.reasons.join(' ',),).toContain(
              'pnpm importer block moved',
            );
          },
        },),
        it({
          name: 'selects no Rust check from a Rust compiler move alone',
          fn: async () => {
            const selection = selectChecksFromFacts(selectionFacts({
              cargoLocks: new Map(),
              changedPaths: ['chromapm.lock.json',],
              toolchainLock: {
                before: '{"tools":{"rust":{"version":"nightly-1"}}}',
                after: '{"tools":{"rust":{"version":"nightly-2"}}}',
              },
            },),);
            expect(selection.rustCompilerMoved,).toBe(true,);
            expect(selection.rustFullPass,).toBe(false,);
            expect(selectedPackages(selection,),).toEqual([],);
            expect(selection.skipped.find((entry,) => entry.package === 'package/a/core',)?.reason,).toContain(
              'Rust compiler moved, but a Rust compiler move alone selects no Rust check',
            );
          },
        },),
        it({
          name: 'selects every Rust check when the last full Rust pass is seven days old or older and keeps the new time',
          fn: async () => {
            const facts = selectionFacts({
              cargoLocks: new Map(),
              changedPaths: [],
              toolchainLock: { before: '{"tools":{}}', after: '{"tools":{}}', },
            },);
            const selection = selectChecksFromFacts({
              ...facts,
              state: {
                kind: 'present',
                failedPackages: [],
                lastFullRustPassAt: '2026-12-13T00:14:00.000Z',
              },
            },);
            expect(selection.rustFullPass,).toBe(true,);
            expect(selectedPackages(selection,),).toEqual(['package/a/core', 'package/d/other',],);
            expect(selection.lastFullRustPassAtBefore,).toBe('2026-12-13T00:14:00.000Z',);
            expect(selection.lastFullRustPassAt,).toBe(FIXTURE_WALL_NOW,);
            expect(selection.selected.find((entry,) => entry.package === 'package/a/core',)?.reasons.join(' ',),).toContain(
              'weekly full Rust pass is due',
            );
          },
        },),
        it({
          name: 'selects every TypeScript check when the TypeScript compiler moved and no Rust check for it',
          fn: async () => {
            const selection = selectChecksFromFacts(selectionFacts({
              cargoLocks: new Map(),
              changedPaths: ['pnpm-lock.yaml',],
              pnpmLockPair: {
                before: pnpmLock({ typescript: '7.1.2', },),
                after: pnpmLock({ typescript: '7.1.3', },),
              },
            },),);
            expect(selection.compilerMoves.map((move,) => move.name,),).toEqual(['typescript',],);
            expect(selectedPackages(selection,),).toEqual(['package/b/mid', 'package/c/top',],);
            expect(selection.selected.every((entry,) => entry.kind === 'typescript',),).toBe(true,);
            expect(selection.skipped.map((entry,) => entry.package,),).toEqual([
              'package/a/core',
              'package/d/other',
            ],);
          },
        },),
      ],
    },),
    //endregion Point 3: selection from what the update moved
    //region Point 4: unknown is never a break
    describe({
      name: 'what is a verdict',
      children: [
        it({
          name: 'treats store failures, never-started checks, stops without an error and silent exits as unknown',
          fn: async () => {
            const check = checkOf({ packageDirectory: 'package/a/b', kind: 'rust', });
            expect(resultOutcomeOf({
              check,
              status: 'passed',
              seconds: 1,
            },).kind,).toBe('passed',);
            expect(resultOutcomeOf({
              check,
              status: 'failed',
              seconds: 1,
              firstError: { code: 'E0433', message: 'x', excerpt: 'error[E0433]: x', },
            },).kind,).toBe('red',);
            expect(resultOutcomeOf({
              check,
              status: 'not-run',
              seconds: 0,
            },).kind,).toBe('unknown',);
            expect(resultOutcomeOf({
              check,
              status: 'timed-out',
              seconds: 1,
            },).kind,).toBe('unknown',);
            expect(resultOutcomeOf({
              check,
              status: 'failed',
              seconds: 1,
              printedOutput: false,
            },).kind,).toBe('unknown',);
            const store = resultOutcomeOf({
              check,
              status: 'failed',
              seconds: 2,
              toolFailure: STORE_FAILURE_LINE,
            },);
            expect(store.kind,).toBe('unknown',);
            if (store.kind === 'unknown') expect(store.cause,).toContain('tooling failed');
          },
        },),
        it({
          name: 'opens no issue for a check that failed on a damaged Pants store, keeps it off the failed list and names it unknown',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': '{"tools":{}}', },
              checks: {
                '//package/a/b:lint:clippy': {
                  before: PASSES,
                  after: { exitCode: 1, seconds: 2, output: STORE_FAILURE_LINE, },
                },
              },
            },);
            const logLines: string[] = [];
            const result = await runUpdateWithChecks({
              effects: {
                ...effects,
                log: function keep(line,) {
                  logLines.push(line,);
                },
              },
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.checks.unknown.length,).toBe(1,);
            expect(result.checks.unknown[0]?.reason,).toContain('the tooling failed');
            expect(result.checks.newlyRed,).toEqual([],);
            expect(world.ghCalls,).toEqual([],);
            const written = decodeCheckState(world.files.get(`/repo/${FAILED_PACKAGES_PATH}`,) ?? '',);
            expect(written.kind,).toBe('present',);
            if (written.kind === 'present') expect(written.failedPackages,).toEqual([],);
            const notice = world.notifications.map((notification,) => notification.body,).join('\n',);
            expect(notice,).toContain('Selected 1 package check(s)');
            expect(notice,).toContain('skipped 0');
            expect(notice,).toContain('could not be compared');
            expect(notice,).toContain('package/a/b lint:clippy');
            expect(notice,).toContain('MDB_INVALID');
            expect(notice,).toContain('the last full Rust pass ran at');
            expect(logLines.some((line,) => line.startsWith('unknown check package/a/b lint:clippy')),).toBe(true,);
          },
        },),
      ],
    },),
    //endregion Point 4: unknown is never a break
  ],
},);

/**
 The exact state file text the encoder writes for the two sorted packages.

 @returns expected JSON text
 */
function expectedStateText(): string {
  return `${JSON.stringify(
    {
      failedPackages: ['package/a/one', 'package/b/two',],
      lastFullRustPassAt: RECENT_RUST_PASS,
    },
    undefined,
    2,
  )}\n`;
}
