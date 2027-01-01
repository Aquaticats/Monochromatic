/**
 The four Alt seek chord checks of the wide session: each check derives its expected position from the position the app
 reports before the key, with no shared target carried between checks.
 
 @example
 ```ts
 import { checkSeekSteps, } from './seek-chord-checks.ts';
 
 await checkSeekSteps({ recorder, session, },);
 ```
 
 @packageDocumentation
 */

import {
  chordKeys,
  positionNear,
} from './actions.ts';
import { press, } from './press.ts';
import type { Recorder, } from './recorder.ts';
import type { Session, } from './session.ts';

/**
 Distance from the expected position that still counts as the seek landing, in seconds.
 */
export const SEEK_TOLERANCE_S = 1.5;

/**
 The four seek chords, with the distance each moves, in seconds.
 */
export const SEEK_STEPS = [
  {
    id: 'seek/alt-right',
    title: 'Alt+Right seeks +10 s',
    mods: ['alt',],
    key: 'right',
    delta: 10,
  },
  {
    id: 'seek/alt-shift-right',
    title: 'Alt+Shift+Right seeks +60 s',
    mods: [
      'alt',
      'shift',
    ],
    key: 'right',
    delta: 60,
  },
  {
    id: 'seek/alt-left',
    title: 'Alt+Left seeks -10 s',
    mods: ['alt',],
    key: 'left',
    delta: -10,
  },
  {
    id: 'seek/alt-shift-left',
    title: 'Alt+Shift+Left seeks -60 s',
    mods: [
      'alt',
      'shift',
    ],
    key: 'left',
    delta: -60,
  },
] as const;

/**
 Runs the four seek chord checks from the position each one observes before pressing, so a failed seek does not leave a
 phantom target for the next one.

 @param recorder - the run's recorder

 @param session - the wide session, paused on a track

 @example
 ```ts
 await checkSeekSteps({ recorder, session, },);
 ```
 */
export async function checkSeekSteps(
  {
    recorder,
    session,
  }: {
    readonly recorder: Pick<Recorder, 'check'>;
    readonly session: Session;
  },
): Promise<void> {
  for (const step of SEEK_STEPS)
    // oxlint-disable-next-line eslint/no-await-in-loop -- each seek starts where the previous one landed
    await recorder.check({
      id: step.id,
      title: step.title,
      body: async function seekLands(): Promise<string> {
        /**
         The position this seek should land on, derived from the position the app reports now.
         */
        const expected = (await session.last()).position + step.delta;

        /**
         The state once the seek landed.
         */
        const state = await press({
          session,
          act: chordKeys({
            mods: step.mods,
            key: step.key,
          },),
          until: positionNear({
            expected,
            tolerance: SEEK_TOLERANCE_S,
          },),
          what: `position near ${expected
            .toFixed(1,)} s`,
        },);
        return `position ${state.position
          .toFixed(2,)} s`;
      },
    },);
}
