/**
 Tests for the wide seek chord checks and the seek bar waits: a failed seek must not leave a phantom target for the
 next one, and a step of exactly the app's 5-second arrow step satisfies the wait so the documented step and the
 comparison agree.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import { createRecorder, } from './recorder.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';
import {
  BAR_STEP_S,
  pauseForSeekChecks,
  seekBarMovedBack,
  seekBarMovedForward,
} from './wide-seek-waits.ts';
import {
  checkSeekSteps,
  SEEK_STEPS,
} from './seek-chord-checks.ts';
import {
  DEFAULT_REPEAT_DELAY_MS,
  DEFAULT_REPEAT_RATE,
  holdRepeatFollowsAnnouncedRate,
} from './wide-seek.ts';

/**
 A state with a position and sequence number.
 
 @param position - playback position in seconds
 
 @param seq - state sequence number
 
 @returns the state
 */
function state(position: number, seq: number,): UiState {
  return {
    seq,
    position,
    playing: false,
  } as UiState;
}

/**
 How one seek chord changes the position.
 */
type ChordBehaviour = (position: number,) => number;

/**
 Builds a stand-in session that changes its position when a chord arrives.
 
 @param initialPosition - where playback stands before the first chord
 
 @param behaviours - the position change of each chord, keyed by key and joined modifiers
 
 @returns a session fake the checks drive
 
 @example
 ```ts
 const session = seekStandIn(100, new Map([['alt+right', position => position,],]),);
 ```
 */
function seekStandIn(initialPosition: number, behaviours: ReadonlyMap<string, ChordBehaviour>,): Session {
  const holder = { current: state(initialPosition, 1,), };

  return {
    last: async () => holder.current,
    seq: async () => holder.current.seq,
    chord: async ({ mods, key, }: { mods: readonly string[]; key: string; },) => {
      const name = [...mods, key,].join('+',);
      const change = behaviours.get(name,);
      const position = change === undefined ? holder.current.position : change(holder.current.position,);
      holder.current = state(position, holder.current.seq + 1,);
    },
    waitState: async ({ after, predicate, what, }: { after?: number; predicate: (candidate: UiState,) => boolean; what: string; },) => {
      if (((after ?? 0) < holder.current.seq) && predicate(holder.current,))
        return holder.current;
      throw new CheckFailureError(`timed out waiting for ${what}`,);
    },
  } as unknown as Session;
}

/**
 Behaviour of the four chords where the first seek does not land and the rest do.
 */
const FIRST_SEEK_FAILS: ReadonlyMap<string, ChordBehaviour> = new Map([
  ['alt+right', (position: number,) => position,],
  ['alt+shift+right', (position: number,) => position + 60,],
  ['alt+left', (position: number,) => position - 10,],
  ['alt+shift+left', (position: number,) => position - 60,],
],);

await describe({
  name: checkSeekSteps.name,
  children: [
    it({
      name: 'derives the next expectation from the observed position after a failed seek, so only the broken seek fails',
      fn: async ({ expect, }) => {
        const recorder = createRecorder({ only: '', },);
        await checkSeekSteps({
          recorder,
          session: seekStandIn(100, FIRST_SEEK_FAILS,),
        },);
        const outcomes = recorder.outcomes();
        expect(outcomes.map((outcome,) => [outcome.id, outcome.ok,],),).toEqual([
          [SEEK_STEPS[0].id, false,],
          [SEEK_STEPS[1].id, true,],
          [SEEK_STEPS[2].id, true,],
          [SEEK_STEPS[3].id, true,],
        ],);
        expect(outcomes[0]?.detail,).toContain('position near 110.0 s',);
        expect(outcomes[1]?.detail,).toContain('position 160.00 s',);
      },
    },),
  ],
},);

/**
 A stand-in session whose second Ctrl+Home times out, after the check has changed the compositor's repeat rate.
 
 @param commands - every command the check sends to the compositor
 
 @returns the session fake
 
 @example
 ```ts
 const { commands, session } = repeatStandIn(commands,);
 ```
 */
function repeatStandIn(commands: string[],): Session {
  const holder = { state: state(0, 1,), };

  return {
    last: async () => holder.state,
    seq: async () => holder.state.seq,
    ok: async (line: string,) => {
      commands.push(line,);
    },
    chord: async () => {
      holder.state = state(0, holder.state.seq + 1,);
    },
    waitState: async ({ after, predicate, what, }: { after?: number; predicate: (candidate: UiState,) => boolean; what: string; },) => {
      if (what === 'the start again')
        throw new CheckFailureError(`timed out waiting for ${what}`,);
      if (((after ?? 0) < holder.state.seq) && predicate(holder.state,))
        return holder.state;
      throw new CheckFailureError(`timed out waiting for ${what}`,);
    },
  } as unknown as Session;
}

await describe({
  name: holdRepeatFollowsAnnouncedRate.name,
  children: [
    it({
      name: 'restores the default repeat rate even when a step after changing it times out',
      fn: async ({ expect, }) => {
        const commands: string[] = [];
        let caught: unknown;
        try {
          await holdRepeatFollowsAnnouncedRate(repeatStandIn(commands,),);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect(commands,).toContain(`repeat-info ${String(DEFAULT_REPEAT_RATE,)} ${String(DEFAULT_REPEAT_DELAY_MS,)}`,);
      },
    },),
  ],
},);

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
      const match = states.find(function newerAndWanted(candidate,): boolean {
        return ((after ?? 0) < candidate.seq)
          && predicate(candidate as unknown as UiState,);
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
