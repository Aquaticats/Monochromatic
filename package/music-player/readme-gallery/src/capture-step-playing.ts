/**
 The steps that reach a playing track: the wait for the analysis, the two Enters that select and play a row, and the
 seek that moves the deck's position off the start.

 @example
 ```ts
 import { playingSteps, } from './capture-step-playing.ts';

 playingSteps().at(0); // { does: 'waitForLog', marker: 'warming sweep finished' }
 ```

 @packageDocumentation
 */

import {
  SWEEP_FINISHED_MARKER,
} from './capture-plan.ts';
import {
  PLAY_SETTLE_MS,
  PLAY_TRACK_QUERY,
  SEARCH_CHORD,
  SELECT_SETTLE_MS,
  SEEK_SETTLE_MS,
  TYPE_SETTLE_MS,
  type CaptureStep,
} from './capture-steps.ts';

/**
 The steps that take the app from its first frame to a playing track, with the analysis finished so every row shows
 its length and peak.

 The wait on the log is the app's own finishing line, not a guess: without it the peak column and the deck's duration
 are still empty when the frame is shot.

 @param query - unique search term for the track

 @returns the steps, in order

 @example
 ```ts
 playingSteps().at(0); // { does: 'waitForLog', marker: 'warming sweep finished' }
 ```
 */
export function playingSteps(query = PLAY_TRACK_QUERY,): readonly CaptureStep[] {
  return [
    {
      does: 'waitForLog',
      marker: SWEEP_FINISHED_MARKER,
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    {
      does: 'chord',
      ...SEARCH_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'search-open',
    },
    {
      does: 'type',
      text: query,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'wait',
      ms: SELECT_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'playing',
    },
  ];
}


/**
 Use the player's one-minute seek shortcut. The previous coordinate landed on Previous when modes wrapped.

 @returns steps that check the new playback position before taking the picture
 */
export function seekSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'wait',
      ms: PLAY_SETTLE_MS,
    },
    {
      does: 'chord',
      mods: ['alt', 'shift',],
      key: 'right',
    },
    {
      does: 'waitForState',
      condition: 'minute-in',
    },
    {
      does: 'wait',
      ms: SEEK_SETTLE_MS,
    },
  ];
}
