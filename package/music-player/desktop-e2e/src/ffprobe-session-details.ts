/**
 Read the finished File details card on the screen.
 A slow disk can still show the loading state, so wait for the new result.

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  tapKey,
} from './actions.ts';
import {
  isMenuClosed,
  menuHasFirstRow,
} from './conditions.ts';
import { expect, } from './errors.ts';
import {
  type DetailsTrack,
  selectDetailsTrack,
} from './ffprobe-session-steps.ts';
import { expectOnlyControl, } from './ffprobe-stand-in.ts';
import {
  lettersOf,
  wordsDrawnIn,
} from './image-words.ts';
import { WIDE_WINDOW, } from './layout.ts';
import {
  countLogLines,
  waitForLogLines,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { press, } from './press.ts';
import { restoredOnExit, } from './restore-on-exit.ts';
import type { Session, } from './session.ts';
import {
  EFFECT_SETTLE_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';

/**
 The centered card in file_details.slint has a maximum width of 840 px.
 Its height varies with the number of fields.
 */
const CARD_WIDTH = 840;

/**
 The app logs this when it installs the facts for one dialog.
 */
const DETAILS_SHOWN = 'file details shown';

/**
 Opens File details from the focused row and waits for a fresh result.

 @param session - player with the intended track selected

 @throws CheckFailureError when the menu or facts fail to appear
 */
async function openDetails(session: Session,): Promise<void> {
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: 'enter',
    },),
    until: menuHasFirstRow,
    what: 'the track menu with its first row highlighted',
  },);
  /**
   Ignore results from other rows in the same session.
   */
  const previous = await countLogLines({
    session,
    text: DETAILS_SHOWN,
  },);
  await press({
    session,
    act: tapKey('d',),
    until: isMenuClosed,
    what: 'the menu closing after D opens File details',
  },);
  expect({
    condition: await waitForLogLines({
      session,
      text: DETAILS_SHOWN,
      atLeast: previous + 1,
      timeoutMs: STATE_TIMEOUT_MS,
    },),
    message: 'File details never showed the selected file’s facts',
  },);
}

/**
 Verifies the rendered sound fields and the absence of any ffprobe calls by the app.

 @param session - player whose track list is open

 @param track - file to select independently of the preceding check

 @param required - visible field values whose punctuation and whitespace may vary

 @param record - runner's control invocation followed by any unexpected calls

 @returns words read from the dialog

 @throws CheckFailureError when the dialog omits a fact or the app runs ffprobe

 @example
 ```ts
 await checkDetails({ session, track: '01 damaged.mka', required: ['Unknown',], record, },);
 ```
 */
export async function checkDetails(
  {
    session,
    track,
    required,
    record,
  }: {
    readonly session: Session;
    readonly track: DetailsTrack;
    readonly required: readonly string[];
    readonly record: string;
  },
): Promise<string> {
  await selectDetailsTrack({
    session,
    track,
  },);
  await openDetails(session,);
  /**
   Return to the track list even when an expectation fails.
   */
  await using _close = restoredOnExit(async function closeDetails(): Promise<void> {
    await session.tap('escape',);
    await wait(EFFECT_SETTLE_MS,);
  },);
  // The log precedes the next frame of the compositor.
  await wait(EFFECT_SETTLE_MS,);
  /**
   The numeric prefix is unique in the fixture library.
   */
  const row = track.slice(
    0,
    track.indexOf(' ',),
  );
  /**
   Capture the loaded dialog before dismissing it.
   */
  const shot = await session.shot(`file-details-${row}`,);
  /**
   Read the card to check what appears on screen.
   */
  const words = await wordsDrawnIn({
    shot,
    box: {
      x: (WIDE_WINDOW.width - CARD_WIDTH) / 2,
      y: 0,
      width: CARD_WIDTH,
      height: WIDE_WINDOW.height,
    },
  },);
  await expectOnlyControl(record,);
  for (const field of [
    'File details',
    'Format',
    'Sample rate',
    ...required,
  ]) {
    expect({
      condition: words.includes(lettersOf(field,),),
      message: `File details for ${track} did not show "${field}". Read "${words}" from ${shot}`,
    },);
  }
  return `${track} showed ${required.join(', ',)} without invoking ffprobe`;
}
