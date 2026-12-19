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
 Open a track from the player after the initial library scan has settled.

 @param query - unique search term for the track

 @returns steps that leave the matching track playing

 @example
 ```ts
 playFromSearchSteps('equally',);
 ```
 */
export function playFromSearchSteps(query: string,): readonly CaptureStep[] {
  return [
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
 Wait for peak analysis once when opening the library so the rows have lengths and peaks.

 @returns steps that open the main gallery track

 @example
 ```ts
 playingSteps();
 ```
 */
export function playingSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'waitForLog',
      marker: SWEEP_FINISHED_MARKER,
    },
    ...playFromSearchSteps(PLAY_TRACK_QUERY,),
  ];
}

/**
 Use the player's one-minute seek shortcut. The old coordinate hit Previous when the mode buttons wrapped.

 @returns steps that check the new playback position before taking the picture

 @example
 ```ts
 seekSteps();
 ```
 */
export function seekSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'wait',
      ms: PLAY_SETTLE_MS,
    },
    {
      does: 'chord',
      mods: [
        'alt',
        'shift',
      ],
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
