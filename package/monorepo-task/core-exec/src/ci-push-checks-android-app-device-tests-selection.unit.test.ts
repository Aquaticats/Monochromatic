/**
 When the Android app's device tests check starts: on the app, the crates its native library is built from, its
 toolchain and the job's own programs, and on nothing else. A night starts it only when something it reads changed since
 its last green night, never a push or a request.

 The coverage is read against the manifests the repository tracks, read from the repository root: the check chooser's
 own reader takes its working directory for the root, and a test file runs from its package folder.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { OTHER_CHECKS_TASKS, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  carryTokenOf,
  CHECK_CATALOGUE,
  coverageOf,
  manifestGraphOf,
  planOf,
  runProgram,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The id of the check under test.
 */
const CHECK_ID = 'music-player-android-device-tests';

/**
 The commit a last green night passed at.
 */
const GREEN = 'a'.repeat(40,);

/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);

/**
 The commit a later night validated, where a red run wrote no record.
 */
const LATER = 'c'.repeat(40,);

/**
 The device tests check.

 @returns the catalogue's device tests check

 @throws {@link Error} When the catalogue holds none, which would make every case below vacuous

 @example
 ```ts
 deviceTestsCheck().job;
 ```
 */
function deviceTestsCheck(): PushCheck {
  /**
   The catalogue's entry.
   */
  const check = CHECK_CATALOGUE.find(function isDeviceTests(candidate: PushCheck,): boolean {
    return candidate.id === CHECK_ID;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${CHECK_ID} check`,);
  return check;
}

/**
 Every package and crate manifest the repository tracks.
 */
const MANIFEST_PATHS = (await runProgram({
  program: 'git',
  args: ['-C', REPOSITORY_ROOT, 'ls-files', '--', EXCLUDE_GAMES, ':(glob)package/**/package.json', ':(glob)package/**/Cargo.toml',],
},)).stdout
  .split('\n',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },);

/**
 The dependency graph over them.
 */
const GRAPH = manifestGraphOf(
  await Promise.all(MANIFEST_PATHS.map(async function manifestOf(path: string,) {
    return {
      path,
      text: await readFile(
        `${REPOSITORY_ROOT}${path}`,
        'utf8',
      ),
    };
  },),),
);

/**
 Whether a change to one path starts the device tests check.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 starts('package/music-player/android-app/app/src/main/AndroidManifest.xml'); // true
 ```
 */
function starts(path: string,): boolean {
  return coverageOf({
    check: deviceTestsCheck(),
    changed: {
      start: 'a-commit',
      paths: new Set([path,],),
    },
    graph: GRAPH,
  },)
    .changeCount > 0;
}

/**
 One decision for the device tests check.

 @param record - the record store's answer

 @param head - the commit under test

 @param changed - the changed paths since the anchor

 @param kind - the kind of run

 @param namedChecks - the checks a manual run names

 @returns the decision and the anchors the check chooser read from

 @example
 ```ts
 await decide({ record: { kind: 'absent' }, head: HEAD, changed: [] });
 ```
 */
async function decide({
  record,
  head,
  changed,
  kind = 'schedule',
  namedChecks,
}: {
  readonly record: RecordState;
  readonly head: string;
  readonly changed: readonly string[];
  readonly kind?: 'schedule' | 'push-main' | 'request' | 'dispatch';
  readonly namedChecks?: readonly string[];
},): Promise<{
  readonly decision: CheckDecision;
  readonly anchors: readonly string[];
}> {
  const anchors: string[] = [];
  const decisions = await planOf({
    kind,
    headCommit: head,
    baseCommit: kind === 'request' ? GREEN : '',
    dayStart: '',
    checks: [deviceTestsCheck(),],
    graph: { folderOfName: new Map(), declares: new Map(), },
    cargoFolders: new Set(),
    recordOf: function recordOf(): RecordState {
      return record;
    },
    changedPathsFrom: async function changedFrom(start: string,): Promise<ChangedPaths> {
      anchors.push(start,);
      return {
        start,
        paths: new Set(changed,),
      };
    },
    ...(namedChecks === undefined ? {} : { namedChecks, }),
  },);
  const [decision,] = decisions;
  if (decision === undefined) throw new Error('the check chooser answered no decision',);
  return {
    decision,
    anchors,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'what starts the Android app\'s device tests check',
      children: [
        it({
          name: 'starts on the app, its native crate and the toolchain that builds both APKs',
          fn: async () => {
            for (const path of [
              'package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',
              'package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/NativeBridgeTest.kt',
              'package/music-player/android-app/rust/src/lib.rs',
              'package/music-player/desktop-app/Cargo.toml',
              'package/music-player/desktop-app/ui/app_window.slint',
              'package/music-player/desktop-app/asset/icon.svg',
              'package/compose-from-slint/cli/src/main.rs',
              'package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt',
              'chromapm.lock.json',
              '.github/workflows/push-checks.yml',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: true, },);
          },
        },),
        it({
          name: 'does not start on another package, another workflow, another check\'s program or a root file the app does not read',
          fn: async () => {
            for (const path of [
              'package/music-player/desktop-app/src/main.rs',
              'package/logger/core/src/index.ts',
              '.github/workflows/cargo-publish.yml',
              'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-packages.ts',
              'oxlint.config.ts',
              'README.md',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: false, },);
          },
        },),
        it({
          name: 'runs the full instrumented suite in a job of its own',
          fn: async () => {
            /**
             The device tests check.
             */
            const check = deviceTestsCheck();
            expect(check.job,).toBe('music-player-android-device-tests',);
            expect(check.platform,).toBe('linux',);
            expect(check.task,).toBe('//package/music-player/android-app:test:instrumented',);
          },
        },),
        it({
          name: 'leaves the phone and library tests to that job, so the package tests never start them without an emulator',
          fn: async () => {
            expect(OTHER_CHECKS_TASKS,).toContain('//package/music-player/android-app:test:instrumented:device',);
          },
        },),
      ],
    }),
    describe({
      name: 'the nightly Android device tests decision',
      children: [
        it({
          name: 'runs at night when something it reads changed since the last green night, and never on a push or a request',
          fn: async () => {
            const changed = await decide({
              record: { kind: 'found', commit: GREEN, },
              head: LATER,
              changed: ['package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',],
            },);
            expect(changed.decision.run,).toBe(true,);
            expect(changed.decision.start,).toBe(GREEN,);
            expect(changed.decision.record,).toBe('on-success',);
            expect(changed.decision.fail,).toBe(false,);
            expect(changed.decision.reason,).toContain('reads package/music-player/android-app/');
            expect(changed.anchors,).toStrictEqual([GREEN,],);
            const onPush = await decide({
              kind: 'push-main',
              record: { kind: 'absent', },
              head: LATER,
              changed: ['package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',],
            },);
            expect(onPush.decision.run,).toBe(false,);
            expect(onPush.decision.record,).toBe('never',);
            const onRequest = await decide({
              kind: 'request',
              record: { kind: 'absent', },
              head: LATER,
              changed: ['package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',],
            },);
            expect(onRequest.decision.run,).toBe(false,);
            expect(onRequest.decision.record,).toBe('never',);
          },
        },),
        it({
          name: 'does not start on a night when nothing it reads changed, and carries a pass at the head',
          fn: async () => {
            const record: RecordState = { kind: 'found', commit: GREEN, };
            const { decision, } = await decide({
              record,
              head: LATER,
              changed: [],
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.start,).toBe(GREEN,);
            expect(decision.record,).toBe('always',);
            expect(decision.reason,).toContain('nothing it reads changed since the last green night, at aaaaaaa');
            expect(carryTokenOf({
              check: deviceTestsCheck(),
              kind: 'schedule',
              decision,
              record,
              headCommit: LATER,
            },),).toContain(`passed=${LATER}`,);
          },
        },),
        it({
          name: 'runs again after a red night because that night wrote no record, so the anchor stays at the last green night',
          fn: async () => {
            const record: RecordState = {
              kind: 'found',
              commit: GREEN,
              observedAt: new Date('2026-12-31T04:17:00Z',),
            };
            const { decision, } = await decide({
              record,
              head: LATER,
              changed: ['package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',],
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(GREEN,);
            expect(decision.record,).toBe('on-success',);
            expect(carryTokenOf({
              check: deviceTestsCheck(),
              kind: 'schedule',
              decision,
              record,
              headCommit: LATER,
            },),).not.toContain(`passed=${LATER}`,);
            expect(carryTokenOf({
              check: deviceTestsCheck(),
              kind: 'schedule',
              decision,
              record,
              headCommit: LATER,
            },),).toContain(`passed=${GREEN}`,);
          },
        },),
        it({
          name: 'reads the whole tree when no record of a passed night exists yet, and only a named manual run starts it',
          fn: async () => {
            const { decision, anchors, } = await decide({
              record: { kind: 'absent', },
              head: HEAD,
              changed: ['package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',],
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(WHOLE_TREE_START,);
            expect(decision.record,).toBe('on-success',);
            expect(decision.reason,).toContain('no record of a passed run');
            expect(anchors,).toStrictEqual([],);
            const unnamed = await decide({
              kind: 'dispatch',
              record: { kind: 'absent', },
              head: LATER,
              changed: [],
            },);
            expect(unnamed.decision.run,).toBe(false,);
            const named = await decide({
              kind: 'dispatch',
              record: { kind: 'absent', },
              head: LATER,
              changed: [],
              namedChecks: [CHECK_ID,],
            },);
            expect(named.decision.run,).toBe(true,);
            expect(named.decision.start,).toBe(WHOLE_TREE_START,);
            expect(named.decision.record,).toBe('never',);
          },
        },),
      ],
    }),
  ],
},);
