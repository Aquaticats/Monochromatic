/**
 The merged session's check of the last track and place: a track is left at a place, the app quits straight after the
 place changed, and the next launch over the same configuration shows that track at that place.

 @example
 ```ts
 import { checkLastPlace, } from './merged-last-place.ts';

 await checkLastPlace(context,);
 ```

 @packageDocumentation
 */

import {
  chordKeys,
  clickAt,
  focusIs,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import { WIDE_POINTS, } from './layout.ts';
import { launchMerged, } from './merged-launch.ts';
import { press, } from './press.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import { SESSION_READY_MS, } from './timing.ts';
import {
  NO_INDEX,
  type UiState,
} from './ui-state.ts';

/**
 Distance from the first track row's click point to the second row's, in pixels.
 */
const SECOND_ROW_OFFSET_PX = 90;

/**
 Seconds one Alt+Right moves the place.
 */
const SEEK_SECONDS = 10;

/**
 Most the restored place may lie from the place left, in seconds: what one quit and start loses to rounding.
 */
const PLACE_TOLERANCE_S = 1.5;

/**
 Condition: some row is selected and paused.

 @param state - a state of the app

 @returns whether a track is selected and paused
 */
function selectedPaused(state: UiState,): boolean {
  return (state.current_index !== NO_INDEX) && (!state.playing);
}

/**
 Condition: the place has moved by one seek.

 @param state - a state of the app

 @returns whether the place is at or past one seek
 */
function placeMoved(state: UiState,): boolean {
  return state.position >= SEEK_SECONDS;
}

/**
 Selects a track, moves its place and quits at once, while what the move writes may still be on its way.

 @param context - the run's context

 @param label - names the session and its scratch configuration

 @returns the state the app left

 @throws CheckFailureError when the track is not selected, the place does not move or the app does not quit
 */
async function leaveAPlace(
  {
    context,
    label,
  }: {
    readonly context: RunContext;
    readonly label: string;
  },
): Promise<UiState> {
  /**
   The first launch; leaving the function stops it.
   */
  await using session = await launchMerged({
    context,
    label,
    library: context.library,
    narrow: false,
  },);
  /**
   The first track row's click point, which the second row lies below.
   */
  const firstRow = WIDE_POINTS.trackRow;
  await press({
    session,
    act: clickAt({
      x: firstRow.x,
      y: firstRow.y + SECOND_ROW_OFFSET_PX,
    },),
    until: selectedPaused,
    what: 'a click selecting the second row',
  },);
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: '2',
    },),
    until: focusIs('track-list',),
    what: 'the track list',
  },);
  /**
   The state with the place moved.
   */
  const left = await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: 'right',
    },),
    until: placeMoved,
    what: 'Alt+Right moving the place',
  },);
  await quitAndWaitProcessGone(session,);
  return left;
}

/**
 Records the check of the last track and place: a track is left at a place, the app quits straight after the place
 changed, and the next launch over the same configuration shows that track at that place.

 @param context - the run's context

 @example
 ```ts
 await checkLastPlace(context,);
 ```
 */
export async function checkLastPlace(context: RunContext,): Promise<void> {
  /**
   Label of both launches, which names the configuration the second one finds again.
   */
  const label = 'merged-last-place';
  await context.recorder
    .check({
      id: 'merged/last-place-after-restart',
      title: 'a quit straight after a seek and a start at once bring back the last track and its place',
      body: async function lastPlace(): Promise<string> {
        /**
         What the first launch left when it quit.
         */
        const left = await leaveAPlace({
          context,
          label,
        },);
        /**
         The second launch over the same configuration.
         */
        await using again = await launchMerged({
          context,
          label,
          library: context.library,
          narrow: false,
        },);
        /**
         The state with the track and place back.
         */
        const back = await again.waitState({
          predicate: function restored(state: UiState,): boolean {
            return (state.current_index === left.current_index)
              && (Math.abs(state.position - left.position,) <= PLACE_TOLERANCE_S);
          },
          what: `track ${left.current_index} at ${left.position} s after the restart`,
          timeoutMs: SESSION_READY_MS,
        },);
        expect({
          condition: !back.playing,
          message: 'the restored track plays by itself',
        },);
        return `left track ${left.current_index} at ${left.position} s, found it at ${back.position} s`;
      },
    },);
}
