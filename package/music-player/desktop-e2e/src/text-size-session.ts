/**
 The text-size session: the Text size page of the desktop player over two launches of the app on the same scratch
 configuration. The first launch checks the default sizes, opens the Text size page from the Settings list, steps
 sizes with Left and Right on the stepper rows (one pixel a press, stopping at 10), types sizes into the number fields
 (replacement, clamping, empty keeps old, Escape restores), puts all four back with the Reset text sizes row, and sets
 two sizes again before quitting; the second launch checks that the two sizes survived Ctrl+Q and a restart.

 @example
 ```ts
 import { runTextSizeSession, } from './text-size-session.ts';

 await runTextSizeSession(context,);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  type Action,
  focusIs,
  sequenceOf,
  tapKey,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import {
  noEffect,
  press,
} from './press.ts';
import {
  DEFAULT_SIZES,
  defaultSizesWith,
  FOLDER_NAME_SIZES_ON_THE_WAY_DOWN,
  isPlayerRoute,
  isSettingsPage,
  LARGEST_PX,
  PANE_TITLE_ONE_RIGHT_PX,
  PANE_TITLE_TWO_RIGHTS_PX,
  SAVED_SIZES,
  SMALLEST_PX,
  sizesAre,
  sizesOf,
  TRACK_TITLE_ONE_RIGHT_PX,
} from './text-size-session-sizing.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import {
  launch,
  moveToNumber,
  MOVE_SETTLE_MS,
  openSettingsOnTextSizePage,
  PLAYER_PAGE_REDRAW_MS,
  pressingLeftGives,
  resetWithRow,
  stepTo,
  typeSize,
} from './text-size-session-controls.ts';

/**
 Row index of Folder names on the Text size page.
 */
const FOLDER_NAMES_ROW = 2;

/**
 Row index of Track titles on the Text size page.
 */
const TRACK_TITLES_ROW = 3;

/**
 Records the checks of the first launch; the app quits at the end.

 @param context - the run's context

 @throws CheckFailureError when a launch cannot start or the app does not quit

 @example
 ```ts
 await runFirstLaunch(context,);
 ```
 */
async function runFirstLaunch(context: RunContext,): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;

  /**
   The first launch; leaving the function stops it.
   */
  await using session = await launch(context,);
  recorder.setGroup('text-size',);
  await recorder.check({
    id: 'text-size/defaults-are-todays-sizes',
    title: 'with no saved setting the four sizes are the ones the player always drew: 20, 20, 14 and 14 px',
    body: async function defaults(): Promise<string> {
      /**
       The first state of the launch.
       */
      const state = await session.last();
      expect({
        condition: sizesAre(DEFAULT_SIZES,)(state,),
        message: `the sizes in a fresh configuration are ${JSON.stringify(sizesOf(state,),)}`,
      },);
      await session.shot('text-size-defaults-player',);
      return `sizes ${JSON.stringify(sizesOf(state,),)}`;
    },
  },);

  await recorder.check({
    id: 'text-size/keys-step-a-size',
    title: 'the Text size row opens the page with the first number focused; Right and Left change a size by one pixel, Left stops at 10 px',
    body: async function keysStep(): Promise<string> {
      await openSettingsOnTextSizePage(session,);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({ paneTitle: PANE_TITLE_ONE_RIGHT_PX, },),
      },);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({ paneTitle: PANE_TITLE_TWO_RIGHTS_PX, },),
      },);
      await moveToNumber({
        session,
        index: FOLDER_NAMES_ROW,
      },);
      await sequenceOf(FOLDER_NAME_SIZES_ON_THE_WAY_DOWN.map(
        function leftGivesFolderName(folderNameSizePx: number,): Action {
          return pressingLeftGives(defaultSizesWith({
            paneTitle: PANE_TITLE_TWO_RIGHTS_PX,
            folderName: folderNameSizePx,
          },),);
        },
      ),)(session,);
      await noEffect({
        session,
        act: tapKey('left',),
        watch: sizesOf,
        what: 'Left on Folder names at 10 px',
      },);
      await moveToNumber({
        session,
        index: TRACK_TITLES_ROW,
      },);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({
          paneTitle: PANE_TITLE_TWO_RIGHTS_PX,
          folderName: SMALLEST_PX,
          trackTitle: TRACK_TITLE_ONE_RIGHT_PX,
        },),
      },);
      await session.shot('text-size-settings-section',);
      return 'pane titles 22, folder names 10 (stopped there), track titles 15';
    },
  },);

  await recorder.check({
    id: 'text-size/typed-number-applies-and-clamps',
    title: 'Enter on a number starts typing; Enter applies the typed size, an out-of-range size clamps to 32, an empty field keeps the old value and Escape restores it',
    body: async function typedNumber(): Promise<string> {
      /**
       Sizes with the track title set to 18 beside the earlier changes.
       */
      const withTyped = defaultSizesWith({
        paneTitle: PANE_TITLE_TWO_RIGHTS_PX,
        folderName: SMALLEST_PX,
        trackTitle: 18,
      },);
      await typeSize({
        session,
        index: TRACK_TITLES_ROW,
        text: '18',
        wanted: withTyped,
      },);
      await session.shot('text-size-typed-18',);

      /**
       Sizes with the track title clamped to the largest allowed size.
       */
      const clamped = defaultSizesWith({
        paneTitle: PANE_TITLE_TWO_RIGHTS_PX,
        folderName: SMALLEST_PX,
        trackTitle: LARGEST_PX,
      },);
      await typeSize({
        session,
        index: TRACK_TITLES_ROW,
        text: '99',
        wanted: clamped,
      },);

      await press({
        session,
        act: tapKey('enter',),
        until: focusIs(`text-size-${TRACK_TITLES_ROW}-field`,),
        what: 'the Track titles field',
      },);
      await session.tap('delete',);
      await noEffect({
        session,
        act: tapKey('enter',),
        watch: sizesOf,
        what: 'Enter on an empty field',
      },);
      expect({
        condition: focusIs(`text-size-${TRACK_TITLES_ROW}-number`,)(await session.last(),),
        message: 'the empty field left the keyboard on the number',
      },);

      await press({
        session,
        act: tapKey('enter',),
        until: focusIs(`text-size-${TRACK_TITLES_ROW}-field`,),
        what: 'the Track titles field again',
      },);
      await session.type('12',);
      /**
       State after Escape cancels typing of 12.
       */
      const cancelled = await press({
        session,
        act: tapKey('escape',),
        until: focusIs(`text-size-${TRACK_TITLES_ROW}-number`,),
        what: 'Escape restoring the old size',
      },);
      expect({
        condition: sizesAre(clamped,)(cancelled,),
        message: `Escape changed the sizes: ${JSON.stringify(sizesOf(cancelled,),)}`,
      },);
      expect({
        condition: isSettingsPage(cancelled,) || (cancelled.route === 'TextSize'),
        message: `Escape left the Text size page: route ${cancelled.route}`,
      },);
      return 'typed 18, clamped 99 to 32, kept 32 on an empty field and after Escape';
    },
  },);

  await recorder.check({
    id: 'text-size/reset-row-restores-the-defaults',
    title: 'Enter on the Reset text sizes row of the page puts all four sizes back, and the row then does nothing',
    body: async function resetRow(): Promise<string> {
      await resetWithRow({
        session,
        wanted: DEFAULT_SIZES,
      },);
      await wait(MOVE_SETTLE_MS,);
      await noEffect({
        session,
        act: tapKey('enter',),
        watch: sizesOf,
        what: 'Enter on the Reset text sizes row at the defaults',
      },);
      return 'all four sizes are 20, 20, 14 and 14 px again';
    },
  },);

  await recorder.check({
    id: 'text-size/sizes-show-in-the-player',
    title: 'two sizes set again are the ones the player page logs after Escape closes wide Settings',
    body: async function setAgain(): Promise<string> {
      await press({
        session,
        act: tapKey('escape',),
        until: isPlayerRoute,
        what: 'the player page after Escape',
      },);
      await wait(MOVE_SETTLE_MS,);
      await openSettingsOnTextSizePage(session,);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({ paneTitle: PANE_TITLE_ONE_RIGHT_PX, },),
      },);
      await moveToNumber({
        session,
        index: TRACK_TITLES_ROW,
      },);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({
          paneTitle: PANE_TITLE_ONE_RIGHT_PX,
          trackTitle: TRACK_TITLE_ONE_RIGHT_PX,
        },),
      },);
      await stepTo({
        session,
        key: 'right',
        wanted: SAVED_SIZES,
      },);
      await press({
        session,
        act: tapKey('escape',),
        until: isPlayerRoute,
        what: 'the player page after Escape',
      },);
      await wait(PLAYER_PAGE_REDRAW_MS,);
      await session.shot('text-size-21-and-16-player',);
      expect({
        condition: sizesAre(SAVED_SIZES,)(await session.last(),),
        message: 'leaving Settings changed a size',
      },);
      return 'pane titles 21 and track titles 16 px on the player page';
    },
  },);
  await quitAndWaitProcessGone(session,);
}

/**
 Records the check of the second launch: the two sizes saved in the first launch are still in force.

 @param context - the run's context

 @throws CheckFailureError when the launch cannot start

 @example
 ```ts
 await runSecondLaunch(context,);
 ```
 */
async function runSecondLaunch(context: RunContext,): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;

  /**
   The second launch over the same scratch configuration; leaving the function stops it.
   */
  await using session = await launch(context,);
  await recorder.check({
    id: 'text-size/sizes-survive-restart',
    title: 'the sizes set before Ctrl+Q are still in force after a restart',
    body: async function sizesSurvive(): Promise<string> {
      /**
       The state of the second launch.
       */
      const state = await session.last();
      expect({
        condition: sizesAre(SAVED_SIZES,)(state,),
        message: `the sizes after the restart are ${JSON.stringify(sizesOf(state,),)}, not ${JSON.stringify(SAVED_SIZES,)}`,
      },);
      await session.shot('text-size-after-restart-player',);
      return `sizes ${JSON.stringify(sizesOf(state,),)} after the restart`;
    },
  },);
}

/**
 Runs the text-size session: the first launch with its checks and its quit, then the second launch.

 @param context - the run's context

 @throws CheckFailureError when a launch cannot start or the app does not quit

 @throws SafetyStopError when the app plays anywhere but the private sink

 @example
 ```ts
 await runTextSizeSession(context,);
 ```
 */
export async function runTextSizeSession(context: RunContext,): Promise<void> {
  await runFirstLaunch(context,);
  await runSecondLaunch(context,);
}
