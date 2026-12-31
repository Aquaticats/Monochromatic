/**
 Cases for the nightly desktop player check: a night runs its tests only when something they read changed since their
 last green night, a red night leaves the older anchor so the next night runs again, and no record yet reads the whole
 tree. The desktop inputs are the list the release uses, not a copy.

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
 The check under test.
 */
const CHECK_ID = 'music-player-desktop-tests';

/**
 The commit a last green night passed at.
 */
const GREEN = 'a'.repeat(40,);

/**
 The commit a later night validated, where a red run wrote no record.
 */
const LATER = 'b'.repeat(40,);

/**
 The commit under test in the no-record case.
 */
const HEAD = 'c'.repeat(40,);

/**
 A path the desktop tests read.
 */
const DESKTOP_SOURCE = 'package/music-player/desktop-app/src/main.rs';

/**
 A graph with no declarations.
 */
const NO_GRAPH = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 The catalogue's desktop tests check.

 @returns the check

 @throws {@link Error} When the catalogue holds no such check

 @example
 ```ts
 desktopTestsCheck().id; // 'music-player-desktop-tests'
 ```
 */
function desktopTestsCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
    return candidate.id === CHECK_ID;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${CHECK_ID} check`,);
  return check;
}

/**
 One nightly decision for the desktop tests check.

 @param record - the record store's answer

 @param head - the commit under test

 @param changed - the changed paths since the anchor

 @param kind - the kind of run

 @returns the decision and the anchor starts the check chooser asked about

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
  readonly starts: readonly string[];
}> {
  const starts: string[] = [];
  const decisions = await planOf({
    kind,
    headCommit: head,
    baseCommit: kind === 'request' ? GREEN : '',
    dayStart: '',
    checks: [desktopTestsCheck(),],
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
      name: 'the nightly desktop tests decision',
      children: [
        it({
          name: 'runs when something the tests read changed since the last green night',
          fn: async () => {
            const { decision, starts, } = await decide({
              record: { kind: 'found', commit: GREEN, },
              head: LATER,
              changed: [DESKTOP_SOURCE,],
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(GREEN,);
            expect(decision.record,).toBe('on-success',);
            expect(decision.fail,).toBe(false,);
            expect(decision.reason,).toContain('reads package/music-player/desktop-app/src/main.rs');
            expect(starts,).toStrictEqual([GREEN,],);
          },
        },),
        it({
          name: 'does not start when nothing it reads changed since the last green night',
          fn: async () => {
            const { decision, } = await decide({
              record: { kind: 'found', commit: GREEN, },
              head: LATER,
              changed: [],
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.start,).toBe(GREEN,);
            expect(decision.record,).toBe('always',);
            expect(decision.reason,).toContain('nothing it reads changed since the last green night, at aaaaaaa');
          },
        },),
        it({
          name: 'runs again after a red night because that night wrote no record, so the anchor stays at the last green night',
          fn: async () => {
            const { decision, } = await decide({
              record: {
                kind: 'found',
                commit: GREEN,
                observedAt: new Date('2026-12-26T04:17:00Z',),
              },
              head: LATER,
              changed: [DESKTOP_SOURCE,],
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(GREEN,);
            expect(decision.record,).toBe('on-success',);
            expect(carryTokenOf({
              check: desktopTestsCheck(),
              kind: 'schedule',
              decision,
              record: {
                kind: 'found',
                commit: GREEN,
                observedAt: new Date('2026-12-26T04:17:00Z',),
              },
              headCommit: LATER,
            },),).not.toContain(`passed=${LATER}`,);
            expect(carryTokenOf({
              check: desktopTestsCheck(),
              kind: 'schedule',
              decision,
              record: {
                kind: 'found',
                commit: GREEN,
                observedAt: new Date('2026-12-26T04:17:00Z',),
              },
              headCommit: LATER,
            },),).toContain(`passed=${GREEN}`,);
          },
        },),
        it({
          name: 'reads the whole tree when no record of a passed night exists yet',
          fn: async () => {
            const { decision, starts, } = await decide({
              record: { kind: 'absent', },
              head: HEAD,
              changed: [DESKTOP_SOURCE,],
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(WHOLE_TREE_START,);
            expect(decision.record,).toBe('on-success',);
            expect(decision.fail,).toBe(false,);
            expect(decision.reason,).toContain('no record of a passed run');
            expect(starts,).toStrictEqual([],);
          },
        },),
        it({
          name: 'does not start on a push or a request, and starts on a named manual run',
          fn: async () => {
            const onPush = await decide({
              kind: 'push-main',
              record: { kind: 'absent', },
              head: LATER,
              changed: [DESKTOP_SOURCE,],
            },);
            expect(onPush.decision.run,).toBe(false,);
            expect(onPush.decision.record,).toBe('never',);
            const onRequest = await decide({
              kind: 'request',
              record: { kind: 'absent', },
              head: LATER,
              changed: [DESKTOP_SOURCE,],
            },);
            expect(onRequest.decision.run,).toBe(false,);
            const onUnnamedDispatch = await decide({
              kind: 'dispatch',
              record: { kind: 'absent', },
              head: LATER,
              changed: [],
            },);
            expect(onUnnamedDispatch.decision.run,).toBe(false,);
            const onDispatch = await decide({
              kind: 'dispatch',
              record: { kind: 'absent', },
              head: LATER,
              changed: [],
              namedChecks: [CHECK_ID,],
            },);
            expect(onDispatch.decision.run,).toBe(true,);
            expect(onDispatch.decision.start,).toBe(WHOLE_TREE_START,);
            expect(onDispatch.decision.record,).toBe('never',);
          },
        },),
      ],
    },),
    describe({
      name: 'what selects the desktop tests check',
      children: [
        it({
          name: 'reads every desktop input the release reads, from the one list the release keeps',
          fn: async () => {
            const check = desktopTestsCheck();
            const desktopInputs = PLATFORM_INPUTS['windows-x64'] ?? [];
            expect(desktopInputs.length,).toBeGreaterThan(0,);
            for (const input of desktopInputs) {
              expect({
                input,
                selected: coverageOf({
                  check,
                  changed: {
                    start: GREEN,
                    paths: new Set([`${input}probe.ts`,],),
                  },
                  graph: NO_GRAPH,
                },).changeCount > 0,
              },).toStrictEqual({
                input,
                selected: true,
              },);
            }
          },
        },),
      ],
    },),
  ],
},);
