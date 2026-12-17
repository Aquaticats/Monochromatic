/**
 Actions and watched fields shared by the wide and narrow click-through checks.
 
 @module
 */


import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  type Action,
  clickAt,
  isPaused,
  pauseFor,
  sequenceOf,
  tapKey,
  typeText,
} from './actions.ts';
import {
  TRACK_ROW_STEP_PX,
  WIDE_POINTS,
  type WindowPoint,
} from './layout.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';

/**
 A window position in pixels.
 */
type Point = {
  readonly x: number;
  readonly y: number;
};

/**
 How long a one-line notice stays: the 4 s floor of a brief message plus its reading time, rounded up.
 */
export const NOTICE_GONE_MS = 5_200;

/**
 Time for a toast to finish its fade in before it is clicked.
 */
export const TOAST_FADE_MS = 300;

/**
 Row A: the first track row of the folder on screen, the point the track menu checks use as well.
 */
export const ROW_A: WindowPoint = WIDE_POINTS.trackRow;

/**
 Row B: the second track row of the folder on screen.
 */
export const ROW_B: WindowPoint = {
  x: WIDE_POINTS.trackRow
    .x,
  y: WIDE_POINTS.trackRow
    .y
    + TRACK_ROW_STEP_PX,
};

/**
 How long a selected row is watched to see that it stays paused, in milliseconds.
 */
export const SELECT_STAYS_PAUSED_MS = 1_500;

/**
 Fields that a click on a page or a toast must leave alone: the page, the playing track and its state, the mode, the folder,
 the focused element and its zone, and the query.

 @param state - a state of the app

 @returns the watched fields

 @example
 ```ts
 clickLeftThingsAlone(state,);
 ```
 */
export function clickLeftThingsAlone(state: UiState,): readonly unknown[] {
  return [
    state.route,
    state.current_index,
    state.playing,
    state.mode,
    state.folder,
    state.focus,
    state.zone,
    state.search_query,
  ];
}

/**
 Fields that a click on a toast must leave alone: the page, the playing track and its state, the mode, and the folder.
 
 @param state - a state of the app
 
 @returns the watched fields
 
 @example
 ```ts
 clickLeftPlaybackAlone(state,);
 ```
 */
export function clickLeftPlaybackAlone(state: UiState,): readonly unknown[] {
  return [
    state.route,
    state.current_index,
    state.playing,
    state.mode,
    state.folder,
  ];
}

/**
 Time the app gets to apply typed text before the key that makes it report it, in milliseconds.
 */
const TYPED_TEXT_SETTLE_MS = 600;

/**
 Types the word the checks search for, then presses Down.
 
 The app writes its query into the state log only when something else makes it log a line, so typed text is not visible in
 the log right away; Down on the results is such an event, and it carries the query the field really holds.
 */
export const TYPE_QUERY_THEN_DOWN: Action = sequenceOf([
  typeText('tone',),
  pauseFor(TYPED_TEXT_SETTLE_MS,),
  tapKey('down',),
],);

/**
 Condition: the Search query is the word the checks type.
 
 @param state - a state of the app
 
 @returns whether the query reads `tone`
 
 @example
 ```ts
 queryIsTone(state,);
 ```
 */
export function queryIsTone(state: UiState,): boolean {
  return state.search_query === 'tone';
}

/**
 Clicks each point in turn.
 
 @param points - window positions in pixels
 
 @returns the action
 
 @example
 ```ts
 clicksAt([{ x: 700, y: 300, },],);
 ```
 */
export function clicksAt(points: readonly Point[],): Action {
  return sequenceOf(points.map(function clickPoint(point,): Action {
    return clickAt(point,);
  },),);
}

/**
 Pauses playback when it runs.
 
 The tracks of the long folder are a second or two long, so the playing track would move on by itself while a check watches
 it. A key press pauses it: the lists and the surface keep Space for play and pause.
 
 @param session - the wide session
 
 @example
 ```ts
 await pausePlayback(session,);
 ```
 */
export async function pausePlayback(session: Session,): Promise<void> {
  if ((await session.last()).playing)
    await press({
      session,
      act: tapKey('space',),
      until: isPaused,
      what: 'playback pausing',
    },);
}
