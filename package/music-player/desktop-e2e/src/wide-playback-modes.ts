/**
 Mode and track-navigation checks of the wide playback session.
 
 @module
 */

import {
  chordKeys,
  modeIs,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import { numbersBelow, } from './numbers-below.ts';
import { press, } from './press.ts';
import { restoredOnExit, } from './restore-on-exit.ts';
import type { Session, } from './session.ts';
import {
  NO_INDEX,
  type UiState,
} from './ui-state.ts';

/**
 Number of playback modes: Repeat, In order, Shuffle folder, Shuffle all.
 */
const MODE_COUNT = 4;

/**
 The In order mode, which the track checks that follow the mode checks expect.
 */
const IN_ORDER_MODE = 1;

/**
 Ctrl+Shift digit to the mode it picks.
 */
const MODE_DIGITS = [
  {
    key: '1',
    mode: 0,
  },
  {
    key: '2',
    mode: 1,
  },
  {
    key: '3',
    mode: 2,
  },
  {
    key: '4',
    mode: 3,
  },
] as const;

/**
 Records the mode and track-navigation checks of the wide session.
 
 @param recorder - the run's recorder
 
 @param session - the wide session
 
 @example
 ```ts
 await checkPlaybackModesAndTracks({ recorder, session, },);
 ```
 */
export async function checkPlaybackModesAndTracks(
  {
    recorder,
    session,
  }: {
    readonly recorder: RunContext['recorder'];
    readonly session: Session;
  },
): Promise<void> {
  await recorder.check({
    id: 'mode/ctrl-shift-digits',
    title: 'Ctrl+Shift+1 to 4 pick Repeat, In order, Shuffle folder, Shuffle all',
    body: async function ctrlShiftDigitsPickModes(): Promise<string> {
      /**
       Restores the in-order playback mode when the scope ends, even by a thrown failure.
       */
      await using _inOrder = restoredOnExit(async function restoreInOrder(): Promise<void> {
        if ((await session.last()).mode === IN_ORDER_MODE)
          return;
        await press({
          session,
          act: chordKeys({
            mods: [
              'ctrl',
              'shift',
            ],
            key: '2',
          },),
          until: modeIs(IN_ORDER_MODE,),
          what: 'in order again',
        },);
      },);

      /**
       The pairs of key and resulting mode, as text.
       */
      const seen: string[] = [];
      for (const {
        key,
        mode,
      } of MODE_DIGITS) {
        /**
         The state once the mode changed.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- each press must follow the previous mode's arrival
        const state = await press({
          session,
          act: chordKeys({
            mods: [
              'ctrl',
              'shift',
            ],
            key,
          },),
          until: modeIs(mode,),
          what: `mode ${mode}`,
        },);
        seen.push(`${key}->${state.mode}`,);
      }
      return seen.join(' ',);
    },
  },);
  await recorder.check({
    id: 'mode/ctrl-m',
    title: 'Ctrl+M cycles the mode through all four and wraps',
    body: async function ctrlMCyclesModes(): Promise<string> {
      /**
       Restores the in-order playback mode when the scope ends, even by a thrown failure.
       */
      await using _inOrder = restoredOnExit(async function restoreInOrder(): Promise<void> {
        if ((await session.last()).mode === IN_ORDER_MODE)
          return;
        await press({
          session,
          act: chordKeys({
            mods: [
              'ctrl',
              'shift',
            ],
            key: '2',
          },),
          until: modeIs(IN_ORDER_MODE,),
          what: 'in order again',
        },);
      },);

      /**
       The modes seen, starting with the current one.
       */
      const seen: number[] = [(await session.last()).mode,];
      for (const _step of numbersBelow(MODE_COUNT,)) {
        /**
         The mode one step after the latest.
         */
        const expected = ((seen.at(-1,) ?? 0) + 1) % MODE_COUNT;

        /**
         The state once the mode changed.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- each press must follow the previous mode's arrival
        const state = await press({
          session,
          act: chordKeys({
            mods: ['ctrl',],
            key: 'm',
          },),
          until: modeIs(expected,),
          what: `mode ${expected}`,
        },);
        seen.push(state.mode,);
      }
      return seen.join(' > ',);
    },
  },);
  await recorder.check({
    id: 'track/ctrl-right-left',
    title: 'Ctrl+Right is the next track and Ctrl+Left the previous',
    body: async function ctrlArrowsChangeTrack(): Promise<string> {
      /**
       Index of the track that plays now.
       */
      const start = (await session.last()).current_index;
      expect({
        condition: start !== NO_INDEX,
        message: 'nothing plays',
      },);

      /**
       The state on the next track.
       */
      const next = await press({
        session,
        act: chordKeys({
          mods: ['ctrl',],
          key: 'right',
        },),
        until: function isNextTrack(state: UiState,): boolean {
          return state.current_index === (start
            + 1);
        },
        what: `track ${start + 1}`,
      },);

      /**
       The state back on the first track.
       */
      const previous = await press({
        session,
        act: chordKeys({
          mods: ['ctrl',],
          key: 'left',
        },),
        until: function isFirstTrack(state: UiState,): boolean {
          return state.current_index === start;
        },
        what: `track ${start} again`,
      },);
      return `${start} > ${next.current_index} > ${previous.current_index}`;
    },
  },);
}
