/**
 One long-lived command on a host computer, handed line by line over the kept
 SSH connection. A call that never reached the host is tried once on a fresh
 connection, because nothing ran; a connection that breaks after a command was
 sent raises an error saying its result is unknown.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { hostReach, } from './host-address-that-answers.ts';
import {
  openHostConnection,
  hostConnectionStands,
} from './open-host-connection.ts';
import {
  hostCommandTimeoutMs,
  hostDirectOptions,
  hostKeptOnlyOptions,
  hostSshCommand,
} from './ssh-command.ts';
import {
  hostConnectionBroke,
  hostWasNeverSent,
  type HostSshAnswer,
} from './ssh-client.ts';
import { runHostSshStream, } from './ssh-stream-client.ts';
import {
  HostConnectionBrokeError,
  HostNoAnswerError,
} from './host-command-errors.ts';
import { dropKeptConnection, } from './ssh-command-run.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from './socket.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Returned when a socket already stands, so the call may travel the connection
 without opening it.
 */
const NO_OPEN_NEEDED: unique symbol = Symbol('a socket already stands, so no ssh process opens it',);

/**
 Returned when the call may go on over the kept connection.
 */
const CALL_GOES_ON: unique symbol = Symbol('a kept connection carries this command',);

/**
 Sockets whose successful opener left no socket behind, so this process stops
 asking them to open a kept connection and runs directly.
 */
const NO_KEPT_CONNECTION_SOCKETS = new Set<string>();

/**
 Runs one long-lived command on a host with no deadline, handing each line its
 standard output writes to a sink as it arrives. A call the kept connection
 never handed over is tried once on a fresh connection, because nothing ran;
 a connection that breaks after a command was sent raises
 {@link HostConnectionBrokeError}, never a wrong result.

 @param alias - SSH alias of the host

 @param words - command words for the host

 @param input - text handed to its standard input, when any

 @param onStdoutLine - sink receiving each completed line without its line ending

 @param signal - abort signal that stops the ssh process

 @returns status and the client's own messages and stderr

 @throws {@link HostConnectionBrokeError} when a sent command's connection broke

 @example
 ```ts
 await runOnHostLines({ alias: 'a-host', onStdoutLine: () => {}, words: ['powershell', '-File', 'x.ps1'] });
 ```
 */
export async function runOnHostLines({
  alias,
  words,
  input,
  onStdoutLine,
  signal,
}: {
  readonly alias: string;
  readonly words: readonly string[];
  readonly input?: string;
  readonly onStdoutLine: (line: string,) => void;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly status?: number;
  readonly messages: string;
  readonly stderr: string;
  readonly aborted: boolean;
  readonly retried: boolean;
}> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: runOnHostLines.name,
    l,
  },);
  /**
   Folder sockets and message files stand in, when one can be used.
   */
  const folder = await hostSocketFolder();
  if (folder === NO_HOST_SOCKET_FOLDER) {
    throw new Error('no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path',);
  }
  /**
   Folder sockets and message files stand in, narrowed for the closure below.
   */
  const folderPath: string = folder;
  /**
   Socket of the kept connection.
   */
  const socket = await hostSocketPath({
    alias,
    folder: folderPath,
  },);
  /**
   Options of this call: it only travels the kept connection.
   */
  const options = hostKeptOnlyOptions(socket,);
  /**
   Program and leading words that run ssh.
   */
  const [program, ...leading] = hostSshCommand();
  /**
   Runs this call directly, when no kept connection can be made.

   @param retried - whether this call followed a kept connection that was gone

   @returns what the call answered
   */
  async function sendDirectly(retried: boolean,): Promise<Awaited<ReturnType<typeof runOnHostLines>>> {
    /**
     Longest this reach and the call may take.
     */
    const deadlineMs = hostCommandTimeoutMs();
    /**
     When asking the host's address started.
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
    if (reach.kind === 'none-answered') {
      throw new HostNoAnswerError({
        alias,
        timeoutMs: deadlineMs,
      },);
    }
    if (reach.kind === 'aborted') {
      return {
        aborted: true,
        messages: '',
        retried,
        stderr: '',
      };
    }
    /**
     Milliseconds left of the bound after reaching the host.
     */
    const remaining = deadlineMs - (Date.now() - reachStartedAt);
    if (remaining <= 0) {
      throw new HostNoAnswerError({
        alias,
        ...(((reach.kind === 'answered') && (reach.address !== undefined)) ? { answeredAt: reach.address, } : {}),
        timeoutMs: deadlineMs,
      },);
    }
    /**
     What the direct call answered.
     */
    const direct = await runHostSshStream({
      args: [
        ...hostDirectOptions(),
        ...(reach.options ?? []),
        '-T',
        alias,
        ...words,
      ],
      folder: folderPath,
      leading,
      ...(input === undefined ? {} : { input, }),
      onStdoutLine,
      program,
      ...(signal === undefined ? {} : { signal, }),
    },);
    if ((!direct.aborted) && ((direct.status === undefined) || hostConnectionBroke(direct.messages,))) {
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      ...(direct.status === undefined ? {} : { status: direct.status, }),
      aborted: direct.aborted,
      messages: direct.messages,
      retried,
      stderr: direct.stderr,
    };
  }
  /**
   Runs the streaming ssh call once.

   @returns what the call answered
   */
  async function once(): Promise<Awaited<ReturnType<typeof runHostSshStream>>> {
    return await runHostSshStream({
      args: [
        ...options,
        '-T',
        alias,
        ...words,
      ],
      folder: folderPath,
      leading,
      ...(input === undefined ? {} : { input, }),
      onStdoutLine,
      program,
      ...(signal === undefined ? {} : { signal, }),
    },);
  }
  /**
   Opens the kept connection when its socket is not there.

   @returns what the opener answered, or undefined when a socket stands
   */
  async function openWhenAbsent(): Promise<HostSshAnswer | typeof NO_OPEN_NEEDED> {
    if (await hostConnectionStands(socket,))
      return NO_OPEN_NEEDED;
    return await openHostConnection({
      alias,
      deadlineMs: hostCommandTimeoutMs(),
      folder: folderPath,
      ...(signal === undefined ? {} : { signal, }),
      socket,
    },);
  }
  /**
   Answers the call from what opening the connection answered, or undefined
   when the opener succeeded.

   @param opened - what the opener answered

   @param retried - whether this opener followed a connection that was never
   sent this call

   @returns the call's answer, or {@link CALL_GOES_ON} to go on
   */
  async function openedAnswer({
    opened,
    retried,
  }: {
    readonly opened: HostSshAnswer | typeof NO_OPEN_NEEDED;
    readonly retried: boolean;
  },): Promise<Awaited<ReturnType<typeof runOnHostLines>> | typeof CALL_GOES_ON> {
    if ((typeof opened) === 'symbol')
      return CALL_GOES_ON;
    if ((opened.status === undefined) || hostConnectionBroke(opened.messages,)) {
      rl.warn(`the kept SSH connection to host ${alias} broke, so mvm dropped it for the next call to make again`,);
      await dropKeptConnection({
        alias,
        folder: folderPath,
        socket,
      },);
      throw new HostConnectionBrokeError({ alias, },);
    }
    if (opened.status !== 0) {
      return {
        ...(opened.timedOut ? {} : { status: opened.status, }),
        aborted: opened.timedOut,
        messages: opened.messages,
        retried,
        stderr: opened.stderr,
      };
    }
    return CALL_GOES_ON;
  }
  if (NO_KEPT_CONNECTION_SOCKETS.has(socket,))
    return await sendDirectly(false,);
  /**
   Answer of the first opener, when one ran.
   */
  const firstOpened = await openedAnswer({
    opened: await openWhenAbsent(),
    retried: false,
  },);
  if (firstOpened !== CALL_GOES_ON)
    return firstOpened;
  if (!await hostConnectionStands(socket,)) {
    NO_KEPT_CONNECTION_SOCKETS.add(socket,);
    return await sendDirectly(false,);
  }
  /**
   What the call over the kept connection answered.
   */
  const answer = await once();
  if (answer.aborted) {
    return {
      ...(answer.status === undefined ? {} : { status: answer.status, }),
      aborted: true,
      messages: answer.messages,
      retried: false,
      stderr: answer.stderr,
    };
  }
  if ((!answer.receivedStdout) && hostWasNeverSent(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} no longer answered, so mvm dropped it and made it again once`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    /**
     Answer of the opener that made the connection anew, when one ran.
     */
    const reopenedAnswer = await openedAnswer({
      opened: await openWhenAbsent(),
      retried: true,
    },);
    if (reopenedAnswer !== CALL_GOES_ON)
      return reopenedAnswer;
    if (!await hostConnectionStands(socket,)) {
      NO_KEPT_CONNECTION_SOCKETS.add(socket,);
      return await sendDirectly(true,);
    }
    /**
     What the call on the connection made again answered.
     */
    const fresh = await once();
    if (fresh.aborted) {
      return {
        ...(fresh.status === undefined ? {} : { status: fresh.status, }),
        aborted: true,
        messages: fresh.messages,
        retried: true,
        stderr: fresh.stderr,
      };
    }
    if ((fresh.status === undefined) || hostConnectionBroke(fresh.messages,)) {
      await dropKeptConnection({
        alias,
        folder,
        socket,
      },);
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      ...(fresh.status === undefined ? {} : { status: fresh.status, }),
      aborted: false,
      messages: fresh.messages,
      retried: true,
      stderr: fresh.stderr,
    };
  }
  if ((answer.status === undefined) || hostConnectionBroke(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} broke, so mvm dropped it for the next call to make again`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    throw new HostConnectionBrokeError({ alias, },);
  }
  return {
    ...(answer.status === undefined ? {} : { status: answer.status, }),
    aborted: false,
    messages: answer.messages,
    retried: false,
    stderr: answer.stderr,
  };
}
