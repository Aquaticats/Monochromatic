/**
 Bounded cleanup of one headless compositor and viewer session the Slint side started.
 */

import type {
  ChildProcess,
} from 'node:child_process';
import {
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

/**
 Characters of a random socket name, enough to tell concurrent drawings in one work folder apart.
 */
const SOCKET_NAME_CHARACTERS = 8;

/**
 Makes a control socket path short enough for the Unix socket path limit.

 @param workDir - bench work folder holding the short socket folder

 @returns the socket path, in a folder shared by all drawings of one run

 @example
 ```ts
 await controlSocketPathOf('/work/out');
 ```
 */
export async function controlSocketPathOf(workDir: string,): Promise<string> {
  /**
   One-letter folder keeping the socket path inside the Unix limit.
   */
  const socketDir = join(
    workDir,
    's',
  );
  await mkdir(
    socketDir,
    { recursive: true, },
  );
  /**
   The path's unique file name.
   */
  const name = `${randomUUID()
    .slice(
      0,
      SOCKET_NAME_CHARACTERS,
    )}.sock`;
  return join(
    socketDir,
    name,
  );
}

/**
 Arguments handed to `slint-viewer` for one drawing.

 @param component - exported component to view

 @param dataPath - JSON data file with the bench properties

 @param slintFile - Slint source to load

 @param edition - language edition, or undefined for the viewer's default

 @returns the viewer's argument list

 @example
 ```ts
 viewerArguments({ component: 'Right', dataPath: '/work/data.json', slintFile: '/x/right.slint' });
 ```
 */
export function viewerArguments({
  component,
  dataPath,
  slintFile,
  edition,
}: {
  readonly component: string;
  readonly dataPath: string;
  readonly slintFile: string;
  readonly edition?: string;
},): string[] {
  return [
    ...(edition === undefined ? [] : [
      '--edition',
      edition,
    ]),
    '--component',
    component,
    '--load-data',
    dataPath,
    slintFile,
  ];
}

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
