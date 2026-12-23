/**
 Page switching beside an open page in the wide memory session: from the Text size page the Settings list opens
 Memory, then Licenses, and returns to Text size.

 @example
 ```ts
 await checkMemoryPageSwitching({ context, label: 'memory-dark-wide', session, },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  tapKey,
} from './actions.ts';
import type {
  RunContext,
} from './context.ts';
import {
  expect,
} from './errors.ts';
import {
  numbersBelow,
} from './numbers-below.ts';
import {
  press,
} from './press.ts';
import type {
  Session,
} from './session.ts';
import type {
  UiState,
} from './ui-state.ts';

/**
 How long the Settings list is given to move its ring between rows without writing a state line, in milliseconds.
 */
const LIST_MOVE_SETTLE_MS = 250;

/**
 How many Shift+Tab presses may be needed to move the keyboard from a page back to the Settings list.
 */
const LIST_FOCUS_ATTEMPTS = 8;

/**
 Condition: the Text size page shows with its first number focused.

 @param state - a state of the app

 @returns whether the page is open on row zero's number
 */
function textSizePageOnFirstNumber(state: UiState,): boolean {
  return (state.route === 'TextSize') && (state.focus === 'text-size-0-number');
}

/**
 Condition: the Memory page shows with its number focused.

 @param state - a state of the app

 @returns whether the page is open on its number
 */
function memoryPageOnNumber(state: UiState,): boolean {
  return (state.route === 'Memory') && (state.focus === 'memory-number');
}

/**
 Condition: the Licenses page shows with its notice list focused.

 @param state - a state of the app

 @returns whether the page is open on its text
 */
function licensesPageOnText(state: UiState,): boolean {
  return (state.route === 'Licenses') && (state.focus === 'licenses-text');
}

/**
 Moves the keyboard from the open page back to the Settings list with Shift+Tab.

 @param session - the running launch

 @throws CheckFailureError when Shift+Tab never reaches the Settings list
 */
async function focusSettingsList(session: Session,): Promise<void> {
  for (const _attempt of numbersBelow(LIST_FOCUS_ATTEMPTS,)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look at the focus decides whether the next Shift+Tab is sent
    if ((await session.last()).focus === 'settings-list')
      return;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each Shift+Tab needs its focus line before the next look
    await session.chord({
      mods: ['shift',],
      key: 'tab',
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the focus line of one Shift+Tab arrives before the check
    await wait(LIST_MOVE_SETTLE_MS,);
  }
  expect({
    condition: false,
    message: `Shift+Tab never reached the Settings list; focus is "${(await session.last()).focus}"`,
  },);
}

/**
 Taps one Settings list row key and gives the ring time to move, which writes no state line.

 @param key - key name, such as `down` or `up`

 @param session - the running launch
 */
async function moveListRow(
  {
    key,
    session,
  }: {
    readonly key: string;
    readonly session: Session;
  },
): Promise<void> {
  await session.tap(key,);
  await wait(LIST_MOVE_SETTLE_MS,);
}

/**
 Records the wide memory check that switches pages from the Settings list.

 @param context - the run's context

 @param label - the launch's label

 @param session - the running launch, on the Memory page

 @throws CheckFailureError when a page does not open

 @example
 ```ts
 await checkMemoryPageSwitching({ context, label: 'memory-dark-wide', session, },);
 ```
 */
export async function checkMemoryPageSwitching(
  {
    context,
    label,
    session,
  }: {
    readonly context: RunContext;
    readonly label: string;
    readonly session: Session;
  },
): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;
  await recorder.check({
    id: `memory/${label}/switches-pages-and-back`,
    title: `${label}: from the Text size page the wide Settings rows open Memory, then Licenses, and come back to Text size`,
    body: async function switchesPages(): Promise<string> {
      await focusSettingsList(session,);
      await moveListRow({
        key: 'end',
        session,
      },);
      await moveListRow({
        key: 'up',
        session,
      },);
      await moveListRow({
        key: 'up',
        session,
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: textSizePageOnFirstNumber,
        what: 'the Text size page from the wide Settings list',
      },);
      await wait(LIST_MOVE_SETTLE_MS,);

      await focusSettingsList(session,);
      await moveListRow({
        key: 'down',
        session,
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: memoryPageOnNumber,
        what: 'the Memory page from the Text size page',
      },);
      await wait(LIST_MOVE_SETTLE_MS,);

      await focusSettingsList(session,);
      await moveListRow({
        key: 'down',
        session,
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: licensesPageOnText,
        what: 'the Licenses page from the Memory page',
      },);
      await wait(LIST_MOVE_SETTLE_MS,);

      await focusSettingsList(session,);
      await moveListRow({
        key: 'up',
        session,
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: memoryPageOnNumber,
        what: 'the Memory page back from Licenses',
      },);
      await wait(LIST_MOVE_SETTLE_MS,);

      await focusSettingsList(session,);
      await moveListRow({
        key: 'up',
        session,
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: textSizePageOnFirstNumber,
        what: 'the Text size page back from Memory',
      },);
      return 'opened Text size, then Memory, then Licenses, and came back to Text size';
    },
  },);
}
