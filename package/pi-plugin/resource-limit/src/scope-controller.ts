/**
 Controller for session, Bash and managed process launches.
 Before the start reply any failure can fall back. Once the reply might
 have reached the monitor even a missing exit report is a command result.
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import {
  addAbortListener,
  once,
} from 'node:events';
import {
  createServer,
  type Server,
  Socket,
} from 'node:net';
import { constants, } from 'node:os';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { ResourceSetupError, } from './cgroup.ts';
import {
  buildScope,
  type Invocation,
  type ScopeLaunch,
} from './command-scope.ts';
import {
  createMonitorReply,
  type MonitorReply,
} from './monitor-reply.ts';

//region One monitor and its controller

/**
 Issue 470 grants five seconds to establish the scope. The time limit ends
 at acknowledgement and never bounds the command itself.
 */
const STARTUP_MS = 5_000;

/**
 One program or its agreed direct fallback reports the status and any supported memory diagnostic.
 */
export type Execution = {
  readonly exitCode: number;
  readonly signal?: string;
  readonly diagnostic: string;
};

/**
 An invocation's controller owns both the monitor connection and its child.
 */
type LaunchState = {
  readonly child: ChildProcess;
  readonly launch: ScopeLaunch;
  readonly reply: MonitorReply;
  readonly startup: AbortController;
};

/**
 Handle terminal signals and exit status without assuming an OOM cause.

 @param child - process already observed to have closed

 @returns standard shell status
 */
function exitStatus(child: ChildProcess,): number {
  /**
   Bash convention for commands terminated by a signal.
   */
  const SIGNAL_EXIT_OFFSET = 128;
  if (child.exitCode !== null) return child.exitCode;
  if (child.signalCode !== null) return SIGNAL_EXIT_OFFSET + constants.signals[child.signalCode];
  return 1;
}

/**
 Stop only this launch. A captured Bash job owns its process group.
 A terminal session keeps its controlling terminal and does not own the caller's group.

 @param state - child and launch mode for one cancellation
 */
function stopLaunch(state: LaunchState,): void {
  /**
   The wrapper and the command share this fresh child's process group only in streaming mode.
   */
  const {
    child,
    launch,
  } = state;
  if ((child.exitCode !== null) || (child.signalCode !== null)
    || (child.pid === undefined)) return;
  try {
    if ((launch.invocation
      .onData
      !== undefined) || (launch.invocation
        .attach
        !== undefined)) process.kill(
          -child.pid,
          'SIGKILL',
        );
    else child.kill('SIGTERM',);
  } catch (error) {
    tagged({ tag: stopLaunch.name, },)
      .debug(String(error,),);
  }
}

/**
 Receive a single monitor connection and destroy it if startup is cancelled.
 A late connection cannot start work because the monitor needs a positive reply.

 @param server - listener bound before spawning the helper

 @param state - per-invocation protocol state
 */
async function accept({
  server,
  state,
}: {
  readonly server: Server;
  readonly state: LaunchState;
},): Promise<void> {
  /**
   A cancelled listener can never receive a late connection.
   */
  const { signal, } = state.startup;
  /**
   Node's generic event bridge does not type the emitted socket.
   */
  const incoming: readonly unknown[] = await once(
    server,
    'connection',
    { signal, },
  );
  /**
   Only a Unix stream carries this protocol.
   */
  const [socket,] = incoming;
  // The accepted connection stays open for the final report. Retire its socket name now
  // so even a launcher killed during a long session leaves no unused listening endpoint.
  server.close();
  if (!(socket instanceof Socket))
    throw new ResourceSetupError('Expected a private socket from the Pi scope monitor.',);
  /**
   Always release the accepted socket before closing the listener.
   */
  using closeSocket = {
    [Symbol.dispose](): void {
      socket.destroy();
    },
  };
  /**
   A silent monitor must not hold the request past the setup deadline.
   */
  using cancelRead = addAbortListener(
    signal,
    function disconnect() {
      socket.destroy();
    },
  );
  await state.reply
    .exchange({
      launch: state.launch,
      socket,
      signal,
    },);
}

/**
 Observe a finish or spawn error, waking any monitor waiter if work never began.

 @param state - launcher process and approval state

 @returns exit code of the systemd command
 */
async function waitForExit(state: LaunchState,): Promise<number> {
  /**
   An exit before the handshake rules out any later approval.
   */
  using endStartup = {
    [Symbol.dispose](): void {
      if (!state.reply
        .approved()) state.startup
          .abort(new ResourceSetupError(`systemd-run exited with status ${String(exitStatus(state.child,),)} before the Pi monitor approved ${state.launch
            .unit}.`,),);
    },
  };
  await once(
    state.child,
    'close',
  );
  return exitStatus(state.child,);
}

//endregion One monitor and its controller

//region Scope launch

/**
 Start a child with terminal inheritance or Pi's merged streaming output.
 The executable and its arguments stay separate all the way into execve.

 @param launch - validated scope and complete command vector

 @returns child process of this invocation
 */
function start(launch: ScopeLaunch,): ChildProcess {
  /**
   Both stream types are sent to the Pi Bash consumer when present.
   */
  const {
    onData,
    attach,
    cwd,
  } = launch.invocation;
  /**
   Only streamed jobs are detached from the controlling process group.
   */
  const streamed = (onData !== undefined) || (attach !== undefined);
  /**
   No command is turned into shell syntax here.
   */
  const child = spawn(
    'systemd-run',
    launch.args,
    {
      cwd,
      detached: streamed,
      env: launch.env,
      stdio: streamed ? [
        'ignore',
        'pipe',
        'pipe',
      ] : 'inherit',
    },
  );
  if (attach !== undefined) attach(child,);
  if (onData !== undefined) {
    child.stdout
      ?.on(
      'data',
      onData,
      );
    child.stderr
      ?.on(
      'data',
      onData,
      );
  }
  return child;
}

/**
 Run the handshake and the process lifetime together. Rejection after
 approval can cost evidence, never a second execution.

 @param invocation - requested executable with the fixed profile

 @param reply - approval shared with the caller across listener disposal

 @returns verified status and any memory evidence

 @throws ResourceSetupError only before the command might have started

 @example
 ```ts
 const result = await runInScope(invocation);
 ```
 */
async function runController({
  invocation,
  reply,
}: {
  readonly invocation: Invocation;
  readonly reply: MonitorReply;
},): Promise<Execution> {
  invocation.signal
    ?.throwIfAborted();
  /**
   Expected controller identity, constructed without parsing user arguments.
   */
  const launch = buildScope(invocation,);
  /**
   Stop accepting connections and unlink the socket on every exit.
   */
  await using server = createServer();
  server.maxConnections = 1;
  server.listen(launch.endpoint,);
  await once(
    server,
    'listening',
  );
  invocation.signal
    ?.throwIfAborted();
  /**
   There is only one approval decision for this operation.
   */
  const state: LaunchState = {
    child: start(launch,),
    launch,
    reply,
    startup: new AbortController(),
  };
  /**
   Clean up the setup timer even on early rejection.
   */
  using deadline = setTimeout(
    function expireStartup() {
      if (state.reply
        .approved()) return;
      state.startup
        .abort(new ResourceSetupError(`The Pi monitor for ${launch.unit} did not answer within ${String(STARTUP_MS,)} ms.`,),);
      stopLaunch(state,);
    },
    STARTUP_MS,
  );
  /**
   An explicit caller deadline or cancellation always targets this same child.
   */
  using cancellation = addAbortListener(
    invocation.signal ?? new AbortController().signal,
    function cancel() {
      if (!state.reply
        .approved()) state.startup
          .abort();
      stopLaunch(state,);
    },
  );
  /**
   Wait for final memory evidence as well as process completion.
   */
  const [exit, acknowledgement,] = await Promise.allSettled([
    waitForExit(state,),
    accept({
      server,
      state,
    },),
  ],);
  if (!state.reply
    .approved()) {
    invocation.signal
      ?.throwIfAborted();
    if (exit.status === 'rejected') throw exit.reason;
    if (acknowledgement.status === 'rejected') {
      if (Error.isError(acknowledgement.reason,) && (acknowledgement.reason
        .name
        === 'AbortError'))
        state.startup
          .signal
          .throwIfAborted();
      throw acknowledgement.reason;
    }
    throw new ResourceSetupError(`The Pi monitor did not approve ${launch.unit} before the launcher exited.`,);
  }
  if (acknowledgement.status === 'rejected')
    tagged({ tag: runController.name, },)
      .warn(`The command started but its final report failed (${String(acknowledgement.reason,)}).`,);
  if (exit.status === 'rejected')
    tagged({ tag: runController.name, },)
      .warn(`The command started but waiting for its launcher failed (${String(exit.reason,)}).`,);
  return {
    exitCode: state.reply
      .status((exit.status === 'fulfilled') ? exit.value : 1,),
    ...state.reply
      .termination(),
    diagnostic: state.reply
      .diagnostic(),
  };
}

/**
 Keep the approval alive outside all resource disposals. A cleanup error
 after sending start must not let a fallback run the same command twice.

 @param invocation - complete request for one named scope

 @returns observed command result even if the monitor loses its connection

 @throws ResourceSetupError or a platform error before approval

 @example
 ```ts
 const result = await runInScope(invocation);
 ```
 */
export async function runInScope(invocation: Invocation,): Promise<Execution> {
  /**
   Shared decision for every exceptional path, including listener disposal.
   */
  const reply = createMonitorReply();
  try {
    return await runController({
      invocation,
      reply,
    },);
  } catch (error) {
    if (!reply.approved()) throw error;
    return {
      exitCode: reply.status(1,),
      ...reply.termination(),
      diagnostic: `Pi started the command but could not finish collecting the result (${String(error,)}). Check the command's output before repeating it.`,
    };
  }
}

//endregion Scope launch
