/**
 Bounded cleanup of one headless compositor and viewer session the Slint side started.
 */

import type {
  ChildProcess,
} from 'node:child_process';
import {
  setTimeout as delay,
} from 'node:timers/promises';

/**
 How long a started session is given to end before it is killed outright, in milliseconds.
 */
const SESSION_STOP_LIMIT_MS = 2_000;

/**
 Stops a session and everything its group started, bounded.

 @param session - the compositor process started for one drawing

 @param exited - promise that settles when it exits

 @example
 ```ts
 await stopSession({ session, exited });
 ```
 */
export async function stopSession({
  session,
  exited,
}: {
  readonly session: ChildProcess;
  readonly exited: Promise<unknown>;
},): Promise<void> {
  if ((session.exitCode === null) && (session.signalCode === null)) {
    try {
      if (session.pid !== undefined) process.kill(
        -session.pid,
        'SIGKILL',
      );
    } catch (error) {
      try {
        session.kill('SIGKILL',);
      } catch (secondError) {
        // Already gone; the process ended before this stop reached it.
      }
    }
    await Promise.race([
      exited,
      delay(SESSION_STOP_LIMIT_MS,),
    ],);
  }
}
