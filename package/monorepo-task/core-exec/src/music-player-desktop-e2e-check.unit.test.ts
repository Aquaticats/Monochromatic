/**
 The desktop player's keyboard end-to-end push check: which changes select it, and that a push starts it when the
 player changed rather than waiting for the daily schedule.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  coverageOf,
  planOf,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { PLATFORM_INPUTS, } from '../dist/final/node/testing-music-player-release.mjs';

//region Fixtures

/**
 The check under test.
 */
const CHECK_ID = 'music-player-desktop-e2e';

/**
 The commit a recorded pass stands at.
 */
const GREEN = 'a'.repeat(40,);

/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);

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
 The catalogue's desktop end-to-end check.

 @returns the check

 @throws {@link Error} When the catalogue holds no such check

 @example
 ```ts
 desktopE2eCheck().id; // 'music-player-desktop-e2e'
 ```
 */
function desktopE2eCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
    return candidate.id === CHECK_ID;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${CHECK_ID} check`,);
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
    check: desktopE2eCheck(),
    changed: {
      start: GREEN,
      paths: new Set([path,],),
    },
    graph: NO_GRAPH,
  },)
    .changeCount > 0;
}

/**
 One push decision for the check.

 @param changed - the changed paths since the recorded pass

 @returns the decision

 @example
 ```ts
 await decide(['package/music-player/desktop-e2e/src/wide-playback-modes.ts']);
 ```
 */
async function decide(changed: readonly string[],): Promise<CheckDecision> {
  const decisions = await planOf({
    kind: 'push-main',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: [desktopE2eCheck(),],
    graph: NO_GRAPH,
    cargoFolders: new Set(),
    recordOf: function recordOf() {
      return {
        kind: 'found',
        commit: GREEN,
        state: 'state=0',
        observedAt: new Date('2026-12-31T00:00:00Z',),
      };
    },
    changedPathsFrom: async function changedFrom(start: string,): Promise<ChangedPaths> {
      return {
        start,
        paths: new Set(changed,),
      };
    },
  },);
  const [decision,] = decisions;
  if (decision === undefined) throw new Error('the check chooser answered no decision',);
  return decision;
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
          },
        },),
        it({
          name: 'does not start on an unrelated file the check does not read',
          fn: async () => {
            expect(starts(UNRELATED,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'how a push decides the desktop end-to-end check',
      children: [
        it({
          name: 'starts on a push when the player changed, and not when nothing it reads changed',
          fn: async () => {
            const player = await decide(['package/music-player/desktop-e2e/src/wide-playback-modes.ts',],);
            expect(player.run,).toBe(true,);
            expect(player.reason,).toContain('reads');
            const unrelated = await decide([UNRELATED,],);
            expect(unrelated.run,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
