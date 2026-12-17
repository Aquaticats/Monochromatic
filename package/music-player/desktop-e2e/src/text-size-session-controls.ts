/**
 Launch, quit, and stepper actions of the text-size session.
 
 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  type Action,
  chordKeys,
  pauseFor,
  repeatAction,
  sequenceOf,
  tapKey,
} from './actions.ts';
import {
  type RunContext,
  startContextSession,
} from './context.ts';
import { expect, } from './errors.ts';
import { pathExists, } from './files.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { pollUntil, } from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import { SESSION_READY_MS, } from './timing.ts';
import type { UiState, } from './ui-state.ts';
import {
  hasFolder,
  isSettingsPage,
  sizesAre,
  type Sizes,
} from './text-size-session-sizing.ts';

/**
 Label of both launches, which names the scratch configuration the second launch finds again.
 */
const LABEL = 'text-size';

/**
 How many times the app process is looked for after Ctrl+Q.
 */
const EXIT_LOOKS = 40;

/**
 Pause between two looks for the app process.
 */
const EXIT_LOOK_PAUSE_MS = 200;

/**
 How long the app is given to move the keyboard position after a navigation key, in milliseconds. A move between rows
 writes no state line, so it is waited out instead of waited for.
 */
const MOVE_SETTLE_MS = 250;

/**
 From the first template, cross the remaining template and both switches to reach the collapsed Text size row.
 */
const DOWNS_TO_TEXT_SIZE = 4;

/**
 How many Down presses lead from the Pane titles stepper to the Folder names stepper: past the Group headings stepper.
 */
export const DOWNS_FROM_PANE_TITLES_TO_FOLDER_NAMES: number = 2;

/**
 How many Down presses lead from the Pane titles stepper to the Track titles stepper: past the Group headings and
 Folder names steppers.
 */
export const DOWNS_FROM_PANE_TITLES_TO_TRACK_TITLES: number = 3;

/**
 How long the player page is given to redraw with the new sizes after Escape, in milliseconds.
 */
export const PLAYER_PAGE_REDRAW_MS: number = 1_000;

/**
 Starts a launch of the app in the wide window and waits for the player page.

 @param context - the run's context

 @returns the running session; disposing it stops the unit

 @throws CheckFailureError when the session cannot start or never shows the player page

 @example
 ```ts
 await using session = await launch(context,);
 ```
 */
export async function launch(context: RunContext,): Promise<Session> {
  /**
   The running launch.
   */
  const session = await startContextSession({
    context,
    options: {
      ...WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library: context.library,
      label: LABEL,
    },
  },);
  await session.waitState({
    predicate: hasFolder,
    what: 'the player page',
    timeoutMs: SESSION_READY_MS,
  },);
  await session.findAppPid();
  return session;
}

/**
 Quits the app with Ctrl+Q and waits until its process is gone, so that the shutdown has saved what it saves.

 @param session - the running launch

 @throws CheckFailureError when the process is not found or is still running after Ctrl+Q

 @example
 ```ts
 await quitApp(session,);
 ```
 */
export async function quitApp(session: Session,): Promise<void> {
  /**
   Process id of the app, found by its own unit.
   */
  const pid = await session.findAppPid();
  expect({
    condition: pid !== '',
    message: 'the app process was not found',
  },);
  await session.chord({
    mods: ['ctrl',],
    key: 'q',
  },);

  /**
   Whether the process is gone.
   */
  const gone = await pollUntil({
    attempts: EXIT_LOOKS,
    intervalMs: EXIT_LOOK_PAUSE_MS,
    order: 'wait-then-check',
    check: async function processIsGone(): Promise<boolean> {
      return !(await pathExists(`/proc/${pid}`,));
    },
  },);
  expect({
    condition: gone,
    message: `the app process ${pid} is still running after Ctrl+Q`,
  },);
}

/**
 Builds the action that taps a navigation key of the Settings list and gives the app a moment to move the keyboard
 position, which writes no state line.

 @param key - key name

 @returns the action

 @example
 ```ts
 await tapAndSettle('down',)(session,);
 ```
 */
export function tapAndSettle(key: string,): Action {
  return sequenceOf([
    tapKey(key,),
    pauseFor(MOVE_SETTLE_MS,),
  ],);
}

/**
 Moves the keyboard to the first row of the Settings list.
 */
export const MOVE_TO_FIRST_ROW: Action = tapAndSettle('home',);

/**
 Moves the keyboard to the last row of the Settings list, the Licenses row.
 */
export const MOVE_TO_LAST_ROW: Action = tapAndSettle('end',);

/**
 Moves the keyboard up by one row without changing a size.
 */
export const MOVE_UP_ONE_ROW: Action = tapAndSettle('up',);

/**
 Moves the keyboard down by one row without changing a size.
 */
export const MOVE_DOWN_ONE_ROW: Action = tapAndSettle('down',);

/**
 Opens Settings and puts the keyboard on the first stepper row, Pane titles.

 @param session - the running launch

 @throws CheckFailureError when Settings does not open

 @example
 ```ts
 await openSettingsOnFirstStepper(session,);
 ```
 */
export async function openSettingsOnFirstStepper(session: Session,): Promise<void> {
  await press({
    session,
    act: chordKeys({
      mods: [
        'ctrl',
        'alt',
      ],
      key: 's',
    },),
    until: isSettingsPage,
    what: 'Settings',
  },);
  await wait(MOVE_SETTLE_MS,);
  await MOVE_TO_FIRST_ROW(session,);
  await repeatAction({
    action: MOVE_DOWN_ONE_ROW,
    times: DOWNS_TO_TEXT_SIZE,
  },)(session,);
  await tapAndSettle('space',)(session,);
  await MOVE_DOWN_ONE_ROW(session,);
}

/**
 Presses Left or Right on the stepper row under the keyboard and waits for the size it must cause.

 @param session - the running launch

 @param key - `left` or `right`

 @param wanted - the four sizes after the press

 @returns the state with the wanted sizes

 @throws CheckFailureError when the sizes do not arrive

 @example
 ```ts
 await stepTo({ session, key: 'right', wanted: defaultSizesWith({ paneTitle: PANE_TITLE_ONE_RIGHT_PX, },), },);
 ```
 */
export async function stepTo(
  {
    session,
    key,
    wanted,
  }: {
    readonly key: 'left' | 'right';
    readonly session: Session;
    readonly wanted: Sizes;
  },
): Promise<UiState> {
  return await press({
    session,
    act: tapKey(key,),
    until: sizesAre(wanted,),
    what: `${key} arrow giving the sizes ${JSON.stringify(wanted,)}`,
  },);
}

/**
 Builds the action that presses Left on the stepper row under the keyboard and waits for the sizes it must cause.

 @param wanted - the four sizes after the press

 @returns the action

 @example
 ```ts
 await pressingLeftGives(defaultSizesWith({ folderName: SMALLEST_PX, },),)(session,);
 ```
 */
export function pressingLeftGives(wanted: Sizes,): Action {
  return async function pressLeft(session: Session,): Promise<void> {
    await stepTo({
      session,
      key: 'left',
      wanted,
    },);
  };
}
