#!/usr/bin/env node
/**
 Run top-level Pi in its own user slice. A nested Pi is already in a
 validated scope and invokes the installed Pi peer exactly once.
 */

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

 @returns status to preserve after session cleanup
 */
async function supervised(session: Session,): Promise<Execution> {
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
    state.result = await supervised(await beginSession(terminalWarning,),);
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
