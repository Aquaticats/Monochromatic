/**
 The `exec`, `pullFile` and `pushFile` operations of the UTM backend: find the
 note a name refers to, ask UTM for that machine's address and reach the guest
 through the Mac's SSH alias with the machine's own key.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import type { ExecResult, } from '../../exec.ts';
import type { Backend, } from '../types.ts';
import {
  GUEST_KEY_FILE,
  notedMachine,
  utmAliasOf,
} from './utm-host-lookup.ts';
import { utmIpAddress, } from './utm-list.ts';
import { utmGuestExec, } from './utm-ssh.ts';
import {
  utmPullFile,
  utmPushFile,
} from './utm-ssh-files.ts';
import { machineKeyDir, } from './utm-ssh-keys.ts';
import { isMacStarterNote, } from './mac-guest-note-kind.ts';
import {
  execMacNote,
  pullMacNote,
  pushMacNote,
} from './utm-mac-use.ts';

//region Guest commands

/**
 Runs a command in one noted machine through its guest SSH connection.

 @param args - machine name, optional standard input mode and the command words

 @returns captured stdout, stderr and exit code

 @throws Error when the note has no identifier or UTM reports no address

 @example
 ```ts
 const result = await exec({ name: 'mac-1', words: ['uname', '-m'] });
 ```
 */
export async function exec(args: Parameters<Backend['exec']>[0],): Promise<ExecResult> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  /**
   Note the name names.
   */
  const note = await notedMachine({
    alias,
    name: args.name,
  },);
  if (isMacStarterNote(note,)) {
    return await execMacNote({
      alias,
      note,
      ...(args.standardInput === undefined ? {} : { standardInput: args.standardInput, }),
      ...(args.startWhereRunWorked === undefined ? {} : { startWhereRunWorked: args.startWhereRunWorked, }),
      words: args.words,
    },);
  }
  if (note.machineId === undefined)
    throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is run in it`,);
  /**
   Address UTM answers for the machine.
   */
  const address = await utmIpAddress({
    alias,
    uuid: note.machineId,
  },);
  if (address === '')
    throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
  return await utmGuestExec({
    address,
    alias,
    keyPath: join(
      machineKeyDir({ uuid: note.machineId, },),
      GUEST_KEY_FILE,
    ),
    ...(args.standardInput === undefined ? {} : { standardInput: args.standardInput, }),
    ...(args.startWhereRunWorked === undefined ? {} : { startWhereRunWorked: args.startWhereRunWorked, }),
    words: args.words,
  },);
}

/**
 Pulls a file out of one noted machine through its guest SSH connection.

 @param args - machine name and guest path

 @returns the file's bytes

 @throws Error when the note has no identifier, UTM reports no address or the guest command fails

 @example
 ```ts
 const bytes = await pullFile({ name: 'mac-1', guestPath: '/tmp/x' });
 ```
 */
export async function pullFile(args: Parameters<Backend['pullFile']>[0],): Promise<Buffer> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  /**
   Note the name names.
   */
  const note = await notedMachine({
    alias,
    name: args.name,
  },);
  if (isMacStarterNote(note,)) {
    return await pullMacNote({
      alias,
      guestPath: args.guestPath,
      note,
    },);
  }
  if (note.machineId === undefined)
    throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is read from it`,);
  /**
   Address UTM answers.
   */
  const address = await utmIpAddress({
    alias,
    uuid: note.machineId,
  },);
  if (address === '')
    throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
  return await utmPullFile({
    address,
    alias,
    guestPath: args.guestPath,
    keyPath: join(
      machineKeyDir({ uuid: note.machineId, },),
      GUEST_KEY_FILE,
    ),
  },);
}

/**
 Pushes a local file into one noted machine through its guest SSH connection.

 @param args - machine name, guest path and local path

 @returns the guest path

 @throws Error when the note has no identifier, UTM reports no address or the guest command fails

 @example
 ```ts
 await pushFile({ hostPath: '/tmp/x', guestPath: '/tmp/x', name: 'mac-1' });
 ```
 */
export async function pushFile(args: Parameters<Backend['pushFile']>[0],): Promise<string> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf((args.host === undefined ? {} : { host: args.host, }),);
  /**
   Note the name names.
   */
  const note = await notedMachine({
    alias,
    name: args.name,
  },);
  if (isMacStarterNote(note,)) {
    return await pushMacNote({
      alias,
      guestPath: args.guestPath,
      hostPath: args.hostPath,
      note,
    },);
  }
  if (note.machineId === undefined)
    throw new Error(`machine ${args.name} has no UTM identifier in its note, so nothing is written into it`,);
  /**
   Address UTM answers.
   */
  const address = await utmIpAddress({
    alias,
    uuid: note.machineId,
  },);
  if (address === '')
    throw new Error(`UTM reports no address for machine ${args.name} (UTM ${note.machineId}) on host ${alias}`,);
  /**
   Local bytes to push.
   */
  const content = await readFile(args.hostPath,);
  return await utmPushFile({
    address,
    alias,
    content,
    guestPath: args.guestPath,
    keyPath: join(
      machineKeyDir({ uuid: note.machineId, },),
      GUEST_KEY_FILE,
    ),
  },);
}

//endregion Guest commands
