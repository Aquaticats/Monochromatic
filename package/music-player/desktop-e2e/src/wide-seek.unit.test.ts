/**
 Tests for the seek bar's arrow-step predicate: a step of exactly the app's 5-second arrow step satisfies the wait, so
 the documented step and the comparison agree.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BAR_STEP_S,
  seekBarMovedBack,
  seekBarMovedForward,
} from './wide-seek-waits.ts';

/**
 The app's arrow-key step on the seek bar, in seconds, copied from the producer's `seek-stop` `extra-key` handler at
 `package/music-player/desktop-app/ui/deck.slint` (Left and Right move 5 s; the app's window test asserts the same at
 `package/music-player/desktop-app/src/ui_keys_window_tests.rs:225`).
 */
const APP_ARROW_STEP_S = 5;

/**
 Position the seek bar starts from in these cases, in seconds.
 */
const START_S = 0;

await describe({
  name: 'BAR_STEP_S',
  children: [
    it({
      name: 'equals the app arrow-key step, so the documented step is the real one',
      fn: async ({ expect, }) => {
        expect(BAR_STEP_S,).toBe(APP_ARROW_STEP_S,);
      },
    },),
  ],
},);

await describe({
  name: seekBarMovedForward.name,
  children: [
    it({
      name: 'accepts a move of exactly one app arrow step forward',
      fn: async ({ expect, }) => {
        expect(seekBarMovedForward({
          from: START_S,
          to: START_S + APP_ARROW_STEP_S,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'rejects a move shorter than one app arrow step',
      fn: async ({ expect, }) => {
        expect(seekBarMovedForward({
          from: START_S,
          to: (START_S + APP_ARROW_STEP_S) - 0.5,
        },),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: seekBarMovedBack.name,
  children: [
    it({
      name: 'accepts a move of exactly one app arrow step back',
      fn: async ({ expect, }) => {
        expect(seekBarMovedBack({
          from: START_S + APP_ARROW_STEP_S,
          to: START_S,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'rejects a move shorter than one app arrow step',
      fn: async ({ expect, }) => {
        expect(seekBarMovedBack({
          from: START_S + APP_ARROW_STEP_S,
          to: START_S + 0.5,
        },),).toBe(false,);
      },
    },),
  ],
},);
