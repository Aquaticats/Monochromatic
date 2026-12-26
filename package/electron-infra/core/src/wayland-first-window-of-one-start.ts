/**
 One start of an app, timed: how long until the nested compositor lists a window of it, after which the app and
 everything it started is ended.

 The app starts as a further client of a compositor that already runs, so the compositor's own start is in no time, and
 it starts only when the compositor lists no window of an earlier turn.

 @example
 ```ts
 await millisecondsToFirstWindow({ electron, args, env, socketPath, logPath, });
 ```

 @module
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  open,
  readFile,
} from 'node:fs/promises';
import { setTimeout as wait, } from 'node:timers/promises';

import { windowReadyDeadlineMs, } from './wayland-constants.js';
import {
  listsAWindow,
  sendControlCommand,
} from './wayland-control.js';

/**
 How long the compositor's list is left alone between two looks while an app is timed, in milliseconds.
 */
const LOOK_EVERY_WHILE_TIMING_MS = 2;

//region One turn

/**
 Asks the compositor which windows it lists.

 @param socketPath - compositor control socket

 @returns its answer

 @example
 ```ts
 await windowsReply('/tmp/nws.sock');
 ```
 */
async function windowsReply(socketPath: string,): Promise<string> {
  return await sendControlCommand({
    command: 'windows',
    socketPath,
  },);
}

/**
 Waits until the compositor lists no window.

 @param socketPath - compositor control socket

 @throws Error when a window is still listed at the deadline

 @example
 ```ts
 await waitForNoWindow('/tmp/nws.sock');
 ```
 */
export async function waitForNoWindow(socketPath: string,): Promise<void> {
  /**
   When waiting must fail.
   */
  const deadline = performance.now() + windowReadyDeadlineMs;
  /* oxlint-disable eslint/no-await-in-loop -- each look waits for the compositor's answer and pauses before the next. */
  while (listsAWindow({ reply: await windowsReply(socketPath,), },)) {
    if (performance.now() > deadline)
      throw new Error('A window of an earlier turn was still listed.',);
    await wait(LOOK_EVERY_WHILE_TIMING_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Ends an app and everything it started, and waits for its end.

 @param child - the app's main process, the leader of its process group

 @example
 ```ts
 await endProcessGroup(child);
 ```
 */
async function endProcessGroup(child: ChildProcess,): Promise<void> {
  if (child.pid === undefined) return;
  /**
   The main process's end, awaited even when the group is already gone.
   */
  const ended = (child.exitCode === null) && (child.signalCode === null)
    ? once(
      child,
      'exit',
    )
    : Promise.resolve([],);
  try {
    process.kill(
      -child.pid,
      'SIGKILL',
    );
  }
  catch (error) {
    /**
     Whether every process of the group has already ended, which `ESRCH` says.
     */
    const gone = Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ESRCH');
    if (!gone) throw error;
  }
  await ended;
}

/**
 Starts an app as the leader of a process group of its own, which is ended with the scope that holds it.

 @param electron - Electron's program

 @param args - Electron's arguments

 @param env - its whole environment

 @param output - open file its output is added to

 @returns the app's main process

 @example
 ```ts
 await using running = startedElectronProcess({ electron, args, env, output: log.fd, });
 ```
 */
export function startedElectronProcess(
  {
    electron,
    args,
    env,
    output,
  }: {
    readonly electron: string;
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
    readonly output: number;
  },
): AsyncDisposable & { readonly child: ChildProcess; } {
  /**
   The app's main process.
   */
  const child = spawn(
    electron,
    [...args,],
    {
      env,
      detached: true,
      stdio: [
        'ignore',
        output,
        output,
      ],
    },
  );
  return {
    child,
    [Symbol.asyncDispose]: async function end(): Promise<void> {
      await endProcessGroup(child,);
    },
  };
}

/**
 Reads a file as text.

 @param path - the file

 @returns its text

 @example
 ```ts
 await textOf('/tmp/timed-apps.log');
 ```
 */
export async function textOf(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Starts Electron with the arguments, answers how long the compositor took to list a window of it, and ends it.

 @param electron - Electron's program

 @param args - Electron's arguments

 @param env - its whole environment

 @param socketPath - compositor control socket

 @param logPath - file its output is added to

 @returns milliseconds from the start to the listed window

 @throws Error when the app ends or the deadline passes before a window is listed

 @example
 ```ts
 await millisecondsToFirstWindow({ args, env, socketPath, logPath, });
 ```
 */
export async function millisecondsToFirstWindow(
  {
    electron,
    args,
    env,
    socketPath,
    logPath,
  }: {
    readonly electron: string;
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
    readonly socketPath: string;
    readonly logPath: string;
  },
): Promise<number> {
  await waitForNoWindow(socketPath,);
  /**
   The file every turn's output is added to.
   */
  await using log = await open(
    logPath,
    'a',
  );
  /**
   When the app was started.
   */
  const started = performance.now();
  /**
   The app, ended when this turn is over.
   */
  await using running = startedElectronProcess({
    electron,
    args,
    env,
    output: log.fd,
  },);
  /**
   Its main process.
   */
  const { child, } = running;
  /* oxlint-disable eslint/no-await-in-loop -- each look waits for the compositor's answer and pauses before the next. */
  while (!listsAWindow({ reply: await windowsReply(socketPath,), },)) {
    if ((child.exitCode !== null) || (child.signalCode !== null))
      throw new Error(`The app ended before it opened a window:\n${await textOf(logPath,)}`,);
    if ((performance.now() - started) > windowReadyDeadlineMs)
      throw new Error(`No window within ${String(windowReadyDeadlineMs,)}ms:\n${await textOf(logPath,)}`,);
    await wait(LOOK_EVERY_WHILE_TIMING_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return performance.now() - started;
}

//endregion One turn
