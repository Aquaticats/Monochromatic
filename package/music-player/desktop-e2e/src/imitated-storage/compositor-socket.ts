/**
 Talking to the nested compositor over its control socket, inside the guest.

 @packageDocumentation
 */

import { once, } from 'node:events';
import { connect, } from 'node:net';
import { setTimeout as pause, } from 'node:timers/promises';

/**
 Control socket of the compositor.
 */
export const SOCKET = '/run/mp/c.sock';

/**
 How long a quit may take before the run gives up on it.
 */
export const QUIT_BOUND_MS = 120_000;

/**
 How often the compositor is asked whether a window is left.
 */
const WINDOW_POLL_MS = 20;

/**
 Sends one line to the compositor and gives its answer.

 @param command - the line

 @returns what the compositor answered
 */
async function askCompositor(command: string,): Promise<string> {
  /**
   One connection for one command.
   */
  const socket = connect(SOCKET,);
  // The compositor may drop the connection after it has answered; that changes nothing.
  socket.once(
    'error',
    function dropped(error: unknown,): void {
      process.stderr
        .write(`the compositor's connection failed: ${String(error,)}\n`,);
    },
  );
  /**
   The first piece of the answer, or the connection's error.
   */
  const answered = once(
    socket,
    'data',
  );
  socket.write(`${command}\n`,);
  /**
   The answer's bytes.
   */
  const answer: unknown[] = await answered;
  socket.end();
  return String(answer[0],);
}

/**
 Sends one line to the compositor.

 @param command - the line

 @example
 ```ts
 await sendLine('key tab tap',);
 ```
 */
export async function sendLine(command: string,): Promise<void> {
  await askCompositor(command,);
}

/**
 Waits until no window is on the screen any more. A process that a silent drive holds can outlive its window.

 @param from - moment the wait is counted from

 @returns the time since that moment in milliseconds, or -1 when a window stayed

 @example
 ```ts
 await msUntilNoWindow(Date.now(),);
 ```
 */
export async function msUntilNoWindow(from: number,): Promise<number> {
  while ((Date.now() - from) < QUIT_BOUND_MS) {
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- polling the compositor
      if (!(await askCompositor('windows',)).includes('index=',))
        return Date.now() - from;
    }
    catch (error: unknown) {
      // The compositor leaves with the app; the guest has no logger package.
      process.stderr
        .write(`the compositor left with its last window: ${String(error,)}\n`,);
      return Date.now() - from;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling the compositor
    await pause(WINDOW_POLL_MS,);
  }
  return -1;
}
