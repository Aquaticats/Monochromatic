/**
 Asks the kernel which process is the peer of a connection to a pinned Unix
 socket, because a guarded user namespace hides other processes' descriptors
 from `ss --processes`.

 Node has no `SO_PEERCRED` call. The repository has no existing helper for peer
 credentials, so the query uses the standard library of `python3 -I -c`: it
 needs no build artifact, closes the connection at once, and sends no libvirt
 request, so it cannot start a daemon.

 @module
 */

import { GuestPlacementError, } from './guest-placement-error.ts';
import { PROBE_DEADLINE_MS, } from './session-daemon-question.ts';
import { spawn, } from './spawn.ts';
import { ExecutableNotFoundError, } from './spawn-errors.ts';

//region Asking the kernel for the peer process

/**
 Python program that reads SO_PEERCRED on one immediate connection to the pinned
 socket. The `with` block closes the connection before anything is printed and
 no libvirt request is sent, so the daemon is never started by this query.
 */
const PEER_CREDENTIALS_QUERY = [
  'import socket, struct, sys',
  'with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as connection:',
  '    connection.connect(sys.argv[1])',
  '    credentials = connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12)',
  'print(struct.unpack("3i", credentials)[0])',
].join('\n',);

/**
 Checks that helper output is one positive safe integer written as decimal text.

 @param text - trimmed helper output

 @returns whether the text is a process ID
 */
function isPid(text: string,): boolean {
  /**
   Number the text names.
   */
  const value = Number(text,);
  return Number.isSafeInteger(value,)
    && (value > 0)
    && (String(value,) === text);
}

/**
 Runs the peer helper once and returns its trimmed output.
 The helper is `python3 -I -c`, so user site packages and `PYTHON*` variables do
 not change what runs.

 @param path - session socket named in the refusal

 @param pinned - private hard link connected to

 @returns trimmed output written by the helper

 @throws GuestPlacementError when the helper is missing or gives no answer
 */
async function peerAnswer({
  path,
  pinned,
}: {
  readonly path: string;
  readonly pinned: string;
},): Promise<string> {
  try {
    return await spawn({
      command: 'python3',
      args: [
        '-I',
        '-c',
        PEER_CREDENTIALS_QUERY,
        pinned,
      ],
      deadlineMs: PROBE_DEADLINE_MS,
    },);
  }
  catch (error) {
    if (error instanceof ExecutableNotFoundError) {
      throw new GuestPlacementError(
        `ss named no process for ${path}. mvm asked the kernel for the peer process of a connection to ${pinned} (SO_PEERCRED) through python3 -I -c, and python3 is not available on PATH. Install python3, or run from the account's normal user session where ss --processes can name the listener. ${String(error,)}`,
      );
    }
    throw new GuestPlacementError(
      `ss named no process for ${path}. mvm asked the kernel for the peer process of a connection to ${pinned} (SO_PEERCRED) through python3 -I -c and got no answer. ${String(error,)}`,
    );
  }
}

/**
 Asks the kernel for the peer process of one connection to the pinned socket.

 @param path - session socket named in the refusal

 @param pinned - private hard link connected to

 @returns PID the kernel names for the peer process

 @throws GuestPlacementError when the helper is missing, fails, or names no PID
 */
async function askPeerPid({
  path,
  pinned,
}: {
  readonly path: string;
  readonly pinned: string;
},): Promise<string> {
  /**
   Trimmed output of the peer helper.
   */
  const answer = await peerAnswer({
    path,
    pinned,
  },);
  if (!isPid(answer,)) {
    throw new GuestPlacementError(
      `ss named no process for ${path}. mvm asked the kernel for the peer process of a connection to ${pinned} (SO_PEERCRED) through python3 -I -c and got no process ID: ${JSON.stringify(answer,)}.`,
    );
  }
  return answer;
}

/**
 Asks the kernel twice for the peer process of a connection to the pinned socket
 and requires one unchanged answer. Two connections catch a listener that changed
 between questions.

 @param path - session socket named in the refusal

 @param pinned - private hard link connected to

 @returns PID both answers named

 @throws GuestPlacementError when no process answers or the two answers differ

 @example
 ```ts
 await peerPid({ path: '/run/user/1000/libvirt/virtqemud-sock', pinned: '/run/user/1000/mvm-abc/s' });
 ```
 */
export async function peerPid({
  path,
  pinned,
}: {
  readonly path: string;
  readonly pinned: string;
},): Promise<string> {
  /**
   First peer process the kernel names.
   */
  const first = await askPeerPid({
    path,
    pinned,
  },);
  /**
   Second peer process the kernel names.
   */
  const second = await askPeerPid({
    path,
    pinned,
  },);
  if (first !== second) {
    throw new GuestPlacementError(
      `ss named no process for ${path}. mvm asked the kernel for the peer process of two connections to ${pinned} (SO_PEERCRED) and got different PIDs: ${first} then ${second}.`,
    );
  }
  return first;
}

//endregion Asking the kernel for the peer process
