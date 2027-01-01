/**
 Carrying calls to one machine over a single SSH connection that stays open for a
 while.

 A call that starts from nothing asks Google Cloud for the project, the zones and
 the machines, then has `gcloud compute ssh` ask for the instance again, start
 the IAP tunnel and shake hands. The first call here does the asking once, opens
 one connection with OpenSSH's `ControlMaster` and `ControlPersist`
 (`man ssh_config`), with `gcloud compute start-iap-tunnel --listen-on-stdin` as
 its `ProxyCommand` (`gcloud compute start-iap-tunnel --help`), and later calls
 travel it without asking anything.

 A command is sent once. Before it is sent, a `true` on the kept connection shows
 that the machine still answers; a connection that does not is stopped and made
 anew. The client that sends the command has no way of connecting by itself (its
 `ProxyCommand` is `false`), so a connection lost under it fails the call instead
 of running the command again. The one command sent a second time is one that
 never reached the server, by the client's own words: `sshd` refused it a
 session, or the socket took no client, as when another call stopped the
 connection meanwhile. It then travels a connection of its own.

 The files of this connection use each other in this order, no one an earlier
 one: `kept-ssh-connection-socket.ts`, `-way.ts`, `-client.ts`, `-master.ts`,
 `-scope.ts`, `-opener.ts`, then this file.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { isIapNotReadyFailure, } from './iap-not-ready-retry.ts';
import {
  runClient,
  runSshKeepingItsMessagesApart,
  withoutDebugLines,
} from './kept-ssh-connection-client.ts';
import {
  askKeptConnection,
  endKeptConnection,
  standsAt,
  wasNeverSent,
} from './kept-ssh-connection-master.ts';
import { openKeptConnection, } from './kept-ssh-connection-opener.ts';
import {
  gcloudSocketFolder,
  gcloudSocketPath,
  NO_SOCKET_FOLDER,
} from './kept-ssh-connection-socket.ts';
import {
  directWay,
  type GcloudSshWay,
  KEPT_DESTINATION,
  keptOptions,
  NO_DIRECT_WAY,
} from './kept-ssh-connection-way.ts';
import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

export { closeGcloudConnections, } from './kept-ssh-connection-master.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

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

/**
 One `ssh` or `scp` call, apart from the way it travels.
 */
type Call = {
  readonly folder: string;
  readonly program: 'scp' | 'ssh';
  readonly operands: (destination: string,) => readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
  readonly input?: string;
};

/**
 Sends the call one way.

 @param call - the call

 @param way - options and destination

 @returns the answer and the client's own messages
 */
async function send({
  call,
  way,
}: {
  readonly call: Call;
  readonly way: GcloudSshWay;
},): Promise<{
  readonly answer: GcloudAnswer;
  readonly messages: string;
}> {
  /**
   Words of the call.
   */
  const args = [
    ...way.options,
    ...((call.program === 'ssh') ? ['-T',] : []),
    ...call.operands(way.destination,),
  ];
  if (call.program === 'ssh') {
    return await runSshKeepingItsMessagesApart({
      args,
      deadlineMs: call.deadlineMs,
      folder: call.folder,
      forwardStdin: call.forwardStdin,
      ...(call.input === undefined ? {} : { input: call.input, }),
    },);
  }
  /**
   What `scp` answered; all of its standard error is the client's side.
   */
  const answer = await runClient({
    args,
    deadlineMs: call.deadlineMs,
    forwardStdin: call.forwardStdin,
    ...(call.input === undefined ? {} : { input: call.input, }),
    program: call.program,
  },);
  return {
    answer: {
      ...answer,
      stderr: withoutDebugLines(answer.stderr,),
    },
    messages: answer.stderr,
  };
}

/**
 Returned when the kept connection did not take the call, which then never
 started.
 */
const NOT_TAKEN: unique symbol = Symbol('sshd refused another session, so nothing ran',);

/**
 Sends the call over the kept connection.

 @param call - the call

 @param socket - the connection's socket

 @returns the call's answer, or {@link NOT_TAKEN} when it never reached the
 server
 */
async function sendOverKept({
  call,
  socket,
}: {
  readonly call: Call;
  readonly socket: string;
},): Promise<GcloudAnswer | typeof NOT_TAKEN> {
  /**
   What the call over the kept connection answered.
   */
  const {
    answer,
    messages,
  } = await send({
    call,
    way: {
      destination: KEPT_DESTINATION,
      options: keptOptions(socket,),
    },
  },);
  return ((answer.status !== 0) && wasNeverSent(messages,)) ? NOT_TAKEN : answer;
}

/**
 What a connection that would not open means for the call.

 @param opened - what the attempt answered

 @param target - resolved machine

 @param name - VM name without the mvm- prefix

 @returns the attempt's answer when IAP never came to know the machine, else that
 the caller goes through `gcloud`
 */
function unopened({
  opened,
  target,
  name,
}: {
  readonly opened: GcloudAnswer;
  readonly target: GcloudTarget;
  readonly name: string;
},): GcloudCallOutcome {
  /**
   What the attempt said, masked.
   */
  const said = maskGcloudText({
    project: target.project
      .id,
    text: opened.stderr,
  },)
    .trim();
  // The connection has been waited for as long as `gcloud` would be. The words are matched in the stream itself:
  // `said` leaves the middle of a long one out.
  if (isIapNotReadyFailure(opened.stderr
    .toLowerCase(),)) {
    return {
      answer: opened,
      kind: 'answer',
      project: target.project
        .id,
    };
  }
  // Nothing of the caller's has run, so the call goes on as it would without a
  // kept connection, and fails as `gcloud` says it does.
  tagged({
    tag: unopened.name,
    l,
  },)
    .warn(`no connection to ${VM_PREFIX}${name} is kept, so this call makes its own through gcloud: ${said}`,);
  return {
    kind: 'gcloud',
    target,
  };
}

/**
 Runs one `ssh` or `scp` call on a machine, over the kept connection when there
 is or can be one.

 @param name - VM name without the mvm- prefix

 @param program - which program carries the call

 @param operands - words after the options, given the destination to name

 @param deadlineMs - milliseconds the call may run

 @param forwardStdin - whether it reads this process's own standard input

 @param input - text handed to its standard input, when any

 @returns the call's answer, or that the caller goes through `gcloud` because no
 connection can be kept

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
  input,
  target: givenTarget,
}: {
  readonly name: string;
  readonly program: 'scp' | 'ssh';
  readonly operands: (destination: string,) => readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
  readonly input?: string;
  readonly target?: GcloudTarget;
},): Promise<GcloudCallOutcome> {
  /**
   Folder of the sockets, when one can be used.
   */
  const folder = await gcloudSocketFolder();
  if (folder === NO_SOCKET_FOLDER) {
    return {
      kind: 'gcloud',
      target: givenTarget ?? await resolveGcloudTarget({ name, },),
    };
  }
  /**
   The call.
   */
  const call: Call = {
    deadlineMs,
    folder,
    forwardStdin,
    ...(input === undefined ? {} : { input, }),
    operands,
    program,
  };
  /**
   Socket a call to this machine travels.
   */
  const socket = await gcloudSocketPath({
    folder,
    name,
  },);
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
     What the call over the standing connection answered.
     */
    const taken = await sendOverKept({
      call,
      socket,
    },);
    if (taken !== NOT_TAKEN) {
      return {
        answer: taken,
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
  const target = givenTarget ?? await resolveGcloudTarget({ name, },);
  /**
   How `ssh` connects to it by itself.
   */
  const way = await directWay({
    name,
    target,
  },);
  if (way === NO_DIRECT_WAY) {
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
      socket,
      way,
    },);
    if (opened.timedOut || (opened.status !== 0)) {
      return unopened({
        name,
        opened,
        target,
      },);
    }
    if (await standsAt(socket,)) {
      /**
       Fallback line the tunnel process wrote when it let gcloud make the
       tunnel, shown to the caller.
       */
      const fallbackLine = opened.stderr
        .split('\n',)
        .find(function namesFallback(line,) {
          return line.includes('mvm\'s own IAP tunnel could not connect',);
        },);
      if (fallbackLine !== undefined) {
        tagged({
          tag: runOnGcloudMachine.name,
          l,
        },)
          .warn(maskGcloudText({
            project,
            text: fallbackLine.trim(),
          },),);
      }
      /**
       What the call over the new connection answered.
       */
      const taken = await sendOverKept({
        call,
        socket,
      },);
      if (taken !== NOT_TAKEN) {
        return {
          answer: taken,
          kind: 'answer',
          project,
        };
      }
    }
  }
  /**
   What a connection of this call's own answered.
   */
  const { answer, } = await send({
    call,
    way: {
      destination: way.destination,
      options: [
        ...way.options,
        '-o',
        'ControlPath=none',
      ],
    },
  },);
  return {
    answer,
    kind: 'answer',
    project,
  };
}
