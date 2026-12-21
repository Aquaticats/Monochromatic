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
import { ResourceSetupError, } from './cgroup.ts';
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

//region Pi CLI

/**
 Only the monitor's immediate child receives this flag. It is consumed
 before the CLI can start a command or another Pi.
 */
const ENTERING = 'MONOCHROMATIC_PI_ENTERING_SESSION';

/**
 Narrow the loader's untyped namespace before calling Pi's initializer.

 @param setup - module loaded beside the Pi peer

 @returns whether the installed CLI exposes its setup function
 */
function isCliSetup(setup: unknown,): setup is { readonly setupCli: () => void; } {
  return ((typeof setup) === 'object') && (setup !== null)
    && ('setupCli' in setup)
    && ((typeof setup.setupCli) === 'function');
}

/**
 Load the CLI setup next to the peer's public main. Pi 1.10.0's dist/cli.js
 initializes its HTTP dispatcher and process identity in this order.

 @throws ResourceSetupError if the host's entry points changed
 */
async function invokePi(): Promise<void> {
  /**
   The application and the extension resolve the same ESM host peer.
   */
  const host = import.meta.resolve('@earendil-works/pi-coding-agent',);
  /**
   The CLI does this before parsing any argument, including --version.
   */
  const setup: unknown = await import(new URL(
    'cli/setup.js',
    host,
  ).href);
  if (!isCliSetup(setup,))
    throw new ResourceSetupError('The installed Pi does not provide its CLI setup. Rebuild the resource package with the same Pi release.',);
  /**
   Avoid loading a second copy of Pi in a supervising process.
   */
  const { main, } = await import('@earendil-works/pi-coding-agent');
  setup.setupCli();
  await main(process.argv
    .slice(FIRST_ARGUMENT,),);
}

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
 */
async function runLauncher(): Promise<void> {
  if (await alreadyInside()) {
    await invokePi();
    return;
  }
  try {
    /**
     This launcher owns the live session until its direct child finishes.
     */
    const result = await supervised(await beginSession(terminalWarning,),);
    if (result.diagnostic
      .length
      > 0) terminalWarning(result.diagnostic,);
    if (result.exitCode !== 0) process.exitCode = result.exitCode;
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'session',
      parent: false,
      error,
    },),);
    await invokePi();
  }
}

await runLauncher();

//endregion Outer session
