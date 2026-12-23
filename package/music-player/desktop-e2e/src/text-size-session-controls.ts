/**
 Launch, quit, and page actions of the text-size session.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  type Action,
  chordKeys,
  focusIs,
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
import {
  press,
  tabTo,
} from './press.ts';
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
export const MOVE_SETTLE_MS = 250;

/**
 How many Down presses lead from the first template row of the Settings list to the Text size row: past the other
 template row, the Auto-play switch and the Invert theme switch.
 */
const DOWNS_TO_TEXT_SIZE = 4;

/**
 How many Tab presses may be needed to reach a number or the Reset row on the Text size page.
 */
const PAGE_TAB_LIMIT = 20;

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
 Moves the keyboard down by one row without changing a size.
 */
export const MOVE_DOWN_ONE_ROW: Action = tapAndSettle('down',);

/**
 Condition: the Text size page shows with its first number focused.

 @param state - a state of the app

 @returns whether the page is open and row zero's number holds the keyboard

 @example
 ```ts
 textSizePageOnFirstNumber(state,);
 ```
 */
function textSizePageOnFirstNumber(state: UiState,): boolean {
  return (state.route === 'TextSize') && (state.focus === 'text-size-0-number');
}

/**
 Opens Settings and the Text size page, leaving the keyboard on the first number.

 @param session - the running launch

 @throws CheckFailureError when Settings or the page does not open

 @example
 ```ts
 await openSettingsOnTextSizePage(session,);
 ```
 */
export async function openSettingsOnTextSizePage(session: Session,): Promise<void> {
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
  await press({
    session,
    act: tapKey('enter',),
    until: textSizePageOnFirstNumber,
    what: 'the Text size page with the first number focused',
  },);
  await wait(MOVE_SETTLE_MS,);
}

/**
 Tabs to the number of one text-size row.

 @param session - the running launch

 @param index - row index from 0 to 3, in the order of the page's rows

 @throws CheckFailureError when Tab never reaches that number

 @example
 ```ts
 await moveToNumber({ session, index: 2, },);
 ```
 */
export async function moveToNumber(
  {
    session,
    index,
  }: {
    readonly index: number;
    readonly session: Session;
  },
): Promise<void> {
  /**
   Focus label of the row's number stop.
   */
  const number = `text-size-${index}-number`;
  /**
   Focus label of the row's typed field, which Tab lands on because Tab onto a number starts typing.
   */
  const field = `text-size-${index}-field`;
  /**
   Focus label before the walk.
   */
  const start = (await session.last()).focus;
  if (start !== number) {
    if (start !== field)
      await tabTo({
        session,
        label: field,
        limit: PAGE_TAB_LIMIT,
      },);
    await press({
      session,
      act: tapKey('escape',),
      until: focusIs(number,),
      what: `the number of row ${index} after Escape`,
    },);
  }
}

/**
 Starts typing on the focused number, types text, and applies it with Enter.

 @param session - the running launch

 @param index - row index from 0 to 3

 @param text - the digits to type

 @param wanted - the four sizes after Enter

 @returns the state with the typed size applied

 @throws CheckFailureError when the field does not open or the sizes do not arrive

 @example
 ```ts
 await typeSize({ session, index: 3, text: '18', wanted: sizes, },);
 ```
 */
export async function typeSize(
  {
    session,
    index,
    text,
    wanted,
  }: {
    readonly index: number;
    readonly session: Session;
    readonly text: string;
    readonly wanted: Sizes;
  },
): Promise<UiState> {
  /**
   Focus label of the row's typed field.
   */
  const fieldLabel = `text-size-${index}-field`;
  await press({
    session,
    act: tapKey('enter',),
    until: focusIs(fieldLabel,),
    what: `the typed field of row ${index}`,
  },);
  await session.type(text,);
  /**
   State with the typed number applied.
   */
  const applied = await press({
    session,
    act: tapKey('enter',),
    until: sizesAre(wanted,),
    what: `typing ${text} into row ${index}`,
  },);
  await session.waitState({
    predicate: focusIs(`text-size-${index}-number`,),
    after: applied.seq,
    what: `focus back on the number of row ${index}`,
  },);
  return applied;
}

/**
 Tabs to the Reset text sizes row and presses Enter on it.

 @param session - the running launch

 @param wanted - the four sizes Reset must give

 @returns the state with the default sizes after Enter

 @throws CheckFailureError when Tab never reaches Reset or Enter does not restore the sizes

 @example
 ```ts
 await resetWithRow({ session, wanted: DEFAULT_SIZES, },);
 ```
 */
export async function resetWithRow(
  {
    session,
    wanted,
  }: {
    readonly session: Session;
    readonly wanted: Sizes;
  },
): Promise<UiState> {
  await tabTo({
    session,
    label: 'reset-text-sizes',
    limit: PAGE_TAB_LIMIT,
  },);
  return await press({
    session,
    act: tapKey('enter',),
    until: sizesAre(wanted,),
    what: 'Enter on the Reset text sizes row',
  },);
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
