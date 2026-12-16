/**
 Tests for the seek bar's arrow-step predicate: a step of exactly the app's 5-second arrow step satisfies the wait, so
 the documented step and the comparison agree.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';
import {
  BAR_STEP_S,
  pauseForSeekChecks,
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

/**
 A stand-in session that starts with nothing playing and toggles playback on each Space press.
 
 @returns its session, the keys it received and the latest playback state
 */
function standInSeeking(): {
  readonly keys: readonly string[];
  readonly session: Session;
  readonly state: () => { readonly playing: boolean; readonly seq: number; };
} {
  const keys: string[] = [];
  const states = [{ playing: false, seq: 1, },];
  function current(): { readonly playing: boolean; readonly seq: number; } {
    return states.at(-1) as { readonly playing: boolean; readonly seq: number; };
  }
  function log(playing: boolean,): void {
    states.push({ playing, seq: states.length + 1, },);
  }
  const session = {
    async last() {
      return current() as unknown as UiState;
    },
    async seq() {
      return current().seq;
    },
    async tap(key: string,) {
      keys.push(key,);
      if (key === 'space')
        log(!current().playing,);
    },
    async waitState({ after, predicate, what, }: { readonly after?: number; readonly predicate: (state: UiState,) => boolean; readonly what: string; },) {
      const match = states.find(function newerAndWanted(state,): boolean {
        return ((after ?? 0) < state.seq)
          && predicate(state as unknown as UiState,);
      },);
      if (match === undefined)
        throw new Error(`timed out waiting for ${what}`,);
      return match as unknown as UiState;
    },
  } as unknown as Session;
  return {
    keys,
    session,
    state: current,
  };
}

await describe({
  name: pauseForSeekChecks.name,
  children: [
    it({
      name: 'starts a track and then pauses when nothing plays, so the seek keys move a still position',
      fn: async ({ expect, }) => {
        const stand = standInSeeking();
        await pauseForSeekChecks({ session: stand.session, },);
        expect(stand.keys,).toEqual(['space', 'space',],);
        expect(stand.state().playing,).toBe(false,);
      },
    },),
  ],
},);
