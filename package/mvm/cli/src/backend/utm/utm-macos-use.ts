/**
 Using a macOS machine a note names: finding its address in the Mac's leases by
 the hardware address derived from its UUID, then running commands and copying
 files through SSH with the machine's own key.

 @module
 */

import { readFile, } from 'node:fs/promises';

import type { ExecResult, } from '../../exec.ts';
import type { HostNote, } from '../hosts/index.ts';
import { macAddressFor, } from './utm-bundle.ts';
import { macosGuestAddressFromLease, } from './macos-guest-address.ts';
import { macosMachineKeyPath, } from './macos-guest-secrets.ts';
import {
  macosGuestExec,
  macosGuestPullFile,
  macosGuestPushFile,
} from './macos-guest-ssh-commands.ts';

//region Address and key

/**
 Address and key path of a macOS machine named by a ready note.
 
 @param alias - SSH alias of the Mac
 
 @param note - note of the machine
 
 @param what - action name for the refusal
 
 @returns guest address and local key path
 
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
}> {
  if (note.machineId === undefined) {
    throw new Error(`machine ${note.name} has no UTM identifier in its note, so nothing is ${what}`,);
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
    keyPath: macosMachineKeyPath({ uuid: note.machineId, },),
  };
}

//endregion Address and key

//region Commands and files

/**
 Runs a command in a macOS machine named by a note.
 
 @param alias - Mac alias
 
 @param note - note of the machine
 
 @param standardInput - whether input is forwarded
 
 @param words - words to run
 
 @returns captured streams and exit code

 @example
 ```ts
 const result = await execMacosNote();
 ```
 */
export async function execMacosNote({
  alias,
  note,
  standardInput,
  words,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Address and key of the guest.
   */
  const reach = await reachOf({
    alias,
    note,
    what: 'run in it',
  },);
  return await macosGuestExec({
    address: reach.address,
    alias,
    keyPath: reach.keyPath,
    ...(standardInput === undefined ? {} : { standardInput, }),
    words,
  },);
}

/**
 Pushes a local file into a macOS machine named by a note.
 
 @param alias - Mac alias
 
 @param guestPath - guest destination path
 
 @param hostPath - host source path
 
 @param note - note of the machine
 
 @returns the guest path

 @example
 ```ts
 const result = await pushMacosNote();
 ```
 */
export async function pushMacosNote({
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
   Address and key of the guest.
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
  return await macosGuestPushFile({
    address: reach.address,
    alias,
    content,
    guestPath,
    keyPath: reach.keyPath,
  },);
}

/**
 Pulls a file out of a macOS machine named by a note.
 
 @param alias - Mac alias
 
 @param guestPath - guest source path
 
 @param note - note of the machine
 
 @returns its bytes

 @example
 ```ts
 const result = await pullMacosNote();
 ```
 */
export async function pullMacosNote({
  alias,
  guestPath,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly note: HostNote;
},): Promise<Buffer> {
  /**
   Address and key of the guest.
   */
  const reach = await reachOf({
    alias,
    note,
    what: 'read from it',
  },);
  return await macosGuestPullFile({
    address: reach.address,
    alias,
    guestPath,
    keyPath: reach.keyPath,
  },);
}

//endregion Commands and files
