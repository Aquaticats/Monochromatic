/**
 Pushing one local file into a ready Hyper-V machine and pulling one out.
 */

import { readFile, } from 'node:fs/promises';

import { HYPER_V_GUEST_USER, } from './guest-user.ts';
import {
  HyperVRelayEndedError,
  runGuestSsh,
  sshConnectionFailedText,
} from './guest-ssh.ts';
import {
  guestAddressOf,
  machinePrivateKeyPath,
  readyNoteOf,
} from './machine-lookup.ts';
import {
  isWindowsMachineNote,
  runInMachine,
} from './machine-command.ts';
import { startRelay, } from './relay-session.ts';
import {
  windowsMachinePullFile,
  windowsMachinePushFile,
} from './windows-machine-host.ts';

/**
 Copies one local file into a ready machine through the relay.

 @param guestPath - destination path in the guest

 @param hostPath - local source path

 @param name - machine name

 @returns guest path the file was written to

 @example
 ```ts
 const guestPath = await hyperVPushFile({
   name: 'web-1',
   hostPath: './app.tar.gz',
   guestPath: '/tmp/app.tar.gz',
 });
 ```
 */
export async function hyperVPushFile({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  /**
   Host alias and ready note.
   */
  const {
    alias,
    note,
  } = await readyNoteOf({ name, },);
  if (isWindowsMachineNote(note,)) {
    if (note.state !== 'ready') {
      throw new Error(`machine ${name} on host ${alias} has an unfinished create note, so Windows cannot be reached yet`,);
    }
    return await windowsMachinePushFile({
      alias,
      guestPath,
      hostPath,
      name,
      note,
    },);
  }
  /**
   Local file bytes.
   */
  const bytes = await readFile(hostPath,);
  /**
   Parent folder of the guest path, when it has one.
   */
  const parent = guestPath.slice(
    0,
    guestPath.lastIndexOf('/',),
  );
  /**
   Shell line creating the parent folder and writing stdin to the file.
   */
  const quoted = `'${guestPath.replaceAll(
    "'",
    `'\\''`,
  )}'`;
  /**
   Shell line the guest reads.
   */
  const remoteCommand = (parent === '')
    ? `cat > ${quoted}`
    : `mkdir -p '${parent.replaceAll(
      "'",
      `'\\''`,
    )}' && cat > ${quoted}`;
  /**
   Guest address and location of the relay.
   */
  const guestAddress = await guestAddressOf({
    alias,
    folder: note.folder,
    name,
  },);
  /**
   Live relay to the guest.
   */
  await using relay = await startRelay({
    alias,
    guestAddress,
  },);
  /**
   What the guest SSH call answered.
   */
  const answer = await runGuestSsh({
    alias,
    guestTarget: `${HYPER_V_GUEST_USER}@${guestAddress}`,
    input: bytes,
    keyPath: machinePrivateKeyPath(name,),
    relay,
    remoteCommand,
  },);
  if ((!relay.alive()) || ((answer.exitCode === 255) && sshConnectionFailedText(answer.stderr
    .toString('utf8',)))) {
    throw new HyperVRelayEndedError({ name, },);
  }
  if (answer.exitCode !== 0) {
    throw new Error(`copying ${hostPath} into machine ${name} at ${guestPath} failed with status ${String(answer.exitCode,)}: ${answer.stderr
      .toString('utf8',)
      .trim()}`,);
  }
  return guestPath;
}

/**
 Pulls one file out of a ready machine through the relay.

 @param guestPath - source path in the guest

 @param name - machine name

 @returns file bytes

 @example
 ```ts
 const bytes = await hyperVPullFile({ name: 'web-1', guestPath: '/var/log/auth.log' });
 ```
 */
export async function hyperVPullFile({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   Host alias and ready note.
   */
  const {
    alias,
    note,
  } = await readyNoteOf({ name, },);
  if (isWindowsMachineNote(note,)) {
    if (note.state !== 'ready') {
      throw new Error(`machine ${name} on host ${alias} has an unfinished create note, so Windows cannot be reached yet`,);
    }
    return await windowsMachinePullFile({
      alias,
      guestPath,
      name,
      note,
    },);
  }
  /**
   Quoted guest path.
   */
  const quoted = `'${guestPath.replaceAll(
    "'",
    `'\\''`,
  )}'`;
  /**
   What the guest SSH call answered.
   */
  const answer = await runInMachine({
    alias,
    name,
    note,
    remoteCommand: `cat < ${quoted}`,
  },);
  if (answer.exitCode !== 0) {
    throw new Error(`reading ${guestPath} from machine ${name} failed with status ${String(answer.exitCode,)}: ${answer.stderr
      .toString('utf8',)
      .trim()}`,);
  }
  return answer.stdout;
}
