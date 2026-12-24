/**
 Starting the `ssh` that stays behind holding a kept connection.

 @module
 */

import {
  spawn as spawnChild,
  type ChildProcess,
} from 'node:child_process';
import { randomUUID, } from 'node:crypto';
import { once, } from 'node:events';
import {
  open,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  GCLOUD_REMEDY,
  GCLOUD_SSH_COMMAND_ENV,
  gcloudConnectionIdleSeconds,
  gcloudOpenSshCommand,
} from './config.ts';
import { isIapNotReadyFailure, } from './iap-not-ready-retry.ts';
import { ownScopeWords, } from './kept-ssh-connection-scope.ts';
import {
  sshEnvironment,
  withoutDebugLines,
} from './kept-ssh-connection-client.ts';
import type { GcloudSshWay, } from './kept-ssh-connection-way.ts';
import { maskGcloudText, } from './masking.ts';
import {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  gcloudSshReadyPollMs,
  READY_PROBE_TIMEOUT_MS,
} from './run-commit-ssh-ready.ts';
import type { GcloudAnswer, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Seconds between the messages the kept connection asks the server for when it
 hears nothing (`ServerAliveInterval`).
 */
const ALIVE_INTERVAL_SECONDS = 5;

/**
 Unanswered messages after which the kept connection ends
 (`ServerAliveCountMax`).
 */
const ALIVE_COUNT_MAX = 3;

/**
 Permission bits of the nameless file: this account reads and writes it.
 */
const OWNER_READ_WRITE = 0o600;

/**
 Ends every process of the session the opener leads.

 @param child - the opener
 */
function endSession(child: ChildProcess,): void {
  if (child.pid === undefined)
    return;
  try {
    process.kill(
      -child.pid,
      'SIGKILL',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: endSession.name,
      l,
    },)
      .debug(`the opener had already ended: ${caughtValueText(error,)}`,);
  }
}

/**
 Waits for the opener to end. Its own session keeps an interrupt of this process
 from it, so the interrupt is passed on, and then ends this process as it would
 have.

 @param child - the opener

 @returns its exit status, and whether the bound of one attempt ended it

 @throws Error when the opener could not be started
 */
async function endOfOpener(child: ChildProcess,): Promise<{
  readonly status?: number;
  readonly timedOut: boolean;
}> {
  /**
   Whether the bound of one attempt ended the opener.
   */
  const state = { timedOut: false, };
  /**
   Passes one interrupt on.

   @param signal - signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    endSession(child,);
    forget();
    if (process.listenerCount(signal,) === 0) {
      process.kill(
        process.pid,
        signal,
      );
    }
  }
  /**
   Bound of one attempt.
   */
  const timer = setTimeout(
    function expire() {
      state.timedOut = true;
      endSession(child,);
    },
    READY_PROBE_TIMEOUT_MS,
  );
  /**
   Removes the listeners and the timer, also when the wait failed.
   */
  function forget(): void {
    clearTimeout(timer,);
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  /**
   Forgets them when this scope ends.
   */
  using _forgotten = { [Symbol.dispose]: forget, };
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   What the exit event carried: the status, or `null` when a signal ended the
   opener.
   */
  const exit: unknown[] = await once(
    child,
    'exit',
  );
  /**
   Exit status of the opener.
   */
  const [code,] = exit;
  return {
    ...((typeof code) === 'number' ? { status: code, } : {}),
    timedOut: state.timedOut,
  };
}

/**
 {@link endOfOpener}, naming a missing program as such.

 @param child - the opener

 @param executable - program it runs

 @returns how the opener ended

 @throws {@link ExecutableNotFoundError} when the program cannot be started
 */
async function endOfStartedOpener({
  child,
  executable,
}: {
  readonly child: ChildProcess;
  readonly executable: string;
},): ReturnType<typeof endOfOpener> {
  try {
    return await endOfOpener(child,);
  }
  catch (error: unknown) {
    if (!isMissingExecutable(error,))
      throw error;
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: GCLOUD_REMEDY,
    },);
  }
}

/**
 Runs the `ssh` that opens a kept connection, in a session of its own so that an
 interrupt of a later call does not end the connection other calls travel. Its
 standard error goes to a file that has no name any more: a pipe would stay open
 as long as the connection, and `ProxyCommand` writes there too.

 @param folder - folder the nameless file is made in

 @param args - words after `ssh`'s own

 @returns the status and what standard error held

 @throws {@link ExecutableNotFoundError} when `ssh` cannot be started
 */
async function runConnectionOpener({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): Promise<GcloudAnswer> {
  /**
   Command mvm runs for `ssh`.
   */
  const [executable, ...leading] = gcloudOpenSshCommand({
    program: 'ssh',
    variable: GCLOUD_SSH_COMMAND_ENV,
  },);
  /**
   Path the file has for the moment between being made and being unlinked.
   */
  const path = join(
    folder,
    `log-${randomUUID()}`,
  );
  /**
   The nameless file standard error goes to.
   */
  await using file = await open(
    path,
    'wx+',
    OWNER_READ_WRITE,
  );
  await rm(path,);
  /**
   Environment of the opener.
   */
  const environment = sshEnvironment();
  /**
   What starts it: `systemd-run` for a scope of its own where one can be made,
   which then becomes `ssh` in the same process, else `ssh` itself.
   */
  const [starter = executable, ...words] = [
    ...await ownScopeWords(environment,),
    executable,
    ...leading,
    ...args,
  ];
  /**
   The opener, leader of its own session.
   */
  const child = spawnChild(
    starter,
    words,
    {
      detached: true,
      env: environment,
      stdio: [
        'ignore',
        'ignore',
        file.fd,
      ],
    },
  );
  /**
   How the opener ended.
   */
  const ended = await endOfStartedOpener({
    child,
    executable,
  },);
  /**
   What the file holds now.
   */
  const { size, } = await file.stat();
  /**
   Bytes of standard error.
   */
  const bytes = Buffer.alloc(size,);
  await file.read(
    bytes,
    0,
    size,
    0,
  );
  return {
    ...ended,
    stderr: withoutDebugLines(bytes.toString('utf8',),),
    stdout: '',
  };
}

/**
 Opens the kept connection to a machine, waiting out an instance IAP does not
 know yet as the calls through `gcloud` do. Nothing of the caller's runs here.

 @param folder - folder of the sockets

 @param socket - socket the connection listens on

 @param way - how `ssh` reaches the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask

 @returns the last attempt's answer

 @example
 ```ts
 const answer = await openKeptConnection({ folder, socket, way, name: 'dev-01', project: '' });
 ```
 */
export async function openKeptConnection({
  folder,
  socket,
  way,
  name,
  project,
}: {
  readonly folder: string;
  readonly socket: string;
  readonly way: GcloudSshWay;
  readonly name: string;
  readonly project: string;
},): Promise<GcloudAnswer> {
  /**
   Logger scoped to this wait.
   */
  const rl = tagged({
    tag: openKeptConnection.name,
    l,
  },);
  /**
   When the wait began.
   */
  const startedAt = Date.now();
  /**
   Attempts made so far.
   */
  const state = { attempts: 0, };
  for (;;) {
    state.attempts += 1;
    /**
     What one attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time so a not-ready answer can be waited out
    const answer = await runConnectionOpener({
      args: [
        // With `ControlPersist`, OpenSSH sends what `ProxyCommand` writes on
        // standard error nowhere unless `-v` is given (`ssh_proxy_connect` in
        // `sshconnect.c`), and there IAP says it does not know the instance yet.
        '-v',
        ...way.options,
        '-T',
        '-o',
        'ControlMaster=auto',
        '-o',
        `ControlPath=${socket}`,
        '-o',
        `ControlPersist=${String(gcloudConnectionIdleSeconds(),)}`,
        '-o',
        `ServerAliveInterval=${String(ALIVE_INTERVAL_SECONDS,)}`,
        '-o',
        `ServerAliveCountMax=${String(ALIVE_COUNT_MAX,)}`,
        '-o',
        'Compression=yes',
        '-o',
        'BatchMode=yes',
        way.destination,
        '--',
        'true',
      ],
      folder,
    },);
    if (answer.timedOut || (answer.status === 0))
      return answer;
    /**
     The attempt's words, masked before matching.
     */
    const said = maskGcloudText({
      project,
      text: answer.stderr,
    },);
    if ((!isIapNotReadyFailure(said.toLowerCase(),))
      || ((Date.now() - startedAt) >= GCLOUD_SSH_READY_TIMEOUT_MS)) {
      return answer;
    }
    if (state.attempts === 1) {
      rl.info(`waiting for Google Cloud machine ${VM_PREFIX}${name} to register for IAP before running its command`);
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval while IAP lacks the fresh instance
    await wait(gcloudSshReadyPollMs(),);
  }
}
