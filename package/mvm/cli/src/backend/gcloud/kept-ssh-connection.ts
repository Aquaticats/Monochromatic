/**
 Carrying calls to one machine over a single SSH connection that stays open for a
 while.

 A call that starts from nothing asks Google Cloud for the project, the zones and
 the machines, then has `gcloud compute ssh` ask for the instance again, start
 the IAP tunnel and shake hands. The first call here does the asking once, opens
 one connection with OpenSSH's `ControlMaster` and `ControlPersist`
 (`man ssh_config`), with `gcloud compute start-iap-tunnel --listen-on-stdin` as
 its `ProxyCommand`
 (`gcloud compute start-iap-tunnel --help`), and later calls travel it without
 asking anything.

 A command is sent once. Before it is sent, a `true` on the kept connection
 shows that the machine still answers; a connection that does not is stopped and
 made anew. The client that sends the command has no way of connecting by itself
 (its `ProxyCommand` is `false`), so a connection lost under it fails the call
 instead of running the command again. The one command sent a second time is one
 `sshd` refused to open a session for, which never started: it then travels a
 connection of its own.

 Dependency order of this folder's two connection files:
 `./kept-ssh-connection-socket.ts`, then this file.

 @module
 */

import { spawn as spawnChild, } from 'node:child_process';
import { randomUUID, } from 'node:crypto';
import {
  open,
  readdir,
  readFile,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import {
  GCLOUD_REMEDY,
  GCLOUD_SCP_COMMAND_ENV,
  GCLOUD_SSH_COMMAND_ENV,
  gcloudCommand,
  gcloudConnectionIdleSeconds,
  gcloudOpenSshCommand,
  validateGcloudName,
} from './config.ts';
import { isIapNotReadyFailure, } from './iap-not-ready-retry.ts';
import {
  gcloudSocketFolder,
  gcloudSocketNamePrefix,
  gcloudSocketPath,
} from './kept-ssh-connection-socket.ts';
import { maskGcloudText, } from './masking.ts';
import {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  gcloudSshReadyPollMs,
  READY_PROBE_TIMEOUT_MS,
} from './run-commit-ssh-ready.ts';
import type { GcloudAnswer, } from './runner.ts';
import { gcloudOpenSshOptionTokens, } from './ssh-arguments.ts';
import {
  gcloudKnownHostsPath,
  gcloudPrivateKeyPath,
} from './ssh-key.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest the `true` that shows a kept connection alive may take before the
 connection counts as dead: several round trips to the far side of the world on a
 loaded computer. A live connection taken for dead only costs a new one.
 */
const PROBE_TIMEOUT_MS = 5000;

/**
 Seconds between the messages the kept connection asks the server for when it
 hears nothing (`ServerAliveInterval`), and how many may go unanswered
 (`ServerAliveCountMax`) before it ends.
 */
const ALIVE_INTERVAL_SECONDS = 5;

/**
 Unanswered messages after which the kept connection ends.
 */
const ALIVE_COUNT_MAX = 3;

/**
 Words OpenSSH's client writes when the server, through the kept connection,
 would not open one more session (`mux_client_request_session` in `mux.c`), so
 the command never started.
 */
const SESSION_REFUSED_MARKER = 'session request failed';

/**
 Destination word of a call that travels a kept connection, which reads only the
 socket.
 */
const KEPT_DESTINATION = 'mvm-kept';

//endregion Constants

//region Types

/**
 How one client reaches a machine: the options it passes and the destination it
 names.

 @example
 ```ts
 const way: GcloudSshWay = { destination: 'mvm-kept', options: ['-o', 'ControlPath=/run/user/1000/s'] };
 ```
 */
export type GcloudSshWay = {
  /**
   Options before the destination.
   */
  readonly options: readonly string[];
  /**
   Destination the client names.
   */
  readonly destination: string;
};

/**
 What one call on a machine answered, or that this way cannot reach it and the
 caller goes through `gcloud compute ssh` itself.

 @example
 ```ts
 const outcome: GcloudCallOutcome = { kind: 'gcloud', target };
 ```
 */
export type GcloudCallOutcome =
  | {
    readonly kind: 'answer';
    readonly answer: GcloudAnswer;
    readonly project: string;
  }
  | {
    readonly kind: 'gcloud';
    readonly target: GcloudTarget;
  };

//endregion Types

//region Running a program

/**
 Environment OpenSSH runs in: `ProxyCommand` is read by `$SHELL`, so it is a
 POSIX shell whatever the account logs in with.

 @returns the environment
 */
function sshEnvironment(): NodeJS.ProcessEnv {
  return {
    ...process.env,
    SHELL: '/bin/sh',
  };
}

/**
 Runs `ssh` or `scp` once with both streams captured.

 @param program - which of the two

 @param args - words after the program's own

 @param deadlineMs - milliseconds it may run

 @param forwardStdin - whether it reads this process's own standard input

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the program cannot be started
 */
async function runClient({
  program,
  args,
  deadlineMs,
  forwardStdin,
}: {
  readonly program: 'scp' | 'ssh';
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
},): Promise<GcloudAnswer> {
  /**
   Command mvm runs for this program.
   */
  const [executable, ...leading] = gcloudOpenSshCommand({
    program,
    variable: (program === 'ssh') ? GCLOUD_SSH_COMMAND_ENV : GCLOUD_SCP_COMMAND_ENV,
  },);
  /**
   When this call started, used to tell a deadline stop from a signal stop.
   */
  const startedAt = Date.now();
  try {
    /**
     What the successful command printed.
     */
    const result = await nanoSpawn(
      executable,
      [
        ...leading,
        ...args,
      ],
      {
        env: sshEnvironment(),
        killSignal: 'SIGKILL',
        stdin: forwardStdin ? 'inherit' : 'ignore',
        timeout: deadlineMs,
      },
    );
    return {
      status: 0,
      stderr: result.stderr,
      stdout: result.stdout,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      throw new ExecutableNotFoundError({
        cause: error,
        executable,
        remedy: GCLOUD_REMEDY,
      },);
    }
    if (error instanceof SubprocessError) {
      return {
        ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
        stderr: error.stderr,
        stdout: error.stdout,
        timedOut: (Date.now() - startedAt) >= deadlineMs,
      };
    }
    throw error;
  }
}

/**
 Runs `ssh` with its own messages written apart from the remote command's, so
 that nothing a remote command prints is read as the client's word.

 @param folder - folder the messages' file stands in

 @param args - words after `ssh`'s own

 @param deadlineMs - milliseconds it may run

 @param forwardStdin - whether it reads this process's own standard input

 @returns the answer, the client's messages appended to standard error, and the
 messages alone
 */
async function runSshKeepingItsMessagesApart({
  folder,
  args,
  deadlineMs,
  forwardStdin,
}: {
  readonly folder: string;
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
},): Promise<{
  readonly answer: GcloudAnswer;
  readonly messages: string;
}> {
  /**
   File `ssh -E` appends its messages to.
   */
  const log = join(
    folder,
    `log-${randomUUID()}`,
  );
  /**
   Removes the file once it is read.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        log,
        { force: true, },
      );
    },
  };
  /**
   What the command answered.
   */
  const answer = await runClient({
    args: [
      '-E',
      log,
      ...args,
    ],
    deadlineMs,
    forwardStdin,
    program: 'ssh',
  },);
  /**
   The client's messages, none when it wrote no file.
   */
  let messages = '';
  try {
    messages = await readFile(
      log,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: runSshKeepingItsMessagesApart.name,
      l,
    },)
      .debug(`ssh wrote no messages: ${caughtValueText(error,)}`,);
  }
  return {
    answer: {
      ...answer,
      stderr: [
        answer.stderr,
        messages.trimEnd(),
      ].filter(function said(text,) {
        return text !== '';
      },)
        .join('\n',),
    },
    messages,
  };
}

//endregion Running a program

//region Ways to a machine

/**
 The options of a call that only travels the kept connection: it connects by
 itself in no case.

 @param socket - the kept connection's socket

 @returns OpenSSH option tokens
 */
function keptOptions(socket: string,): readonly string[] {
  return [
    '-F',
    '/dev/null',
    '-o',
    `ControlPath=${socket}`,
    '-o',
    'ControlMaster=no',
    '-o',
    'ProxyCommand=false',
    '-o',
    'BatchMode=yes',
  ];
}

/**
 How `ssh` connects to a machine by itself: the managed key and host-key file
 as `gcloud compute ssh --plain` is handed them, the host key under the name
 `gcloud` records it by (`compute.<instance number>`, `ssh_utils.HostKeyAlias`
 in the Google Cloud SDK), and the IAP tunnel as `ProxyCommand` or the external
 address.

 @param target - resolved machine

 @param name - VM name without the mvm- prefix

 @returns the way, or nothing when the listing named no instance number, or no
 external address for a route that needs one
 */
function directWay({
  target,
  name,
}: {
  readonly target: GcloudTarget;
  readonly name: string;
},): GcloudSshWay | undefined {
  /**
   Machine read from the listing.
   */
  const { machine, } = target;
  if (machine.instanceId === undefined)
    return undefined;
  /**
   Name the machine's host key is recorded under.
   */
  const alias = `compute.${machine.instanceId}`;
  /**
   How the bytes reach the machine.
   */
  const route: readonly string[] = [];
  /**
   Options of the route.
   */
  let routeOptions = route;
  if (target.route === 'iap-nat') {
    /**
     The tunnel's command, each word quoted for the shell and each `%` doubled so
     OpenSSH expands nothing in it.
     */
    const proxy = shellLineFromWords({
      osFamily: 'linux',
      words: [
        ...gcloudCommand(),
        'compute',
        'start-iap-tunnel',
        `${VM_PREFIX}${name}`,
        '22',
        '--listen-on-stdin',
        `--zone=${machine.zone}`,
        ...target.project
          .projectArgs,
        '--verbosity=warning',
      ],
    },)
      .replaceAll(
        '%',
        '%%',
      );
    routeOptions = [
      '-o',
      `ProxyCommand=${proxy}`,
      '-o',
      'ProxyUseFdpass=no',
    ];
  }
  else {
    if (machine.externalAddress === undefined)
      return undefined;
    routeOptions = [
      '-o',
      `HostName=${machine.externalAddress}`,
    ];
  }
  return {
    destination: `${gcloudGuestAccountOf(machine.labels,)}@${alias}`,
    options: [
      ...gcloudOpenSshOptionTokens({
        keyPath: gcloudPrivateKeyPath(),
        knownHostsPath: gcloudKnownHostsPath(),
      },),
      ...routeOptions,
    ],
  };
}

//endregion Ways to a machine

//region Opening, asking and ending a kept connection

/**
 Whether a path holds anything.

 @param path - path to look at

 @returns whether it does
 */
async function standsAt(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error: unknown) {
    tagged({
      tag: standsAt.name,
      l,
    },)
      .debug(`nothing stands at ${path}: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Asks the kept connection to run `true`.

 @param folder - folder of the sockets

 @param socket - the connection's socket

 @returns `alive`; `full` when the server would open no more sessions on it;
 `dead` when no answer came
 */
async function askKeptConnection({
  folder,
  socket,
}: {
  readonly folder: string;
  readonly socket: string;
},): Promise<'alive' | 'dead' | 'full'> {
  /**
   What the `true` answered.
   */
  const {
    answer,
    messages,
  } = await runSshKeepingItsMessagesApart({
    args: [
      ...keptOptions(socket,),
      '-T',
      KEPT_DESTINATION,
      '--',
      'true',
    ],
    deadlineMs: PROBE_TIMEOUT_MS,
    folder,
    forwardStdin: false,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return 'alive';
  return messages.includes(SESSION_REFUSED_MARKER,) ? 'full' : 'dead';
}

/**
 Tells the process behind one socket to end, and removes the socket.

 @param socket - the connection's socket

 @param operation - `stop` takes no new call and lets running ones finish;
 `exit` ends them too
 */
async function endKeptConnection({
  socket,
  operation,
}: {
  readonly socket: string;
  readonly operation: 'exit' | 'stop';
},): Promise<void> {
  /**
   What `ssh -O` answered; a connection already gone answers a failure.
   */
  const answer = await runClient({
    args: [
      '-F',
      '/dev/null',
      '-o',
      `ControlPath=${socket}`,
      '-O',
      operation,
      KEPT_DESTINATION,
    ],
    deadlineMs: PROBE_TIMEOUT_MS,
    forwardStdin: false,
    program: 'ssh',
  },);
  tagged({
    tag: endKeptConnection.name,
    l,
  },)
    .debug(`ssh -O ${operation} exited ${String(answer.status,)}`,);
  await rm(
    socket,
    { force: true, },
  );
}

/**
 Ends every kept connection whose socket carries one machine's name.

 @param name - VM name without the mvm- prefix
 */
async function endConnectionsOf(name: string,): Promise<void> {
  /**
   Folder of the sockets, when one can be used.
   */
  const folder = await gcloudSocketFolder();
  if (folder === undefined)
    return;
  /**
   Start of every socket name of this machine.
   */
  const prefix = gcloudSocketNamePrefix(name,);
  await Promise.all((await readdir(folder,))
    .filter(function ofThisMachine(entry,) {
      return entry.startsWith(prefix,);
    },)
    .map(async function end(entry,) {
      await endKeptConnection({
        operation: 'exit',
        socket: join(
          folder,
          entry,
        ),
      },);
    },),);
}

/**
 Ends at once every kept connection to one machine, as a destroy does.

 @param name - VM name without the mvm- prefix

 @example
 ```ts
 await closeGcloudConnections({ name: 'dev-01' });
 ```
 */
export async function closeGcloudConnections({ name, }: { readonly name: string; },): Promise<void> {
  try {
    await endConnectionsOf(name,);
  }
  catch (error: unknown) {
    tagged({
      tag: closeGcloudConnections.name,
      l,
    },)
      .warn(`a kept connection to ${name} was not ended and ends by itself: ${caughtValueText(error,)}`,);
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
  await using file = await open(
    path,
    'wx+',
    0o600,
  );
  await rm(path,);
  /**
   How the opener ended.
   */
  const ended = await new Promise<{
    readonly status?: number;
    readonly timedOut: boolean;
  }>(function run(
    resolve,
    reject,
  ) {
    /**
     The opener, leader of its own session.
     */
    const child = spawnChild(
      executable,
      [
        ...leading,
        ...args,
      ],
      {
        detached: true,
        env: sshEnvironment(),
        stdio: [
          'ignore',
          'ignore',
          file.fd,
        ],
      },
    );
    /**
     Whether the deadline or an interrupt ended the opener.
     */
    const state = { timedOut: false, };
    /**
     Ends the opener's whole session.
     */
    function endSession(): void {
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
     Passes an interrupt on to the opener, which its own session keeps from it,
     then lets it end this process as it would have.

     @param signal - signal that arrived
     */
    function onSignal(signal: NodeJS.Signals,): void {
      endSession();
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
        endSession();
      },
      READY_PROBE_TIMEOUT_MS,
    );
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
    }
    process.on(
      'SIGINT',
      onSignal,
    );
    process.on(
      'SIGTERM',
      onSignal,
    );
    child.once(
      'error',
      function failed(error,) {
        forget();
        reject(isMissingExecutable(error,)
          ? new ExecutableNotFoundError({
            cause: error,
            executable,
            remedy: GCLOUD_REMEDY,
          },)
          : error,);
      },
    );
    child.once(
      'exit',
      function exited(code,) {
        forget();
        resolve({
          ...((code === null) ? {} : { status: code, }),
          timedOut: state.timedOut,
        },);
      },
    );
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
    stderr: bytes.toString('utf8',),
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
 */
async function openKeptConnection({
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
  for (;;) {
    /**
     What one attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time so a not-ready answer can be waited out
    const answer = await runConnectionOpener({
      args: [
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
    if (!isIapNotReadyFailure(maskGcloudText({
      project,
      text: answer.stderr,
    },)
      .toLowerCase(),)
      || ((Date.now() - startedAt) >= GCLOUD_SSH_READY_TIMEOUT_MS)) {
      return answer;
    }
    rl.info(`waiting for Google Cloud machine ${VM_PREFIX}${name} to register for IAP before running its command`);
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval while IAP lacks the fresh instance
    await wait(gcloudSshReadyPollMs(),);
  }
}

//endregion Opening, asking and ending a kept connection

//region One call

/**
 Runs one `ssh` or `scp` call on a machine, over the kept connection when there
 is or can be one.

 @param name - VM name without the mvm- prefix

 @param program - which program carries the call

 @param operands - words after the options, given the destination to name

 @param deadlineMs - milliseconds the call may run

 @param forwardStdin - whether it reads this process's own standard input

 @returns the call's answer, or that the caller goes through `gcloud` because no
 socket folder can be used or the listing lacks what a connection needs

 @example
 ```ts
 const outcome = await runOnGcloudMachine({
   deadlineMs: 60_000,
   forwardStdin: false,
   name: 'dev-01',
   operands: (destination) => [destination, '--', 'true'],
   program: 'ssh',
 });
 ```
 */
export async function runOnGcloudMachine({
  name,
  program,
  operands,
  deadlineMs,
  forwardStdin,
}: {
  readonly name: string;
  readonly program: 'scp' | 'ssh';
  readonly operands: (destination: string,) => readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
},): Promise<GcloudCallOutcome> {
  validateGcloudName(name,);
  /**
   Folder of the sockets, when one can be used.
   */
  const folder = await gcloudSocketFolder();
  if (folder === undefined) {
    return {
      kind: 'gcloud',
      target: await resolveGcloudTarget({ name, },),
    };
  }
  /**
   Socket a call to this machine travels.
   */
  const socket = await gcloudSocketPath({
    folder,
    name,
  },);
  /**
   Sends the call one way.

   @param way - options and destination

   @returns the answer and the client's own messages
   */
  async function send(way: GcloudSshWay,): Promise<{
    readonly answer: GcloudAnswer;
    readonly messages: string;
  }> {
    /**
     Words of the call.
     */
    const args = [
      ...way.options,
      ...((program === 'ssh') ? ['-T',] : []),
      ...operands(way.destination,),
    ];
    if (program === 'ssh') {
      return await runSshKeepingItsMessagesApart({
        args,
        deadlineMs,
        folder: folder ?? '',
        forwardStdin,
      },);
    }
    /**
     What `scp` answered; all of its standard error is the client's side.
     */
    const answer = await runClient({
      args,
      deadlineMs,
      forwardStdin,
      program,
    },);
    return {
      answer,
      messages: answer.stderr,
    };
  }
  /**
   Whether a kept connection stands and answers.
   */
  const standing = (await standsAt(socket,))
    ? await askKeptConnection({
      folder,
      socket,
    },)
    : 'none';
  if (standing === 'alive') {
    /**
     What the call over the kept connection answered.
     */
    const sent = await send({
      destination: KEPT_DESTINATION,
      options: keptOptions(socket,),
    },);
    if ((sent.answer
      .status === 0) || (!sent.messages
      .includes(SESSION_REFUSED_MARKER,))) {
      return {
        answer: sent.answer,
        kind: 'answer',
        project: '',
      };
    }
  }
  if (standing === 'dead') {
    await endKeptConnection({
      operation: 'stop',
      socket,
    },);
  }
  /**
   The machine, asked of Google Cloud.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   How `ssh` connects to it by itself.
   */
  const way = directWay({
    name,
    target,
  },);
  if (way === undefined) {
    return {
      kind: 'gcloud',
      target,
    };
  }
  /**
   Project id messages mask.
   */
  const project = target.project
    .id;
  if ((standing === 'none') || (standing === 'dead')) {
    /**
     What opening the connection answered.
     */
    const opened = await openKeptConnection({
      folder,
      name,
      project,
      socket,
      way,
    },);
    if (opened.timedOut || (opened.status !== 0)) {
      /**
       What the attempt said, masked.
       */
      const said = maskGcloudText({
        project,
        text: opened.stderr,
      },)
        .trim();
      // The connection has been waited for as long as `gcloud` would be.
      if (isIapNotReadyFailure(said.toLowerCase(),)) {
        return {
          answer: opened,
          kind: 'answer',
          project,
        };
      }
      // Nothing of the caller's has run, so the call goes on as it would
      // without a kept connection, and fails as `gcloud` says it does.
      tagged({
        tag: runOnGcloudMachine.name,
        l,
      },)
        .warn(`no connection to ${VM_PREFIX}${name} is kept, so this call makes its own through gcloud: ${said}`,);
      return {
        kind: 'gcloud',
        target,
      };
    }
    if (await standsAt(socket,)) {
      /**
       What the call over the new connection answered.
       */
      const sent = await send({
        destination: KEPT_DESTINATION,
        options: keptOptions(socket,),
      },);
      if ((sent.answer
        .status === 0) || (!sent.messages
        .includes(SESSION_REFUSED_MARKER,))) {
        return {
          answer: sent.answer,
          kind: 'answer',
          project,
        };
      }
    }
  }
  /**
   What a connection of this call's own answered.
   */
  const own = await send({
    destination: way.destination,
    options: [
      ...way.options,
      '-o',
      'ControlPath=none',
    ],
  },);
  return {
    answer: own.answer,
    kind: 'answer',
    project,
  };
}

//endregion One call
