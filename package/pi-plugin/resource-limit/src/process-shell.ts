#!/usr/bin/env node
/**
 Login shell adapter for @aliou/pi-processes. This adapter leaves process
 identity, watches, logging and input management with the process extension.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { constants, } from 'node:os';

import { driverOwnsTheRun, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts/driver-run.ts';

import {
  FIRST_ARGUMENT,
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
  type Session,
} from './session-owner.ts';

/**
 Linux login Bash used by the managed-process integration.
 */
const LOGIN_SHELL = '/bin/bash';

/**
 The installed manager passes exactly this option and one command.
 */
const LOGIN_COMMAND = '-lc';

/**
 Fallback command preserves output and the signal status of a login shell.

 @param command - complete manager command kept as one argument

 @returns standard shell status
 */
async function direct(command: string,): Promise<number> {
  /**
   No intermediate command-string parser or pipe.
   */
  const child = spawn(
    LOGIN_SHELL,
    [
      LOGIN_COMMAND,
      command,
    ],
    { stdio: 'inherit', },
  );
  await once(
    child,
    'close',
  );
  /**
   Bash returns the signal number added to this offset.
   */
  const SIGNAL_OFFSET = 128;
  if (child.signalCode !== null) return SIGNAL_OFFSET + constants.signals[child.signalCode];
  return child.exitCode ?? 1;
}

/**
 Account separately for a missing outer session and for a failed child scope.

 @param session - inherited parent which survives a command setup failure

 @param command - exact manager argument

 @returns child exit status
 */
async function runLimited({
  session,
  command,
}: {
  readonly session: Session;
  readonly command: string;
},): Promise<number> {
  /**
   An approved monitor reports an outcome even on failure.
   Keep all rendering outside the setup fallback.
   */
  const state: { result?: Execution; } = {};
  try {
    state.result = await runInScope({
      session,
      profile: 'process',
      monitor: MONITOR,
      executable: LOGIN_SHELL,
      args: [
        LOGIN_COMMAND,
        command,
      ],
      cwd: process.cwd(),
      env: process.env,
    },);
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'managed process',
      error,
      parent: true,
    },),);
    return await direct(command,);
  }
  if (state.result
    .diagnostic
    .length
    > 0) terminalWarning(state.result
      .diagnostic,);
  return state.result
    .exitCode;
}

/**
 A setup error must not turn an invalid command line into an accepted one.

 @returns managed process status

 @throws ResourceSetupError when the manager changed its shell interface
 */
async function runProcessShell(): Promise<number> {
  /**
   Preserve the shell option and the unsplit command.
   */
  const [option, command, extra,] = process.argv
    .slice(FIRST_ARGUMENT,);
  if ((option !== LOGIN_COMMAND) || (command === undefined)
    || (extra !== undefined))
    throw new ResourceSetupError('Pi process shell expects exactly -lc and a single command argument. Check the pi-processes execution.shellPath setting.',);
  if (driverOwnsTheRun(process.env,)) return await direct(command,);
  /**
   After resolving this one parent, never retry after actual execution.
   */
  const parent: { session?: Session; } = {};
  try {
    parent.session = await inheritedSession();
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'managed process',
      error,
      parent: false,
    },),);
    return await direct(command,);
  }
  return await runLimited({
    session: parent.session,
    command,
  },);
}

/**
 Leave success to the runtime and preserve the child's failing exit code.
 */
const status = await runProcessShell();
if (status !== 0) process.exitCode = status;
