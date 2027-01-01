/**
 Exercises `music-player-release-android-checks-matrix.ts` through a subprocess with the disposable runner: the legs it
 writes for the `android-checks` job of the music player's release.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 One leg of the job.
 */
type Leg = {
  readonly shard: number;
  readonly shards: number;
  readonly linter: boolean;
  readonly tools: string;
};

await describe({
  name: 'the legs of the Android checks of a music player release',
  children: [
    it({
      name: 'writes numbered legs that each name their tools, and gives none the Kotlin linter',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await runStepProgram({
          fixture,
          program: 'music-player-release-android-checks-matrix.ts',
        },);
        expect(run.status,).toBe(0,);
        const [name = '', value = '',] = run.githubOutput
          .trim()
          .split('=',);
        expect(name,).toBe('matrix',);
        const legs = JSON.parse(value,) as readonly Leg[];
        expect(legs.length,).toBeGreaterThan(0,);
        expect(legs.map(function numberOf(leg: Leg,): number {
          return leg.shard;
        },),).toEqual(legs.map(function placeOf(_leg: Leg, index: number,): number {
          return index + 1;
        },),);
        for (const leg of legs) {
          expect(leg.shards,).toBe(legs.length,);
          expect(leg.linter,).toBe(false,);
          expect(leg.tools,).not
            .toBe('',);
        }
      },
    },),
  ],
},);
