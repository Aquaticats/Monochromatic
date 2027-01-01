/**
 The seek bar's arrow step and the wait conditions of the pause-holding seek checks.

 The app moves the focused seek bar five seconds per Left or Right press, so a wait that proves the bar moved must
 accept a move of exactly that size.

 @example
 ```ts
 import { seekBarMovedForward, } from './wide-seek-waits.ts';

 seekBarMovedForward({ from: 0, to: 5, },); // true
 ```

 @packageDocumentation
 */

import {
  isPaused,
  isPlaying,
  tapKey,
} from './actions.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';

/**
 Position below which a track counts as restarted, in seconds.
 */
const RESTART_BELOW_S = 1.5;

/**
 Position above which a long seek counts as having moved forward, in seconds.
 */
const FAR_FORWARD_S = 50;

/**
 Step of the seek bar's arrow keys, in seconds. Copied from the producer, `package/music-player/desktop-app/ui/deck.slint`
 (`seek-stop`, `extra-key`: Left and Right move 5 s), which the app's own window test asserts as `"the slider's own
 arrows, 5 seconds"` at `package/music-player/desktop-app/src/ui_keys_window_tests.rs:225`.
 */
export const BAR_STEP_S = 5;

/**
 Tells whether a position is at least one arrow step forward of a base position.
 
 @param from - position before the Right press, in seconds
 
 @param to - position after the Right press, in seconds
 
 @returns whether the seek bar moved forward by at least BAR_STEP_S
 
 @example
 ```ts
 seekBarMovedForward({ from: 0, to: 5, },); // true
 ```
 */
export function seekBarMovedForward(
  {
    from,
    to,
  }: {
    readonly from: number;
    readonly to: number;
  },
): boolean {
  return to >= (from + BAR_STEP_S);
}

/**
 Tells whether a position is at least one arrow step back of a base position.
 
 @param from - position before the Left press, in seconds
 
 @param to - position after the Left press, in seconds
 
 @returns whether the seek bar moved back by at least BAR_STEP_S
 
 @example
 ```ts
 seekBarMovedBack({ from: 5, to: 0, },); // true
 ```
 */
export function seekBarMovedBack(
  {
    from,
    to,
  }: {
    readonly from: number;
    readonly to: number;
  },
): boolean {
  return to <= (from - BAR_STEP_S);
}

/**
 Condition: the position is back at the start of the track.
 
 @param state - a state of the app
 
 @returns whether the position is below the restart limit
 
 @example
 ```ts
 isAtStart(state,);
 ```
 */
export function isAtStart(state: UiState,): boolean {
  return state.position < RESTART_BELOW_S;
}

/**
 Condition: the position is far into the track.
 
 @param state - a state of the app
 
 @returns whether the position is above the far-forward limit
 
 @example
 ```ts
 isFarForward(state,);
 ```
 */
export function isFarForward(state: UiState,): boolean {
  return state.position > FAR_FORWARD_S;
}

/**
 Pauses the session for the seek checks. Run alone under the filter, no earlier check has started a track, so Space
 would start playback instead of pausing it; the guard starts a track first and then pauses it, so the position holds
 still between the key presses the checks make.
 
 @param session - the wide session
 
 @example
 ```ts
 await pauseForSeekChecks({ session, },);
 ```
 */
export async function pauseForSeekChecks(
  {
    session,
  }: {
    readonly session: Session;
  },
): Promise<void> {
  if (!(await session.last()).playing)
    await press({
      session,
      act: tapKey('space',),
      until: isPlaying,
      what: 'playback for the seek checks',
    },);
  await press({
    session,
    act: tapKey('space',),
    until: isPaused,
    what: 'pause for the seek checks',
  },);
}
