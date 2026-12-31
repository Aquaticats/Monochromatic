/**
 Opening a host's kept SSH connection in a call of its own, in a scope of its
 own where one can be made, so the connection outlives the program that asked
 for it.
 */

import {
  spawn as spawnChild,
  type ChildProcess,
} from 'node:child_process';
import {
  randomUUID,
} from 'node:crypto';
import {
  once,
} from 'node:events';
import {
  open,
  rm,
  stat,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { ownScopeWords, } from '../kept-ssh-connection-scope.ts';
import { hostReach, } from './host-address-that-answers.ts';
import {
  hostKeptOptions,
  hostSshCommand,
} from './ssh-command.ts';
import type { HostSshAnswer, } from './ssh-client.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Permission bits of the nameless file standard error goes to.
 */
const OWNER_READ_WRITE = 0o600;

/**
 Ends every process of the opener's session.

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
      .debug(`the connection opener had already ended: ${caughtValueText(error,)}`,);
  }
}

/**
 Whether a kept connection's socket stands.

 @param socket - the connection's socket

 @returns whether anything stands at its path

 @example
 ```ts
 await hostConnectionStands('/run/user/1000/mvm-host-ssh/a-b');
 ```
 */
export async function hostConnectionStands(socket: string,): Promise<boolean> {
  try {
    await stat(socket,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Runs the `ssh` that opens a kept host connection, bounded and in a scope of
 its own where one can be made.

 @param alias - SSH alias of the host

 @param folder - folder the nameless standard error file is made in

 @param socket - the connection's socket

 @param deadlineMs - longest this attempt may take

 @param signal - abort signal that stops the opener

 @returns what the opener answered

 @example
 ```ts
 await openHostConnection({ alias: 'a-host', folder: '/run/user/1000', socket: '/run/user/1000/s', deadlineMs: 5000 });
 ```
 */
export async function openHostConnection({
  alias,
  folder,
  socket,
  deadlineMs,
  signal,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly socket: string;
  readonly deadlineMs: number;
  readonly signal?: AbortSignal;
},): Promise<HostSshAnswer> {
  /**
   When reaching the host's address started.
   */
  const reachStartedAt = Date.now();
  /**
   What reaching the host came to.
   */
  const reach = await hostReach({
    alias,
    deadlineMs,
    ...(signal === undefined ? {} : { signal, }),
  },);
  if ((reach.kind === 'none-answered') || (reach.kind === 'aborted')) {
    return {
      messages: '',
      stderr: '',
      stdout: '',
      timedOut: true,
    };
  }
  /**
   Address of the host name that answered before ssh started, when one did.
   */
  const fittedAnswer = (((reach.kind === 'answered') && (reach.address !== undefined)) ? { addressThatAnswered: reach.address, } : {});
  /**
   Milliseconds left of this call's bound after reaching the host.
   */
  const remaining = deadlineMs - (Date.now() - reachStartedAt);
  if (remaining <= 0) {
    return {
      ...fittedAnswer,
      messages: '',
      stderr: '',
      stdout: '',
      timedOut: true,
    };
  }
  /**
   Command mvm runs for ssh.
   */
  const [executable, ...leading] = hostSshCommand();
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
  const environment = process.env;
  /**
   What starts it: `systemd-run` for a scope of its own where one can be made,
   which then becomes `ssh` in the same process, else `ssh` itself.
   */
  const [starter, ...words] = [
    ...await ownScopeWords({
      environment,
      unitPrefix: 'mvm-host-ssh',
    },),
    executable,
    ...leading,
    ...hostKeptOptions(socket,),
    ...(reach.options ?? []),
    '-T',
    alias,
    '--',
    // A no-op that exists on every host shell, including Windows cmd.exe, which has no `true`.
    'echo',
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
   Whether the deadline or a signal ended the opener.
   */
  const state = { timedOut: false, };
  /**
   Bound of this attempt.
   */
  const timer = setTimeout(
    function expire() {
      state.timedOut = true;
      endSession(child,);
    },
    remaining,
  );
  /**
   Passes one interrupt on and ends the opener.

   @param received - signal that arrived
   */
  function onSignal(received: NodeJS.Signals,): void {
    state.timedOut = true;
    endSession(child,);
    forget();
    if (process.listenerCount(received,) === 0) {
      process.kill(
        process.pid,
        received,
      );
    }
  }
  /**
   Removes the listeners and the timer.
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
    signal?.removeEventListener(
      'abort',
      onAbort,
    );
  }
  /**
   Ends the opener when the caller's signal fires.
   */
  function onAbort(): void {
    state.timedOut = true;
    endSession(child,);
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  /**
   Forgets the listeners and the timer when this scope ends.
   */
  using _forgotten = { [Symbol.dispose]: forget, };
  try {
    await once(
      child,
      'spawn',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: openHostConnection.name,
      l,
    },)
      .debug(`the connection opener could not be started: ${caughtValueText(error,)}`,);
    return {
      ...fittedAnswer,
      messages: '',
      stderr: '',
      stdout: '',
      timedOut: false,
    };
  }
  /**
   What the exit event carried: the status, or `null` when a signal ended
   the opener.
   */
  const exit: unknown[] = await once(
    child,
    'exit',
  );
  /**
   Exit status of the opener.
   */
  const [code,] = exit;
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
  /**
   Messages the opener wrote.
   */
  const stderr = bytes.toString('utf8',);
  return {
    ...((typeof code) === 'number' ? { status: code, } : {}),
    ...fittedAnswer,
    messages: stderr,
    stderr,
    stdout: '',
    timedOut: state.timedOut,
  };
}
