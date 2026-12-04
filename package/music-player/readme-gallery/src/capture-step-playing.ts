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
  seekClick,
} from './capture-steps.ts';
import type { ShapeName, } from './window-shapes.ts';

/**
 The steps that take the app from its first frame to a playing track, with the analysis finished so every row shows
 its length and peak.

 The wait on the log is the app's own finishing line, not a guess: without it the peak column and the deck's duration
 are still empty when the frame is shot.

 @returns the steps, in order

 @example
 ```ts
 playingSteps().at(0); // { does: 'waitForLog', marker: 'warming sweep finished' }
 ```
 */
export function playingSteps(): readonly CaptureStep[] {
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
      text: PLAY_TRACK_QUERY,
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
 The steps that seek into the playing track and shoot the playing player.

 @param shape - the window shape, which decides where the seek bar is

 @returns the steps, in order

 @example
 ```ts
 seekSteps('narrow',);
 ```
 */
export function seekSteps(shape: ShapeName,): readonly CaptureStep[] {
  /**
   Where the seek bar is on this shape.
   */
  const seek = seekClick(shape,);
  return [
    {
      does: 'wait',
      ms: PLAY_SETTLE_MS,
    },
    {
      does: 'click',
      x: seek.x,
      y: seek.y,
    },
    {
      does: 'wait',
      ms: SEEK_SETTLE_MS,
    },
  ];
}
