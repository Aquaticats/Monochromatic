/**
 Opening and sizing Windows Terminal in the guest before recording starts.
 */

import {
  typeKeyOf,
} from './keys.ts';
import type {
  RecordingEnvironment,
} from './recording-types.ts';
import {
  abortError,
  isAborted,
  pause,
  waitForCommandAnswer,
} from './steps.ts';

/**
 Milliseconds the preparation waits after opening the Run dialog.
 */
const RUN_DIALOG_PAUSE_MS = 1_200;

/**
 Milliseconds the preparation waits for Windows Terminal to paint its prompt.
 */
const TERMINAL_SETTLE_PAUSE_MS = 1_500;

/**
 Milliseconds after one window action before the next.
 */
const WINDOW_ACTION_PAUSE_MS = 400;

/**
 Milliseconds after one font-zoom key press.
 */
const ZOOM_PAUSE_MS = 250;

/**
 Milliseconds after the clear command before capturing starts.
 */
const CLEAR_PAUSE_MS = 800;

/**
 Number of Ctrl+= presses that enlarge the terminal font to a readable size.
 */
const TERMINAL_ZOOM_PRESSES = 4;

/**
 Sends a key sequence in order.

 @param environment - guest operations

 @param guestName - guest receiving keys

 @param qemuKeys - QEMU key names in order

 @param signal - abort signal
 */
async function sendQemuKeys({
  environment,
  guestName,
  qemuKeys,
  signal,
}: {
  readonly environment: RecordingEnvironment;
  readonly guestName: string;
  readonly qemuKeys: readonly string[];
  readonly signal?: AbortSignal;
},): Promise<void> {
  for (const qemuKey of qemuKeys) {
    if (isAborted(signal))
      abortError();
    // oxlint-disable-next-line no-await-in-loop -- setup keys run in order.
    await environment.sendKey({
      name: guestName,
      qemuKey,
    },);
  }
}

/**
 Opens Windows Terminal, maximizes it, enlarges its font, changes to the root
 folder and clears the screen before recording starts.

 @param environment - guest operations

 @param guestName - guest being prepared

 @param signal - abort signal

 @example
 ```ts
 await prepareTerminal({ environment, guestName: 'readme-win-rec-1' });
 ```
 */
export async function prepareTerminal({
  environment,
  guestName,
  signal,
}: {
  readonly environment: RecordingEnvironment;
  readonly guestName: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  await sendQemuKeys({
    environment,
    guestName,
    qemuKeys: ['meta_l-r',],
    ...signal === undefined ? {} : { signal, },
  },);
  await pause({
    environment,
    ms: RUN_DIALOG_PAUSE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  await sendQemuKeys({
    environment,
    guestName,
    qemuKeys: [
      'w',
      't',
      'ret',
    ],
    ...signal === undefined ? {} : { signal, },
  },);
  await waitForCommandAnswer({
    command: 'if (Get-Process WindowsTerminal -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }',
    environment,
    guestName,
    timeoutMs: 60_000,
    ...signal === undefined ? {} : { signal, },
  },);
  await pause({
    environment,
    ms: TERMINAL_SETTLE_PAUSE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  await sendQemuKeys({
    environment,
    guestName,
    qemuKeys: ['meta_l-up',],
    ...signal === undefined ? {} : { signal, },
  },);
  await pause({
    environment,
    ms: WINDOW_ACTION_PAUSE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  for (let step = 0; step < TERMINAL_ZOOM_PRESSES; step += 1) {
    // oxlint-disable-next-line no-await-in-loop -- each zoom key press changes the font once.
    await sendQemuKeys({
      environment,
      guestName,
      qemuKeys: ['ctrl-equal',],
      ...signal === undefined ? {} : { signal, },
    },);
    // oxlint-disable-next-line no-await-in-loop -- each zoom key press gets time to repaint.
    await pause({
      environment,
      ms: ZOOM_PAUSE_MS,
      ...signal === undefined ? {} : { signal, },
    },);
  }
  await sendQemuKeys({
    environment,
    guestName,
    qemuKeys: [
      ...Array.from('cd C:\\',)
        .map(function key(character,): string {
          return typeKeyOf(character,);
        },),
      'ret',
    ],
    ...signal === undefined ? {} : { signal, },
  },);
  await pause({
    environment,
    ms: WINDOW_ACTION_PAUSE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  await sendQemuKeys({
    environment,
    guestName,
    qemuKeys: [
      ...Array.from('cls',)
        .map(function key(character,): string {
          return typeKeyOf(character,);
        },),
      'ret',
    ],
    ...signal === undefined ? {} : { signal, },
  },);
  await pause({
    environment,
    ms: CLEAR_PAUSE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
}
