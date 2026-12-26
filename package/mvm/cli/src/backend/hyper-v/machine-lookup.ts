/**
 Finding a Hyper-V machine's note, private key path and guest address.
 */

import { join, } from 'node:path';

import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { readHostText, } from '../hosts/host-files.ts';
import {
  hyperVHostAlias,
  readHyperVNotes,
} from './operations.ts';
import { hyperVMachineKeyDir, } from './local-paths.ts';

/**
 One ready note of a machine, found by its name on the one hyper-v host.

 @param host - host alias the call named, when any

 @param name - machine name

 @returns the host alias and the note

 @example
 ```ts
 const { host, note } = await readyNoteOf({ host: 'x13-win', name: 'web-1' });
 ```
 */
export async function readyNoteOf({
  host,
  name,
}: {
  readonly name: string;
  readonly host?: string;
},): Promise<{
  readonly alias: string;
  readonly note: HostNoteReady;
}> {
  /**
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias((host === undefined ? {} : { host, }),);
  /**
   Notes standing on that host.
   */
  const notes = await readHyperVNotes(alias,);
  /**
   Note of this machine.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined) {
    throw new Error(`no Hyper-V machine named ${name} is recorded on host ${alias}: create one with mvm --backend hyper-v create ${name}`,);
  }
  if (note.state !== 'ready') {
    throw new Error(`machine ${name} on host ${alias} has an unfinished create note, so it has no identifier to reach it by yet`,);
  }
  return {
    alias,
    note,
  };
}

/**
 Local private key path of one machine.

 @param name - machine name

 @returns private key path

 @example
 ```ts
 const keyPath = machinePrivateKeyPath('web-1');
 ```
 */
export function machinePrivateKeyPath(name: string,): string {
  return join(
    hyperVMachineKeyDir(name,),
    'id_ed25519',
  );
}

/**
 Asks the host for the guest's IPv4 address, from Hyper-V's own network adapter
 report or the host's neighbor table by the machine's hardware address.

 @param alias - SSH alias of the host

 @param folder - attempt folder on the host

 @param name - machine name

 @returns guest IPv4 address

 @example
 ```ts
 const address = await guestAddressOf({
   alias: 'x13-win',
   folder: 'C:\\ProgramData\\mvm\\web-1',
   name: 'web-1',
 });
 ```
 */
export async function guestAddressOf({
  alias,
  folder,
  name,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly name: string;
},): Promise<string> {
  /**
   Address the create wrote into the attempt folder from the seed it made.
   */
  const text = await readHostText({
    alias,
    os: 'windows',
    path: `${folder}\\guest-ip.txt`,
  },);
  /**
   Trimmed address.
   */
  const address = text.trim();
  if (address === '') {
    throw new Error(`machine ${name} on host ${alias} has no recorded guest address yet: its start script writes one into ${folder}`,);
  }
  return address;
}
