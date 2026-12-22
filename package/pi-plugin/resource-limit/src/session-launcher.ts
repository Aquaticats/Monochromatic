#!/usr/bin/env node
/**
 Run top-level Pi in its own user slice. A nested Pi is already in a
 validated scope and invokes the installed Pi peer exactly once.
 */

import { constants, } from 'node:os';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  FIRST_ARGUMENT,
  LAUNCHER,
  MONITOR,
} from './artifacts.ts';
import { invokePi, } from './host-cli.ts';

import {
  fallbackNotice,
  terminalWarning,
} from './diagnostic.ts';
import {
  type Execution,
  runInScope,
} from './scope-controller.ts';
import {
  inheritedSession,
  NONCE_VARIABLE,
  type Session,
  SESSION_VARIABLE,
} from './session-owner.ts';
import {
  beginSession,
  endSession,
} from './session-slice.ts';

export { piIdentity, } from './host-cli.ts';

//region Pi CLI

/**
 Only the monitor's immediate child receives this flag. It is consumed
 before the CLI can start a command or another Pi.
 */
const ENTERING = 'MONOCHROMATIC_PI_ENTERING_SESSION';

/**
 Nested execution is established by the process, marker and cgroup together.
 A failed inner verification must never start another outer launcher.

 @returns whether to enter the host directly in the current process
 */
async function alreadyInside(): Promise<boolean> {
  /**
   This marker exists only across the outer to inner transition.
   */
  const entering = process.env[ENTERING];
  Reflect.deleteProperty(
    process.env,
    ENTERING,
  );
  if ((entering === undefined) && (process.env[SESSION_VARIABLE] === undefined)) return false;
  try {
    await inheritedSession();
    return true;
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'session',
      parent: false,
      error,
    },),);
    Reflect.deleteProperty(
      process.env,
      SESSION_VARIABLE,
    );
    Reflect.deleteProperty(
      process.env,
      NONCE_VARIABLE,
    );
    return entering !== undefined;
  }
}

//endregion Pi CLI

//region Outer session

/**
 Release the runtime properties after Pi and its extensions finish.

 @param session - validated identity for this outer launcher
 */
async function releaseSession(session: Session,): Promise<void> {
  try {
    await endSession(session,);
  } catch (error) {
    terminalWarning(`Pi exited but cleanup of ${session.group} failed (${String(error,)}). A later launch will check the private marker.`,);
  }
}

/**
 Run the child interpreter with original terminal handles and argv.

 @param session - owned parent of the Pi process and all of its tool scopes

 @param signal - stop this session if its outer launcher is interrupted

 @returns status to preserve after session cleanup
 */
async function supervised({
  session,
  signal,
}: {
  readonly session: Session;
  readonly signal: AbortSignal;
},): Promise<Execution> {
  /**
   Normal shutdown and startup errors both retire this slice.
   */
  await using owner = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseSession(session,);
    },
  };
  return await runInScope({
    session,
    signal,
    profile: 'session',
    monitor: MONITOR,
    executable: process.execPath,
    args: [
      LAUNCHER,
      ...process.argv
        .slice(FIRST_ARGUMENT,),
    ],
    cwd: process.cwd(),
    env: {
      ...process.env,
      [ENTERING]: session.nonce,
    },
  },);
}

/**
 Keep the outer process alive long enough to stop its own slice on interruption.
 A stop during setup must never be mistaken for permission to run Pi directly.

 @returns original exit status or the shell status of the received signal

 @throws Error when setup fails before a shutdown or acknowledgement
 */
async function runOwnedSession(): Promise<Execution> {
  /**
   These signals end an ordinary CLI or request orderly shutdown of a Pi RPC host.
   Interactive Ctrl+C in raw mode remains input to the terminal application.
   */
  const signals = [
    'SIGTERM',
    'SIGHUP',
    'SIGINT',
  ] as const;
  /**
   A shell reports a terminating signal as its number plus 128.
   */
  const SIGNAL_EXIT_OFFSET = 128;
  /**
   A single cancellation reaches both setup and the running monitor.
   */
  const stop = new AbortController();
  /**
   Remember the first request even if the monitor reports another status during cleanup.
   */
  const state: { interrupted?: Execution; } = {};

  /**
   Cancel only the launch owned by this invocation.

   @param received - signal delivered to the outer launcher
   */
  function interrupt(received: NodeJS.Signals,): void {
    if (stop.signal
      .aborted) return;
    state.interrupted = {
      exitCode: SIGNAL_EXIT_OFFSET + constants.signals[received],
      signal: received,
      diagnostic: '',
    };
    stop.abort();
  }

  /**
   Restore Pi's own signal behavior before a direct fallback or a second invocation.
   */
  using listeners = {
    [Symbol.dispose](): void {
      for (const name of signals) {
        process.off(
          name,
          interrupt,
        );
      }
    },
  };
  for (const name of signals) {
    process.on(
      name,
      interrupt,
    );
  }
  try {
    /**
     The marker and group stay owned by this launcher until release finishes.
     */
    const result = await supervised({
      session: await beginSession(terminalWarning,),
      signal: stop.signal,
    },);
    return state.interrupted ?? result;
  } catch (error) {
    if (state.interrupted === undefined) throw error;
    tagged({ tag: runOwnedSession.name, },)
      .debug(String(error,),);
    return state.interrupted;
  }
}

/**
 Fall back to plain Pi only before the command has been allowed to start.

 @example
 ```ts
 await runLauncher();
 ```
 */
export async function runLauncher(): Promise<void> {
  if (await alreadyInside()) {
    await invokePi();
    return;
  }
  /**
   Outside the setup attempt, even a failed diagnostic cannot run the command again.
   */
  const state: { result?: Execution; } = {};
  try {
    state.result = await runOwnedSession();
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'session',
      parent: false,
      error,
    },),);
    await invokePi();
    return;
  }
  if (state.result
    .diagnostic
    .length
    > 0) terminalWarning(state.result
      .diagnostic,);
  if (state.result
    .exitCode
    !== 0) process.exitCode = state.result
      .exitCode;
}

if (import.meta.main) await runLauncher();

//endregion Outer session
