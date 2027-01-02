/**
 Using a macOS or Windows for Arm machine a note names: finding its address,
 loopback port and key, then running commands and copying files through SSH
 with the machine's own key.

 @module
 */

import { readFile, } from 'node:fs/promises';

import type { ExecResult, } from '../../exec.ts';
import type { HostNote, } from '../hosts/index.ts';
import { macAddressFor, } from './utm-bundle.ts';
import {
  macosGuestAddressFromLease,
  windowsGuestLoopback,
  windowsGuestPortFor,
} from './mac-guest-address.ts';
import { macGuestKindOfNote, } from './mac-guest-note-kind.ts';
import { macMachineKeyPath, } from './mac-guest-secrets.ts';
import type { MacGuestKind, } from './mac-guest-starter.ts';
import {
  macosGuestExec,
  macosGuestPullFile,
  macosGuestPushFile,
} from './macos-guest-ssh-commands.ts';
import {
  windowsGuestExec,
  windowsGuestPullFile,
  windowsGuestPushFile,
} from './windows-guest-ssh-commands.ts';

//region Address and key

/**
 Address, optional port and key path of a Mac starter machine named by a ready
 note.

 @param alias - SSH alias of the Mac

 @param note - note of the machine

 @param what - action name for the refusal

 @returns guest address, optional loopback port and local key path

 @throws Error when the note has no identifier or no address is known
 */
async function reachOf({
  alias,
  note,
  what,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly what: string;
},): Promise<{
  readonly address: string;
  readonly keyPath: string
  readonly kind: MacGuestKind
  readonly port?: number
}> {
  if (note.machineId === undefined) {
    throw new Error(`machine ${note.name} has no UTM identifier in its note, so nothing is ${what}`,);
  }
  /**
   Guest kind the note's folder names.
   */
  const kind = macGuestKindOfNote(note,);
  if (kind === 'none') {
    throw new Error(`the note of ${note.name} carries folder ${note.folder}, which names neither a macOS nor a Windows for Arm machine, so nothing is ${what}`,);
  }
  if (kind === 'windows') {
    return {
      address: windowsGuestLoopback(),
      keyPath: macMachineKeyPath({ uuid: note.machineId, },),
      kind,
      port: windowsGuestPortFor(note.machineId,),
    };
  }
  /**
   Address the Mac's lease file names for this machine's hardware address.
   */
  const address = await macosGuestAddressFromLease({
    alias,
    macAddress: macAddressFor(note.machineId,),
  },);
  if (address === '') {
    throw new Error(`the Mac's DHCP leases show no address for macOS machine ${note.name} (UTM ${note.machineId}) on host ${alias}, so nothing is ${what}`,);
  }
  return {
    address,
    keyPath: macMachineKeyPath({ uuid: note.machineId, },),
    kind,
  };
}

//endregion Address and key

//region Commands and files

/**
 Runs a command in a macOS or Windows for Arm machine named by a note.

 @param alias - Mac alias

 @param note - note of the machine

 @param standardInput - whether input is forwarded

 @param words - words to run

 @returns captured streams and exit code

 @example
 ```ts
 const result = await execMacNote();
 ```
 */
export async function execMacNote({
  alias,
  note,
  standardInput,
  startWhereRunWorked,
  words,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly standardInput?: 'end' | 'forward';
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Address, key and port of the guest.
   */
  const reach = await reachOf({
    alias,
    note,
    what: 'run in it',
  },);
  if (reach.kind === 'windows') {
    return await windowsGuestExec({
      address: reach.address,
      alias,
      keyPath: reach.keyPath,
      port: reach.port ?? 0,
      ...(standardInput === undefined ? {} : { standardInput, }),
      words,
    },);
  }
  return await macosGuestExec({
    address: reach.address,
    alias,
    keyPath: reach.keyPath,
    ...(standardInput === undefined ? {} : { standardInput, }),
    ...(startWhereRunWorked === undefined ? {} : { startWhereRunWorked, }),
    words,
  },);
}

/**
 Pushes a local file into a macOS or Windows for Arm machine named by a note.

 @param alias - Mac alias

 @param guestPath - guest destination path

 @param hostPath - host source path

 @param note - note of the machine

 @returns the guest path

 @example
 ```ts
 const result = await pushMacNote();
 ```
 */
export async function pushMacNote({
  alias,
  guestPath,
  hostPath,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly note: HostNote;
},): Promise<string> {
  /**
   Address, key and port of the guest.
   */
  const reach = await reachOf({
    alias,
    note,
    what: 'written into it',
  },);
  /**
   Local bytes to push.
   */
  const content = await readFile(hostPath,);
  if (reach.kind === 'windows') {
    return await windowsGuestPushFile({
      address: reach.address,
      alias,
      content,
      guestPath,
      keyPath: reach.keyPath,
      port: reach.port ?? 0,
    },);
  }
  return await macosGuestPushFile({
    address: reach.address,
    alias,
    content,
    guestPath,
    keyPath: reach.keyPath,
  },);
}

/**
 Pulls a file out of a macOS or Windows for Arm machine named by a note.

 @param alias - Mac alias

 @param guestPath - guest source path

 @param note - note of the machine

 @returns its bytes

 @example
 ```ts
 const result = await pullMacNote();
 ```
 */
export async function pullMacNote({
  alias,
  guestPath,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly note: HostNote;
},): Promise<Buffer> {
  /**
   Address, key and port of the guest.
   */
  const reach = await reachOf({
    alias,
    note,
    what: 'read from it',
  },);
  if (reach.kind === 'windows') {
    return await windowsGuestPullFile({
      address: reach.address,
      alias,
      guestPath,
      keyPath: reach.keyPath,
      port: reach.port ?? 0,
    },);
  }
  return await macosGuestPullFile({
    address: reach.address,
    alias,
    guestPath,
    keyPath: reach.keyPath,
  },);
}

//endregion Commands and files
