/**
 The steps of the deck's own states: the three modes the gallery does not start in, and the paused deck.

 @example
 ```ts
 import { modeSteps, } from './capture-step-deck.ts';

 modeSteps().length;
 ```

 @packageDocumentation
 */

import {
  NOTICE_SETTLE_MS,
  type CaptureStep,
} from './capture-steps.ts';

/**
 The steps that take the deck through the three modes the gallery does not start in, and the step that puts it back.

 The chords are D106's own (`Ctrl+Shift+1` Repeat, `Ctrl+Shift+3` Shuffle followed by the folder's name,
 `Ctrl+Shift+4` Shuffle all), and each shot waits for the mode number the window reports rather than for a sleep.

 @returns the steps, in order

 @example
 ```ts
 modeSteps();
 ```
 */
export function modeSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      mods: [
        'ctrl',
        'shift',
      ],
      key: '1',
    },
    {
      does: 'waitForState',
      condition: 'mode-repeat',
    },
    {
      does: 'shot',
      view: 'mode-repeat',
    },
    {
      does: 'chord',
      mods: [
        'ctrl',
        'shift',
      ],
      key: '3',
    },
    {
      does: 'waitForState',
      condition: 'mode-shuffle-folder',
    },
    {
      does: 'shot',
      view: 'mode-shuffle-folder',
    },
    {
      does: 'chord',
      mods: [
        'ctrl',
        'shift',
      ],
      key: '4',
    },
    {
      does: 'waitForState',
      condition: 'mode-shuffle-all',
    },
    {
      does: 'shot',
      view: 'mode-shuffle-all',
    },
    {
      does: 'chord',
      mods: [
        'ctrl',
        'shift',
      ],
      key: '2',
    },
    {
      does: 'waitForState',
      condition: 'mode-in-order',
    },
  ];
}


/**
 The steps of the paused deck: the playing track is stopped with the transport key, and the frame is shot once the
 app's own state says a track is selected and nothing plays.

 @returns the steps, in order

 @example
 ```ts
 pausedSteps();
 ```
 */
export function pausedSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'tap',
      key: 'space',
    },
    {
      does: 'waitForState',
      condition: 'paused',
    },
    {
      does: 'wait',
      ms: NOTICE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'paused',
    },
  ];
}
