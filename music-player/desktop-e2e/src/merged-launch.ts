/**
 One launch of the merged session.

 @example
 ```ts
 import { launchMerged, } from './merged-launch.ts';
 ```

 @packageDocumentation
 */

import {
  type RunContext,
  startContextSession,
} from './context.ts';
import { expect, } from './errors.ts';
import {
  NARROW_WINDOW,
  WIDE_WINDOW,
} from './layout.ts';
import { pollUntilDeadline, } from './poll.ts';
import type { Session, } from './session.ts';
import { SESSION_READY_MS, } from './timing.ts';
import type { UiState, } from './ui-state.ts';

/**
 Pause between two looks at the screen or the log.
 */
const LOOK_PAUSE_MS = 500;

/**
 Condition: a folder is shown, so the player page is up.

 @param state - a state of the app

 @returns whether a folder shows
 */
function hasFolder(state: UiState,): boolean {
  return state.folder !== '';
}

/**
 Starts a launch and waits for the player page and the keyboard.

 @param context - the run's context

 @param label - names the session and its scratch configuration

 @param library - folder the player opens

 @param narrow - whether the window is the narrow one

 @returns the running session

 @throws CheckFailureError when the launch never shows the player page or gets the keyboard

 @example
 ```ts
 await using session = await launchMerged({ context, label: 'merged', library: context.library, narrow: false, },);
 ```
 */
export async function launchMerged(
  {
    context,
    label,
    library,
    narrow,
  }: {
    readonly context: RunContext;
    readonly label: string;
    readonly library: string;
    readonly narrow: boolean;
  },
): Promise<Session> {
  /**
   The running launch.
   */
  const session = await startContextSession({
    context,
    options: {
      ...narrow ? NARROW_WINDOW : WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library,
      label,
    },
  },);
  await session.waitState({
    predicate: hasFolder,
    what: `the player page of ${label}`,
    timeoutMs: SESSION_READY_MS,
  },);
  /**
   Whether the player window got the keyboard.
   */
  const hasKeyboard = await pollUntilDeadline({
    timeoutMs: SESSION_READY_MS,
    intervalMs: LOOK_PAUSE_MS,
    check: async function windowHasKeyboard(): Promise<boolean> {
      return (await session.send('windows',)).includes('focused=true',);
    },
  },);
  expect({
    condition: hasKeyboard,
    message: `the player window of ${label} never got the keyboard`,
  },);
  await session.findAppPid();
  return session;
}
