/**
 Opening the terminal, and making sure that typed keys reach the shell in it before filming starts.

 A desktop that has just appeared swallows keys, so the terminal may not open.
 Windows can also open it behind another window, or without the keyboard.
 Every key of the scenario is lost then, and the video would show an idle prompt.
 */

import { RecordingEnvironmentError, } from '@monochromatic-dev/terminal-recording-recorder/ts/errors.ts';

import {
  type RecordingEnvironment,
  LIMITS,
} from './host.ts';
import {
  A_KEY_ARRIVED,
  TERMINAL_IS_OPEN,
} from './terminal-settings.ts';

/**
 Key that closes an open menu or dialog, that the waiting shell takes,
 and that prints nothing where a shell shows its prompt already.
 */
const SILENT_KEY = 'esc';

/**
 What both steps need: guest operations, and a wait that ends with the recording.
 */
type GuestAndPause = {
  readonly environment: Pick<RecordingEnvironment, 'exec' | 'sendKey'>;
  readonly pause: (ms: number,) => Promise<void>;
};

/**
 Asks the guest a question until it says yes.

 @param environment - guest operations

 @param pause - wait between two questions

 @param question - PowerShell text that exits zero for yes

 @param times - questions asked at most

 @returns whether the guest said yes
 */
async function guestSaysYes({
  environment,
  pause,
  question,
  times,
}: GuestAndPause & {
  readonly question: string;
  readonly times: number;
},): Promise<boolean> {
  for (let asked = 0; asked < times; asked += 1) {
    // oxlint-disable-next-line no-await-in-loop -- each question follows the answer to the one before.
    if ((await environment.exec(question,)).exitCode === 0) {
      return true;
    }
    // oxlint-disable-next-line no-await-in-loop -- polling waits between questions.
    await pause(LIMITS.pollPauseMs,);
  }
  return false;
}

/**
 Opens Windows Terminal through the Run dialog, and sends the keys again when no terminal opens.

 @param environment - guest operations

 @param pause - wait between keys and questions

 @throws RecordingEnvironmentError when no terminal opens after the last try

 @internal
 */
export async function openTheTerminal({
  environment,
  pause,
}: GuestAndPause,): Promise<void> {
  for (let tried = 0; tried < LIMITS.triesToOpen; tried += 1) {
    // oxlint-disable-next-line no-await-in-loop -- a try starts after the one before has failed.
    await environment.sendKey(SILENT_KEY,);
    // oxlint-disable-next-line no-await-in-loop -- keys are pressed in order.
    await environment.sendKey('meta_l-r',);
    // oxlint-disable-next-line no-await-in-loop -- the dialog needs time to open.
    await pause(LIMITS.settlePauseMs,);
    for (const key of [
      'w',
      't',
      'ret',
    ]) {
      // oxlint-disable-next-line no-await-in-loop -- keys are pressed in order.
      await environment.sendKey(key,);
    }
    // oxlint-disable-next-line no-await-in-loop -- the next try is only for a terminal that did not open.
    if (await guestSaysYes({
      environment,
      pause,
      question: TERMINAL_IS_OPEN,
      times: LIMITS.openQuestions,
    },)) {
      return;
    }
  }
  throw new RecordingEnvironmentError(
    'Windows Terminal did not open in the guest, also when the keys for it were sent again. No video was written; record again.',
  );
}

/**
 Returns once a key has reached the shell in the terminal, and clicks into the terminal when none does.

 @param clickIntoTheTerminal - click that gives the window under the pointer the keyboard

 @param environment - guest operations

 @param pause - wait between two questions

 @throws RecordingEnvironmentError when no key arrives after the last click either

 @internal
 */
export async function makeSureKeysReachTheTerminal({
  clickIntoTheTerminal,
  environment,
  pause,
}: GuestAndPause & {
  readonly clickIntoTheTerminal: () => Promise<void>;
},): Promise<void> {
  /**
   Sends one key and asks whether it reached the shell.

   @returns whether the shell got a key
   */
  async function aKeyArrives(): Promise<boolean> {
    await environment.sendKey(SILENT_KEY,);
    return await guestSaysYes({
      environment,
      pause,
      question: A_KEY_ARRIVED,
      times: LIMITS.keyQuestions,
    },);
  }
  if (await aKeyArrives()) {
    return;
  }
  for (let clicked = 0; clicked < LIMITS.clicksForTheKeyboard; clicked += 1) {
    // oxlint-disable-next-line no-await-in-loop -- a click comes before the key it is for.
    await clickIntoTheTerminal();
    // oxlint-disable-next-line no-await-in-loop -- the next click is only for a key that did not arrive.
    if (await aKeyArrives()) {
      return;
    }
  }
  throw new RecordingEnvironmentError(
    'no key reached the terminal in the guest, also after a click into it, so the video would show nothing that is typed. Another window may hold the keyboard. No video was written; record again.',
  );
}
