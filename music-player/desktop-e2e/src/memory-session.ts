/**
 The memory session: the Memory for track levels page of the desktop player in light and dark, in the wide and the
 narrow window. Each launch opens Settings, walks to the Memory row, opens its page, checks the Automatic start, types
 a number and steps it with Right and Left, and takes screenshots of the row, the page focused and the page being typed.

 @example
 ```ts
 import { runMemorySession, } from './memory-session.ts';

 await runMemorySession(context,);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  focusIs,
  tapKey,
} from './actions.ts';
import {
  type RunContext,
  startContextSession,
} from './context.ts';
import { expect, } from './errors.ts';
import {
  NARROW_WINDOW,
  WIDE_WINDOW,
} from './layout.ts';
import {
  checkMemoryPageSwitching,
} from './memory-session-page-switching.ts';
import {
  press,
} from './press.ts';
import { pollUntilDeadline, } from './poll.ts';
import { moveToSettingsRow, } from './settings-row.ts';
import { SESSION_READY_MS, } from './timing.ts';
import {
  NO_INDEX,
  type UiState,
} from './ui-state.ts';

/**
 Time given to the keyboard position to move between Settings rows without a state line, in milliseconds.
 */
const MOVE_SETTLE_MS = 250;

/**
 Pause between two looks at which window has the keyboard, in milliseconds.
 */
const KEYBOARD_POLL_MS = 40;

/**
 Whole MB typed in the memory field by the session.
 */
const TYPED_MB = 128;

/**
 Whole MB the Right step reaches from the typed size.
 */
const STEPPED_UP_MB = TYPED_MB * 2;

/**
 One launch of the memory session: its label, color scheme and window size.
 */
type MemoryCase = {
  readonly label: string;
  readonly narrow: boolean;
  readonly scheme: 'dark' | 'light';
};

/**
 The four launches the memory session runs.
 */
const CASES: readonly MemoryCase[] = [
  {
    label: 'memory-dark-wide',
    narrow: false,
    scheme: 'dark',
  },
  {
    label: 'memory-light-wide',
    narrow: false,
    scheme: 'light',
  },
  {
    label: 'memory-dark-narrow',
    narrow: true,
    scheme: 'dark',
  },
  {
    label: 'memory-light-narrow',
    narrow: true,
    scheme: 'light',
  },
];

/**
 Condition: a folder is shown, so the player page is up.

 @param state - a state of the app

 @returns whether a folder shows
 */
function hasFolder(state: UiState,): boolean {
  return state.folder !== '';
}

/**
 Condition: Settings is open.

 @param state - a state of the app

 @returns whether the Settings page shows
 */
function isSettingsPage(state: UiState,): boolean {
  return state.route === 'Settings';
}

/**
 Condition: the Memory page is open with its number focused.

 @param state - a state of the app

 @returns whether the Memory page is open and focused on its number
 */
function memoryPageOnNumber(state: UiState,): boolean {
  return (state.route === 'Memory') && (state.focus === 'memory-number');
}

/**
 Builds a condition that a given memory limit is in force.

 @param megabytes - the chosen whole MB

 @returns the condition
 */
function limitIs(megabytes: number,): (state: UiState,) => boolean {
  return function matches(state: UiState,): boolean {
    return state.memory_limit_mb === megabytes;
  };
}

/**
 Runs one memory launch: Settings, the Memory row, its page, typing and stepping, with screenshots.

 @param context - the run's context

 @param testCase - the launch's label, scheme and window size

 @throws CheckFailureError when a launch or check fails

 @example
 ```ts
 await runCase({
   context,
   testCase,
 },);
 ```
 */
async function runCase({
  context,
  testCase,
}: {
  readonly context: RunContext;
  readonly testCase: MemoryCase;
},): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;
  /**
   The running session; leaving stops it.
   */
  await using session = await startContextSession({
    context,
    options: {
      ...testCase.narrow ? NARROW_WINDOW : WIDE_WINDOW,
      scheme: testCase.scheme,
      accent: '3B82F6',
      library: context.library,
      label: testCase.label,
    },
  },);
  await session.waitState({
    predicate: hasFolder,
    what: 'the player page',
    timeoutMs: SESSION_READY_MS,
  },);
  /**
   Whether the player window got the keyboard. The page's first state line comes before the compositor hands the window
   the keyboard, so a shortcut sent in between reaches nobody.
   */
  const hasKeyboard = await pollUntilDeadline({
    timeoutMs: SESSION_READY_MS,
    intervalMs: KEYBOARD_POLL_MS,
    check: async function windowHasKeyboard(): Promise<boolean> {
      return (await session.send('windows',)).includes('focused=true',);
    },
  },);
  expect({
    condition: hasKeyboard,
    message: `the player window of ${testCase.label} never got the keyboard`,
  },);
  recorder.setGroup('memory',);
  await recorder.check({
    id: `memory/${testCase.label}/opens-typed-and-stepped`,
    title: `${testCase.label}: the Memory row opens its page on the number with Automatic in force; typing 128 MB applies it and Right and Left step to 256 and back to 128`,
    body: async function memoryPage(): Promise<string> {
      /**
       The state after the player page is up.
       */
      const start = await session.last();
      expect({
        condition: start.memory_limit_mb === NO_INDEX,
        message: `a fresh configuration has memory limit ${start.memory_limit_mb}, not Automatic`,
      },);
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
      await moveToSettingsRow({
        session,
        row: 'memory',
      },);
      await session.shot('row-focused',);
      await press({
        session,
        act: tapKey('enter',),
        until: memoryPageOnNumber,
        what: 'the Memory page on its number',
      },);
      await wait(MOVE_SETTLE_MS,);
      await session.shot('page-focused',);
      await press({
        session,
        act: tapKey('enter',),
        until: focusIs('memory-field',),
        what: 'the memory number field',
      },);
      await session.type(String(TYPED_MB,),);
      await wait(MOVE_SETTLE_MS,);
      await session.shot('page-typing',);
      /**
       State with the typed limit in force; the number gets the keyboard back in a state after it.
       */
      const applied = await press({
        session,
        act: tapKey('enter',),
        until: limitIs(TYPED_MB,),
        what: `typing ${TYPED_MB} MB`,
      },);
      await session.waitState({
        predicate: focusIs('memory-number',),
        after: applied.seq,
        what: 'focus back on the memory number',
      },);
      await press({
        session,
        act: tapKey('right',),
        until: limitIs(STEPPED_UP_MB,),
        what: `Right stepping ${TYPED_MB} MB to ${STEPPED_UP_MB} MB`,
      },);
      await press({
        session,
        act: tapKey('left',),
        until: limitIs(TYPED_MB,),
        what: `Left stepping ${STEPPED_UP_MB} MB back to ${TYPED_MB} MB`,
      },);
      return `memory limit ${(await session.last()).memory_limit_mb} MB after typing 128 and stepping Right and Left`;
    },
  },);
  if (!testCase.narrow) {
    await checkMemoryPageSwitching({
      context,
      label: testCase.label,
      session,
    },);
  }
}

/**
 Runs the memory session across light and dark, wide and narrow.

 @param context - the run's context

 @throws CheckFailureError when a launch or check fails

 @example
 ```ts
 await runMemorySession(context,);
 ```
 */
export async function runMemorySession(context: RunContext,): Promise<void> {
  for (const testCase of CASES)
    // oxlint-disable-next-line eslint/no-await-in-loop -- each launch needs the nested compositor and the private sink to itself
    await runCase({
      context,
      testCase,
    },);
}
