/**
 The text-size session: the Text size setting in two launches of the app over the same scratch configuration. The first
 launch checks the default sizes, changes sizes with Left and Right on the stepper rows of Settings (one pixel a press,
 stopping at 10), puts all four back with the Reset text sizes row, and sets two sizes again before quitting; the second
 launch checks that the two sizes survived Ctrl+Q and a restart.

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
  repeatAction,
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
  PANE_TITLE_ONE_RIGHT_PX,
  PANE_TITLE_TWO_RIGHTS_PX,
  SAVED_SIZES,
  SMALLEST_PX,
  sizesAre,
  sizesOf,
  TRACK_TITLE_ONE_RIGHT_PX,
} from './text-size-session-sizing.ts';
import {
  DOWNS_FROM_PANE_TITLES_TO_FOLDER_NAMES,
  DOWNS_FROM_PANE_TITLES_TO_TRACK_TITLES,
  launch,
  MOVE_DOWN_ONE_ROW,
  MOVE_TO_LAST_ROW,
  MOVE_UP_ONE_ROW,
  openSettingsOnFirstStepper,
  PLAYER_PAGE_REDRAW_MS,
  pressingLeftGives,
  quitApp,
  stepTo,
} from './text-size-session-controls.ts';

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
    title: 'Right and Left on a stepper row of Settings change that size by one pixel, and Left stops at 10 px',
    body: async function keysStep(): Promise<string> {
      await openSettingsOnFirstStepper(session,);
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
      await repeatAction({
        action: MOVE_DOWN_ONE_ROW,
        times: DOWNS_FROM_PANE_TITLES_TO_FOLDER_NAMES,
      },)(session,);
      await sequenceOf(FOLDER_NAME_SIZES_ON_THE_WAY_DOWN.map(
        function leftGivesFolderName(folderName: number,): Action {
          return pressingLeftGives(defaultSizesWith({
            paneTitle: PANE_TITLE_TWO_RIGHTS_PX,
            folderName,
          },),);
        },
      ),)(session,);
      await noEffect({
        session,
        act: tapKey('left',),
        watch: sizesOf,
        what: 'Left on Folder names at 10 px',
      },);
      await MOVE_DOWN_ONE_ROW(session,);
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
    id: 'text-size/reset-row-restores-the-defaults',
    title: 'End, Up and Enter on the Reset text sizes row put all four sizes back, and the row then does nothing',
    body: async function resetRow(): Promise<string> {
      await MOVE_TO_LAST_ROW(session,);
      await MOVE_UP_ONE_ROW(session,);
      await press({
        session,
        act: tapKey('enter',),
        until: sizesAre(DEFAULT_SIZES,),
        what: 'Enter on the Reset text sizes row putting all four sizes back',
      },);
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
    title: 'two sizes set again are the ones the player page logs after Escape',
    body: async function setAgain(): Promise<string> {
      await openSettingsOnFirstStepper(session,);
      await stepTo({
        session,
        key: 'right',
        wanted: defaultSizesWith({ paneTitle: PANE_TITLE_ONE_RIGHT_PX, },),
      },);
      await repeatAction({
        action: MOVE_DOWN_ONE_ROW,
        times: DOWNS_FROM_PANE_TITLES_TO_TRACK_TITLES,
      },)(session,);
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
  await quitApp(session,);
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
