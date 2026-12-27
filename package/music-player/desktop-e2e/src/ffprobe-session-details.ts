/**
 Opening File details of the refused and ordinary tracks in the ffprobe session.

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  tapKey,
} from './actions.ts';
import { isMenuClosed, } from './conditions.ts';
import {
  expect,
} from './errors.ts';
import {
  focusTrackList,
  waitForRingTitle,
} from './ffprobe-session-steps.ts';
import {
  countLogLines,
  waitForLogLines,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import {
  EFFECT_SETTLE_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';
import type { UiState, } from './ui-state.ts';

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
 Opens the track menu with its first row highlighted.

 @param session - the running session

 @example
 ```ts
 await openTrackMenu(session,);
 ```
 */
async function openTrackMenu(session: Session,): Promise<void> {
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: 'enter',
    },),
    until: menuHasFirstRow,
    what: 'the track menu with its first row highlighted',
  },);
}

/**
 Chooses File details from the open track menu.

 @param session - the running session

 @example
 ```ts
 await chooseFileDetails(session,);
 ```
 */
async function chooseFileDetails(session: Session,): Promise<void> {
  await press({
    session,
    act: tapKey('d',),
    until: isMenuClosed,
    what: 'the menu closing after D opens File details',
  },);
}

/**
 Selects the refused track from the track list and opens its File details.

 @param session - the running session

 @throws CheckFailureError when the menu does not close or the reading line never appears

 @example
 ```ts
 await showRefusedFileDetails(session,);
 ```
 */
export async function showRefusedFileDetails(session: Session,): Promise<void> {
  await focusTrackList(session,);
  await session.tap('home',);
  await waitForRingTitle({
    session,
    text: 'refused',
    what: 'Home selecting the refused file',
  },);
  await openTrackMenu(session,);
  await chooseFileDetails(session,);
  /**
   Whether the app logged the reading line in time.
   */
  const reading = await waitForLogLines({
    session,
    text: 'file details reading',
    atLeast: 1,
    timeoutMs: STATE_TIMEOUT_MS,
  },);
  expect({
    condition: reading,
    message: 'File details of the refused file never entered the reading state',
  },);
}

/**
 Selects the ordinary track, opens its File details, and checks that it shows without entering the reading state.

 @param session - the running session

 @returns how many reading lines the session had before the ordinary file's dialog opened

 @throws CheckFailureError when the dialog never shows or enters the reading state

 @example
 ```ts
 await showOrdinaryFileDetails(session,);
 ```
 */
export async function showOrdinaryFileDetails(session: Session,): Promise<number> {
  await session.tap('escape',);
  await wait(EFFECT_SETTLE_MS,);
  await focusTrackList(session,);
  /**
   State after the refused dialog closed.
   */
  const afterEscape = await session.last();
  /**
   Title of the row under the ring after the dialog closed.
   */
  const ringTitle = afterEscape.ring_track_title;
  if (!ringTitle.includes('ordinary',)) {
    if (!ringTitle.includes('refused',)) {
      await session.tap('home',);
      await waitForRingTitle({
        session,
        text: 'refused',
        what: 'Home selecting the refused file again',
      },);
    }
    await session.tap('down',);
    await waitForRingTitle({
      session,
      text: 'ordinary',
      what: 'Down selecting the ordinary file',
    },);
  }
  await openTrackMenu(session,);
  /**
   How many lines of each kind the session logged before the ordinary file's menu choice.
   */
  const before = {
    reading: await countLogLines({
      session,
      text: 'file details reading',
    },),
    shown: await countLogLines({
      session,
      text: 'file details shown',
    },),
  };
  await chooseFileDetails(session,);
  /**
   Whether the ordinary file's facts arrived in time.
   */
  const shown = await waitForLogLines({
    session,
    text: 'file details shown',
    atLeast: before.shown + 1,
    timeoutMs: STATE_TIMEOUT_MS,
  },);
  expect({
    condition: shown,
    message: 'File details of the ordinary file did not show its facts',
  },);
  /**
   How many reading lines the session has now.
   */
  const readingAfter = await countLogLines({
    session,
    text: 'file details reading',
  },);
  expect({
    condition: readingAfter === before.reading,
    message: `File details of the ordinary file entered the reading state instead of showing at once (${before.reading} reading lines before, ${readingAfter} after)`,
  },);
  return before.reading;
}
