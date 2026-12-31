/**
 The desktop player's keyboard end-to-end and sound-output checks: which changes select them, and that a night starts
 each only when something it reads changed since its last green night, never a push or a request.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  carryTokenOf,
  CHECK_CATALOGUE,
  coverageOf,
  planOf,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { PLATFORM_INPUTS, } from '../dist/final/node/testing-music-player-release.mjs';

//region Fixtures

/**
 The checks under test, which share one job.
 */
const CHECK_IDS: readonly string[] = [
  'music-player-desktop-e2e',
  'music-player-desktop-sound',
];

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
 An unrelated file in the task package that the check does not read.
 */
const UNRELATED = 'package/monorepo-task/core-exec/README.md';

/**
 A graph with no declarations.
 */
const NO_GRAPH = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 The catalogue's desktop end-to-end or sound-output check.

 @param id - the check's id

 @returns the check

 @throws {@link Error} When the catalogue holds no such check

 @example
 ```ts
 desktopCheckOf({ id: 'music-player-desktop-e2e' }).id; // 'music-player-desktop-e2e'
 ```
 */
function desktopCheckOf({ id, }: { readonly id: string; },): PushCheck {
  const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${id} check`,);
  return check;
}

/**
 Whether a change to one path selects the check.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 starts('package/music-player/desktop-app/src/main.rs');
 ```
 */
function starts(path: string,): boolean {
  return coverageOf({
    check: desktopCheckOf({ id: 'music-player-desktop-e2e', },),
    changed: {
      start: GREEN,
      paths: new Set([path,],),
    },
    graph: NO_GRAPH,
  },)
    .changeCount > 0;
}

/**
 One decision for one of the two checks.

 @param id - the check's id

 @param record - the record store's answer

 @param head - the commit under test

 @param changed - the changed paths since the anchor

 @param kind - the kind of run

 @param namedChecks - the checks a manual run names

 @returns the decision and the anchors the check chooser read from

 @example
 ```ts
 await decide({ id: 'music-player-desktop-sound', record: { kind: 'absent' }, head: HEAD, changed: [] });
 ```
 */
async function decide({
  id,
  record,
  head,
  changed,
  kind = 'schedule',
  namedChecks,
}: {
  readonly id: string;
  readonly record: RecordState;
  readonly head: string;
  readonly changed: readonly string[];
  readonly kind?: 'schedule' | 'push-main' | 'request' | 'dispatch';
  readonly namedChecks?: readonly string[];
},): Promise<{
  readonly decision: CheckDecision;
  readonly starts: readonly string[];
}> {
  const starts: string[] = [];
  const decisions = await planOf({
    kind,
    headCommit: head,
    baseCommit: kind === 'request' ? GREEN : '',
    dayStart: '',
    checks: [desktopCheckOf({ id, },),],
    graph: NO_GRAPH,
    cargoFolders: new Set(),
    recordOf: function recordOf(): RecordState {
      return record;
    },
    changedPathsFrom: async function changedFrom(start: string,): Promise<ChangedPaths> {
      starts.push(start,);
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
    starts,
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'what selects the desktop end-to-end check',
      children: [
        it({
          name: 'runs when the player changed, beside its keyboard runner and its own job program',
          fn: async () => {
            const desktopInputs = PLATFORM_INPUTS['linux-x64'] ?? [];
            expect(desktopInputs.length,).toBeGreaterThan(0,);
            for (const input of desktopInputs) {
              expect({
                input,
                selected: starts(`${input}probe.ts`,),
              },).toStrictEqual({
                input,
                selected: true,
              },);
            }
            expect(starts('package/music-player/desktop-e2e/src/wide-playback-modes.ts',),).toBe(true,);
            expect(starts('package/monorepo-task/core-exec/src/music-player-desktop-e2e-push-check.ts',),).toBe(true,);
            expect(starts('package/monorepo-task/core-exec/src/music-player-desktop-sound-push-check.ts',),).toBe(true,);
          },
        },),
        it({
          name: 'does not start on an unrelated file the check does not read',
          fn: async () => {
            expect(starts(UNRELATED,),).toBe(false,);
          },
        },),
      ],
    }),
    describe({
      name: 'how a night decides the desktop player checks',
      children: [
        ...CHECK_IDS.map(function nightlyDecision(id: string,) {
          return it({
            name: `${id} runs at night when something it reads changed since the last green night, and never on a push or a request`,
            fn: async () => {
              const changed = await decide({
                id,
                record: { kind: 'found', commit: GREEN, },
                head: LATER,
                changed: ['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],
              },);
              expect(changed.decision.run,).toBe(true,);
              expect(changed.decision.start,).toBe(GREEN,);
              expect(changed.decision.record,).toBe('on-success',);
              expect(changed.decision.fail,).toBe(false,);
              expect(changed.decision.reason,).toContain('reads package/music-player/desktop-e2e/src/wide-playback-modes.ts');
              expect(changed.starts,).toStrictEqual([GREEN,],);
              const onPush = await decide({
                id,
                kind: 'push-main',
                record: { kind: 'absent', },
                head: LATER,
                changed: ['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],
              },);
              expect(onPush.decision.run,).toBe(false,);
              expect(onPush.decision.record,).toBe('never',);
              const onRequest = await decide({
                id,
                kind: 'request',
                record: { kind: 'absent', },
                head: LATER,
                changed: ['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],
              },);
              expect(onRequest.decision.run,).toBe(false,);
              expect(onRequest.decision.record,).toBe('never',);
            },
          },);
        },),
        ...CHECK_IDS.map(function unchangedDecision(id: string,) {
          return it({
            name: `${id} does not start on a night when nothing it reads changed, and carries a pass at the head`,
            fn: async () => {
              const record: RecordState = { kind: 'found', commit: GREEN, };
              const { decision, } = await decide({
                id,
                record,
                head: LATER,
                changed: [],
              },);
              expect(decision.run,).toBe(false,);
              expect(decision.start,).toBe(GREEN,);
              expect(decision.record,).toBe('always',);
              expect(decision.reason,).toContain('nothing it reads changed since the last green night, at aaaaaaa');
              expect(carryTokenOf({
                check: desktopCheckOf({ id, },),
                kind: 'schedule',
                decision,
                record,
                headCommit: LATER,
              },),).toContain(`passed=${LATER}`,);
            },
          },);
        },),
        ...CHECK_IDS.map(function redNightDecision(id: string,) {
          return it({
            name: `${id} runs again after a red night because that night wrote no record, so the anchor stays at the last green night`,
            fn: async () => {
              const record: RecordState = {
                kind: 'found',
                commit: GREEN,
                observedAt: new Date('2026-12-31T04:17:00Z',),
              };
              const { decision, } = await decide({
                id,
                record,
                head: LATER,
                changed: ['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.start,).toBe(GREEN,);
              expect(decision.record,).toBe('on-success',);
              expect(carryTokenOf({
                check: desktopCheckOf({ id, },),
                kind: 'schedule',
                decision,
                record,
                headCommit: LATER,
              },),).not.toContain(`passed=${LATER}`,);
              expect(carryTokenOf({
                check: desktopCheckOf({ id, },),
                kind: 'schedule',
                decision,
                record,
                headCommit: LATER,
              },),).toContain(`passed=${GREEN}`,);
            },
          },);
        },),
        ...CHECK_IDS.map(function absentDecision(id: string,) {
          return it({
            name: `${id} reads the whole tree when no record of a passed night exists yet, and only a named manual run starts it`,
            fn: async () => {
              const { decision, starts: anchors, } = await decide({
                id,
                record: { kind: 'absent', },
                head: HEAD,
                changed: ['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.start,).toBe(WHOLE_TREE_START,);
              expect(decision.record,).toBe('on-success',);
              expect(decision.reason,).toContain('no record of a passed run');
              expect(anchors,).toStrictEqual([],);
              const unnamed = await decide({
                id,
                kind: 'dispatch',
                record: { kind: 'absent', },
                head: LATER,
                changed: [],
              },);
              expect(unnamed.decision.run,).toBe(false,);
              const named = await decide({
                id,
                kind: 'dispatch',
                record: { kind: 'absent', },
                head: LATER,
                changed: [],
                namedChecks: [id,],
              },);
              expect(named.decision.run,).toBe(true,);
              expect(named.decision.start,).toBe(WHOLE_TREE_START,);
              expect(named.decision.record,).toBe('never',);
            },
          },);
        },),
      ],
    }),
  ],
},);
