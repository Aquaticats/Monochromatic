/**
 Tests for the wide seek chord checks: a failed seek must not leave a phantom target for the next one.
 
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
