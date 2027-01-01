/**
 A successful libvirt query says nothing about the memory limit inherited by QEMU.
 Check the owner of the listening socket before allocating a disk and at every
 define or start, including reconnects in a long-lived client (issue 7136).

 A daemon can leave at any moment of that check, as an idle one does, and then
 its socket, its process or its unit is missing. That says nothing about who
 would receive a guest, so mvm starts a daemon and checks again;
 `session-daemon-socket-listener.ts` tells that case from a listener that is
 there and fails the check.

 @module
 */

import {
  link,
  lstat,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { SESSION_DAEMON_UNIT, } from './config.ts';
import { GuestPlacementError, } from './guest-placement-error.ts';
import { probeDeadlineMs, } from './session-daemon-question.ts';
import { ensureSessionDaemon, } from './session-daemon.ts';
import { peerPid, } from './socket-peer-process.ts';
import { listenerHasLeft, } from './session-daemon-socket-listener.ts';
import { spawn, } from './spawn.ts';

//region Proving which daemon would receive a guest

/**
 Unit started by mvm through the user manager.
 */
const unit = `${SESSION_DAEMON_UNIT}.service`;

/**
 Read one field without relying on systemctl's output order.

 @param name - field requested from the user manager

 @param text - complete unit response

 @returns value or empty text for a missing field
 */
function field({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string;
},): string {
  /**
   Field boundary that keeps similarly named unit properties separate.
   */
  const prefix = `${name}=`;
  /**
   Matching property as reported by systemd.
   */
  const line = text.split('\n',)
    .find(function requested(row,) {
      return row.startsWith(prefix,);
    },);
  return line?.slice(prefix.length,) ?? '';
}

/**
 Marks an answer or socket listing that named no process ID.
 */
const NO_PROCESS_ID: unique symbol = Symbol('no process ID',);

/**
 Require one listener, one process and the filesystem inode of the pinned socket.
 The number printed beside the path by ss is the kernel socket ID.

 @param path - session socket the caller pinned

 @param inode - filesystem inode held for this invocation

 @returns PID of the process holding the listener, or {@link NO_PROCESS_ID} when ss names none

 @throws GuestPlacementError when the listener cannot be identified
 */
async function listenerPid({
  path,
  inode,
}: {
  readonly path: string;
  readonly inode: bigint;
},): Promise<string | typeof NO_PROCESS_ID> {
  /**
   One exact socket query, including the filesystem inode and owners.
   */
  const listing = await spawn({
    command: 'ss',
    args: [
      '--no-header',
      '--oneline',
      '--unix',
      '--listening',
      '--numeric',
      '--extended',
      '--processes',
      `src = ${path}`,
    ],
    deadlineMs: probeDeadlineMs(),
  },);
  if (listing.includes('\n',) || (!listing.startsWith('u_str ',))
    || (!listing.includes(` ${path} `,))
    || (!listing.includes(` ino:${String(inode,)} `,))) {
    throw new GuestPlacementError(`No unique listening process and inode could be verified for ${path}.`,);
  }
  if (!listing.includes('users:(',))
    return NO_PROCESS_ID;
  /**
   The process section follows the path in ss output.
   */
  const owner = listing.slice(listing.lastIndexOf('users:(',),);
  /**
   One listener may hold several descriptors for the same socket.
   */
  const pids = new Set<string>();
  for (const record of owner.split(',pid=',)
    .slice(1,)) {
    /**
     Process ID from the listener record.
     */
    const pid = record.slice(
      0,
      record.indexOf(',fd=',),
    );
    if (Number.isSafeInteger(Number(pid,),) && (Number(pid,) > 0)
      && (String(Number(pid,),) === pid))
      pids.add(pid,);
  }
  /**
   Process ID from the listener record.
   */
  const pid = Array.from(pids,)
    .at(0,);
  if ((pids.size !== 1) || (pid === undefined)) {
    throw new GuestPlacementError(`No unique listening process and inode could be verified for ${path}.`,);
  }
  return pid;
}

/**
 Ask the user manager about the dedicated unit without starting it.

 @param listener - what the kernel already established about the socket owner

 @returns current service properties

 @throws GuestPlacementError when the manager cannot confirm the unit
 */
async function unitProperties(listener: string,): Promise<string> {
  try {
    return await spawn({
      command: 'systemctl',
      args: [
        '--user',
        '--no-ask-password',
        'show',
        '--property=MainPID',
        '--property=ControlGroup',
        '--property=ActiveState',
        unit,
      ],
      deadlineMs: probeDeadlineMs(),
    },);
  }
  catch (error) {
    throw new GuestPlacementError(`${listener}. Cannot check ${unit}. ${String(error,)}`,);
  }
}

/**
 Verify the socket holder against the unit and the kernel, including when
 ExitType=cgroup keeps the unit active after its main daemon has gone.

 @param path - socket libvirt normally opens

 @param pinned - private hard link that cannot follow a replacement listener

 @throws GuestPlacementError when placement cannot be proved
 */
async function provePlacement({
  path,
  pinned,
}: {
  readonly path: string;
  readonly pinned: string;
},): Promise<void> {
  /**
   Metadata of the private name that virsh will open.
   */
  const socket = await lstat(
    pinned,
    { bigint: true, },
  );
  if (!socket.isSocket())
    throw new GuestPlacementError(`${path} is not a Unix socket.`,);
  /**
   Process ID ss named, or {@link NO_PROCESS_ID} when the kernel hid it from ss.
   */
  const named = await listenerPid({
    path,
    inode: socket.ino,
  },);
  /**
   Process ID from ss, or the peer the kernel names for a connection to the pinned socket.
   */
  const pid = named === NO_PROCESS_ID
    ? await peerPid({
      path,
      pinned,
    },)
    : named;
  /**
   Identity used to explain a placement refusal.
   */
  const where = named === NO_PROCESS_ID
    ? `Listener ${path} has PID ${pid}, the peer the kernel named for a connection to the pinned socket (SO_PEERCRED) because ss named no process`
    : `Listener ${path} has PID ${pid}`;
  /**
   Kernel membership of the actual socket owner.
   */
  const records = await readFile(
    `/proc/${pid}/cgroup`,
    'utf8',
  );
  /**
   The unified hierarchy is the line whose controller list is empty.
   */
  const group = records.split('\n',)
    .find(function unified(line,) {
      return line.startsWith('0::',);
    },)
    ?.slice('0::'.length,);
  /**
   The user manager's current view of the daemon.
   */
  const text = await unitProperties(`${where} in ${group ?? 'an unknown cgroup'}`,);
  /**
   A unit with surviving guests may have no main process.
   */
  const main = field({
    name: 'MainPID',
    text,
  },);
  /**
   The unit's cgroup includes the user slice selected by the manager.
   */
  const expected = field({
    name: 'ControlGroup',
    text,
  },);
  if ((field({
    name: 'ActiveState',
    text,
  },) !== 'active') || (main !== pid)
    || (!expected.startsWith('/',))
    || (expected === '/')
    || (group !== expected)) {
    throw new GuestPlacementError(
      `${where} in ${group ?? 'an unknown cgroup'}. ${unit} reports MainPID=${main} and ControlGroup=${expected}.`,
    );
  }
}

//endregion Proving which daemon would receive a guest

//region Pinning a socket for the lifetime of one operation

/**
 Listener checks one launch makes before it gives up, with the daemon asked for
 again, and started where none answers, before every check but the first.

 Basis: a daemon that reached its idle timeout leaves once, and the one started
 in its place cannot reach that timeout (two minutes) before the check that
 follows it. The second check answers that departure; the third allows for a
 daemon that still answered while it was leaving, so that nothing was started
 before the second. A daemon gone a third time is failing or being stopped,
 which another start does not mend.
 */
const LISTENER_CHECKS = 3;

/**
 A checked listener held for one operation.
 */
type PinnedListener = AsyncDisposable & { readonly uri: string; };

/**
 What a check found when no daemon was left to be judged.
 */
type DaemonGone = {
  /**
   What the check saw, for the message that gives up.
   */
  readonly gone: string;
};

/**
 Pins the listener at the public path and proves its placement, once.

 A hard link to the checked socket keeps a delayed virsh call from following a
 replacement at the public path. Keep the alias shorter than virtqemud-sock.

 @param path - socket libvirt normally opens

 @param runtime - session directory the alias is made in

 @returns the pinned listener, or what showed that the daemon is gone

 @throws GuestPlacementError when a listener is there and mvm cannot identify or pin it
 */
async function pinOnce({
  path,
  runtime,
}: {
  readonly path: string;
  readonly runtime: string;
},): Promise<DaemonGone | PinnedListener> {
  /**
   Logger scoped to the placement check.
   */
  const rl = tagged({ tag: pinOnce.name, },);
  /**
   Private directory in the same runtime filesystem.
   */
  const folder = await mkdtemp(join(
    runtime,
    'mvm-',
  ),);
  /**
   Short socket name valid for this operation.
   */
  const pinned = join(
    folder,
    's',
  );
  /**
   Removes the alias and its directory.
   */
  async function unpin(): Promise<void> {
    await rm(
      folder,
      { recursive: true, },
    );
  }
  try {
    await link(
      path,
      pinned,
    );
  }
  catch (error) {
    await unpin();
    rl.debug(String(error,),);
    // No name at the public path: the daemon removed its socket as it left, or none has run.
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return { gone: String(error,), };
    throw new GuestPlacementError(`Could not verify ${path}. ${String(error,)}`,);
  }
  try {
    await provePlacement({
      path,
      pinned,
    },);
  }
  catch (error) {
    rl.debug(String(error,),);
    /**
     Whether the daemon left during the proof, which then says nothing about it.
     */
    const left = await listenerHasLeft(pinned,);
    await unpin();
    if (left)
      return { gone: String(error,), };
    if (error instanceof GuestPlacementError)
      throw error;
    throw new GuestPlacementError(`Could not verify ${path}. ${String(error,)}`,);
  }
  return {
    uri: `qemu+unix:///session?socket=${encodeURIComponent(pinned,)}`,
    [Symbol.asyncDispose]: unpin,
  };
}

/**
 Pins the session daemon's listener after proving where it runs, starting the
 daemon again when it left during the check, up to {@link LISTENER_CHECKS}
 checks. A listener that is there and fails the proof is refused at once.

 @returns explicit connection URI and cleanup owned by this call

 @throws GuestPlacementError when mvm cannot identify or pin the listener, or the daemon was gone at every check

 @throws {@link SessionDaemonStartError} when a daemon that left could not be started again

 @example
 ```ts
 await using connection = await pinGuestListener();
 ```
 */
export async function pinGuestListener(): Promise<PinnedListener> {
  /**
   Session directory shared by libvirt and its clients.
   */
  const runtime = process.env
    .XDG_RUNTIME_DIR;
  if ((runtime === undefined) || (!isAbsolute(runtime,)))
    throw new GuestPlacementError('XDG_RUNTIME_DIR does not name an absolute session directory.',);
  /**
   The public name as reported by virtqemud.
   */
  const path = join(
    runtime,
    'libvirt',
    'virtqemud-sock',
  );
  /**
   What each check that found no daemon saw.
   */
  const departures: string[] = [];
  while (departures.length < LISTENER_CHECKS) {
    if (departures.length > 0) {
      // oxlint-disable-next-line no-await-in-loop -- the daemon has to answer before the next check
      await ensureSessionDaemon({ force: true, },);
    }
    /**
     What this check found.
     */
    // oxlint-disable-next-line no-await-in-loop -- each check follows the one that found no daemon
    const found = await pinOnce({
      path,
      runtime,
    },);
    if ('uri' in found)
      return found;
    departures.push(found.gone,);
  }
  throw new GuestPlacementError(
    `The session daemon did not stay to be checked: the listener at ${path} was gone in each of ${String(LISTENER_CHECKS,)} checks, and before each check after the first mvm asked libvirt again and started ${unit} again where nothing answered. The last check saw: ${departures.at(-1,) ?? ''} Read journalctl --user-unit=${unit} for why it leaves.`,
  );
}

/**
 Refuse an unsafe placement before the caller writes any files for the new VM.

 @throws GuestPlacementError when the daemon answering the probe is outside the unit

 @example
 ```ts
 await checkGuestPlacement();
 ```
 */
export async function checkGuestPlacement(): Promise<void> {
  await ensureSessionDaemon();
  /**
   Release the preflight link before building the disk.
   */
  await using listener = await pinGuestListener();
  /**
   Logger scoped to the placement check.
   */
  const rl = tagged({ tag: checkGuestPlacement.name, },);
  rl.debug(`verified guest placement for ${listener.uri}`,);
}

//endregion Pinning a socket for the lifetime of one operation
