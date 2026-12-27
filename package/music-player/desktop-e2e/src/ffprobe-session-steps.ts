/**
 The start of the ffprobe session: starting its session and moving the keyboard and ring to the two tracks.

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  focusIs,
} from './actions.ts';
import {
  type RunContext,
  startContextSession,
} from './context.ts';
import {
  expect,
} from './errors.ts';
import {
  APP_EXIT_STATUS_ENV,
  STAND_IN_PID_ENV,
} from './ffprobe-stand-in.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { pollUntilDeadline, } from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import {
  SESSION_READY_MS,
  STATE_POLL_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';
import type { UiState, } from './ui-state.ts';

/**
 Condition: the wide layout shows the player page with its first folder.

 @param state - a state of the app

 @returns whether a folder is shown and the layout is unfolded

 @example
 ```ts
 isUnfoldedWithFolder(state,);
 ```
 */
function isUnfoldedWithFolder(state: UiState,): boolean {
  return (state.folder !== '') && state.unfolded;
}

/**
 Condition: the track menu is open with its first row highlighted.

 @param state - a state of the app

 @returns whether the menu is open and its ring is on the first row

 @example
 ```ts
 menuHasFirstRow(state,);
 ```
 */
function menuHasFirstRow(state: UiState,): boolean {
  return state.menu_open && (state.menu_ring === 0);
}

/**
 Names the file in the ring.

 @param state - a state of the app

 @returns the title of the row under the ring

 @example
 ```ts
 ringTitleOf(state); // '01 refused'
 ```
 */
function ringTitleOf(state: UiState,): string {
  return state.ring_track_title;
}

/**
 Starts one session with the session's own bin directory holding the stand-in and the wrapper.

 @param context - the run's context

 @param label - names the session and its scratch configuration

 @param library - folder with the refused and ordinary tracks

 @param pidFile - file the stand-in writes its process id into

 @param statusFile - file the wrapper writes the app's exit code into

 @param wrapperPath - wrapper placed before the app binary

 @returns the running session with its app process looked up

 @throws CheckFailureError when the session never shows the player page or the app process is not found

 @example
 ```ts
 await using session = await startFfprobeSession({ context, label: 'ffprobe-quit', library, pidFile, statusFile, wrapperPath, },);
 ```
 */
export async function startFfprobeSession(
  {
    context,
    label,
    library,
    pidFile,
    statusFile,
    wrapperPath,
  }: {
    readonly context: RunContext;
    readonly label: string;
    readonly library: string;
    readonly pidFile: string;
    readonly statusFile: string;
    readonly wrapperPath: string;
  },
): Promise<Session> {
  /**
   The running session.
   */
  const session = await startContextSession({
    context,
    options: {
      ...WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library,
      label,
      extraEnv: {
        [STAND_IN_PID_ENV]: pidFile,
        [APP_EXIT_STATUS_ENV]: statusFile,
      },
      appPrefix: [wrapperPath,],
    },
  },);
  await session.waitState({
    predicate: isUnfoldedWithFolder,
    what: `the unfolded player page with its first folder of ${label}`,
    timeoutMs: SESSION_READY_MS,
  },);
  /**
   Process id of the app, or empty when none was found.
   */
  const pid = await session.findAppPid();
  expect({
    condition: pid !== '',
    message: `no process of the app was found for ${label}`,
  },);
  return session;
}

/**
 Puts the keyboard on the track list, unless it is there already.

 @param session - the running session

 @example
 ```ts
 await focusTrackList(session,);
 ```
 */
export async function focusTrackList(session: Session,): Promise<void> {
  if ((await session.last()).focus === 'track-list')
    return;
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: '2',
    },),
    until: focusIs('track-list',),
    what: 'focus on the track list',
  },);
}

/**
 Waits until the ring is on a row whose title contains a text.

 @param session - the running session

 @param text - text the row title must contain

 @param what - words for the timeout message

 @throws CheckFailureError when no row with that title gets the ring in time

 @example
 ```ts
 await waitForRingTitle({ session, text: 'refused', what: 'Home selecting the refused file', },);
 ```
 */
export async function waitForRingTitle(
  {
    session,
    text,
    what,
  }: {
    readonly session: Session;
    readonly text: string;
    readonly what: string;
  },
): Promise<void> {
  /**
   Whether a row with that title got the ring in time.
   */
  const there = await pollUntilDeadline({
    timeoutMs: STATE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function ringHasText(): Promise<boolean> {
      /**
       Latest state before the look.
       */
      const state = await session.last();
      /**
       Title of the row under the ring.
       */
      const title = ringTitleOf(state,);
      return title.includes(text,);
    },
  },);
  expect({
    condition: there,
    message: `${what}: the ring is on "${ringTitleOf(await session.last(),)}", not a row titled like "${text}"`,
  },);
}
