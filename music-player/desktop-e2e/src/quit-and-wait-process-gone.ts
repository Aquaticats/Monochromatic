/**
 Quits the app with Ctrl+Q and waits until its process is gone, so that the shutdown has saved what it saves.
 
 @example
 ```ts
 import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
 
 await quitAndWaitProcessGone(session,);
 ```
 
 @packageDocumentation
 */

import { expect, } from './errors.ts';
import { pathExists, } from './files.ts';
import { pollUntil, } from './poll.ts';
import type { Session, } from './session.ts';

/**
 How many times the app process is looked for after Ctrl+Q.
 */
const EXIT_LOOKS = 40;

/**
 Pause between two looks for the app process.
 */
const EXIT_LOOK_PAUSE_MS = 200;

/**
 Quits the app with Ctrl+Q and waits until its process is gone.
 
 @param session - the running launch
 
 @returns the process id that ended
 
 @throws CheckFailureError when the process is not found or is still running after Ctrl+Q
 
 @example
 ```ts
 await quitAndWaitProcessGone(session,);
 ```
 */
export async function quitAndWaitProcessGone(session: Session,): Promise<string> {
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
  return pid;
}
