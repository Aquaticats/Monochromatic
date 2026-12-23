/**
 A successful libvirt query says nothing about the memory limit inherited by QEMU.
 Check the owner of the listening socket before allocating a disk and at every
 define or start, including reconnects in a long-lived client (issue 7136).

 @module
 */

import {
  link,
  lstat,
  mkdtemp,
  readFile,
  readlink,
  rm,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { SESSION_DAEMON_UNIT, } from './config.ts';
import { DAEMON_NAME, } from './libvirt-session-policy/unit.ts';
import { PROBE_DEADLINE_MS, } from './session-daemon-question.ts';
import { ensureSessionDaemon, } from './session-daemon.ts';
import { spawn, } from './spawn.ts';

//region Proving which daemon would receive a guest

/**
 Unit started by mvm through the user manager.
 */
const unit = `${SESSION_DAEMON_UNIT}.service`;

/**
 A refusal to make a new guest depend on an unverified command's lifetime.
 */
class GuestPlacementError extends Error {
  /**
   @param reason - evidence missing or inconsistent for this launch
   */
  constructor(reason: string,) {
    super([
      `Cannot safely start a libvirt guest. ${reason}`,
      `The listener must belong to ${unit}. Another job's limit or cleanup could kill the guest.`,
      'Keep existing guests running. Use mvm --backend libvirt list to inspect them, and destroy only your own guests.',
      `Check systemctl --user status ${unit} and ss --unix --listening --processes.`,
      'Use the account’s normal user session with systemd and iproute2 available.',
      'Let the conflicting daemon exit when its guests finish, then retry. Do not stop another session’s daemon.',
    ].join('\n',),);
    this.name = 'GuestPlacementError';
  }
}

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
 What `ss` said about the process holding the pinned socket.

 `hidden` means the kernel refused to let `ss` read the holder's process
 descriptors, as Yama's `ptrace_scope` does for a daemon another process or
 service manager started; the unit's main process is then checked instead.
 */
type ListenerOwner =
  | {
    readonly kind: 'pid';
    readonly pid: string;
  }
  | {
    readonly kind: 'hidden';
  };

/**
 Require one listener, one process and the filesystem inode of the pinned socket.
 The number printed beside the path by ss is the kernel socket ID.

 @param path - session socket the caller pinned

 @param inode - filesystem inode held for this invocation

 @returns PID from the listener record, or `hidden` when the kernel hides it

 @throws GuestPlacementError when the listener cannot be identified
 */
async function listenerOwner({
  path,
  inode,
}: {
  readonly path: string;
  readonly inode: bigint;
},): Promise<ListenerOwner> {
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
    deadlineMs: PROBE_DEADLINE_MS,
  },);
  if (listing.includes('\n',) || (!listing.startsWith('u_str ',))
    || (!listing.includes(` ${path} `,))
    || (!listing.includes(` ino:${String(inode,)} `,))) {
    throw new GuestPlacementError(`No unique listening process and inode could be verified for ${path}.`,);
  }
  if (!listing.includes('users:(',))
    return { kind: 'hidden', };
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
  return {
    kind: 'pid',
    pid,
  };
}

/**
 Whether the kernel refuses to read one process's descriptor links.

 @param pid - process whose descriptors are probed

 @returns whether reading a descriptor link failed for lack of permission
 */
async function descriptorsHidden(pid: string,): Promise<boolean> {
  try {
    await readlink(`/proc/${pid}/fd/0`,);
    return false;
  }
  catch (error) {
    return (Error.isError(error,)
      && (('code' in error) && ((error.code === 'EACCES') || (error.code === 'EPERM'))));
  }
}

/**
 Checks a hidden listener's process against the unit's active main process.

 @param path - session socket the caller pinned

 @param main - MainPID the unit reports

 @throws GuestPlacementError when the main process is not the hidden daemon
 */
async function hiddenDaemonPid({
  main,
  path,
}: {
  readonly main: string;
  readonly path: string;
},): Promise<void> {
  if ((!Number.isSafeInteger(Number(main,),)) || (Number(main,) <= 0)
    || (String(Number(main,),) !== main)) {
    throw new GuestPlacementError(`No listener owner was visible for ${path} and ${unit} reports MainPID=${main}.`,);
  }
  /**
   Command name of the unit's main process.
   */
  const command = (await readFile(`/proc/${main}/comm`, 'utf8',)).trim();
  if ((command !== DAEMON_NAME) || (!(await descriptorsHidden(main,)))) {
    throw new GuestPlacementError(`The listener owner of ${path} is not visible and ${unit} MainPID=${main} is ${command} rather than the hidden ${DAEMON_NAME}.`,);
  }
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
      deadlineMs: PROBE_DEADLINE_MS,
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
   What ss reported about the process holding the pinned socket.
   */
  const owner = await listenerOwner({
    path,
    inode: socket.ino,
  },);
  /**
   The user manager's current view of the daemon.
   */
  const text = await unitProperties(
    owner.kind === 'pid'
      ? `Listener ${path} has PID ${owner.pid}`
      : `Listener ${path} has an unreadable owner`,
  );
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
  /**
   Process ID from the listener record, or the unit's verified hidden daemon.
   */
  let pid: string;
  if (owner.kind === 'pid') {
    pid = owner.pid;
  }
  else {
    await hiddenDaemonPid({
      main,
      path,
    },);
    pid = main;
  }
  /**
   Identity used to explain a placement refusal.
   */
  const where = `Listener ${path} has PID ${pid}`;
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
 A hard link to the checked socket keeps a delayed virsh call from following a
 replacement at the public path. Keep the alias shorter than virtqemud-sock.

 @returns explicit connection URI and cleanup owned by this call

 @throws GuestPlacementError when mvm cannot identify or pin the listener

 @example
 ```ts
 await using connection = await pinGuestListener();
 ```
 */
export async function pinGuestListener(): Promise<AsyncDisposable & { readonly uri: string }> {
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
  try {
    await link(
      path,
      pinned,
    );
    await provePlacement({
      path,
      pinned,
    },);
    return {
      uri: `qemu+unix:///session?socket=${encodeURIComponent(pinned,)}`,
      async [Symbol.asyncDispose](): Promise<void> {
        await rm(
          folder,
          { recursive: true, },
        );
      },
    };
  }
  catch (error) {
    await rm(
      folder,
      { recursive: true, },
    );
    if (error instanceof GuestPlacementError)
      throw error;
    /**
     Logger scoped to the placement check.
     */
    const rl = tagged({ tag: pinGuestListener.name, },);
    rl.debug(String(error,),);
    throw new GuestPlacementError(`Could not verify ${path}. ${String(error,)}`,);
  }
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
