/**
 What SSH needs to reach a Linux guest on the Mac: the guest account, the
 command that runs `ssh`, the keypairs this computer keeps and the arguments
 that make ssh jump through the Mac's alias.

 @module
 */

import type { Dirent, } from 'node:fs';

import {
  access,
  mkdir,
  readdir,
  readFile,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { parseToolCommand, } from '../../libvirt-tools.ts';
import { spawn, } from '../../spawn.ts';
import { OPENSSH_REMEDY, } from '../hetzner/config.ts';
import {
  UTM_SSH_COMMAND_ENV,
  utmDataDir,
} from './config.ts';

//region Constants

/**
 Account the base image's cloud-init creates in every guest.
 */
export const UTM_GUEST_USER = 'mvm';

/**
 Milliseconds in one minute, turning the key-folder grace into minutes.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Minutes a create may take between making a machine's key folder and writing
 the note that names its identifier: a second create waits up to 120 s for the
 host hold, one host call takes up to 15 s, and a copy's maker deadline is
 120 s, so fifteen minutes covers a key whose create still runs.
 */
const KEY_FOLDER_GRACE_MINUTES = 15;

/**
 Longest a create may take between making a machine's key folder and writing
 the note that names its identifier, in milliseconds; a key folder no note
 names is cleared only once it is older than this, because create makes the
 key before the note.
 */
export const MACHINE_KEY_FOLDER_GRACE_MS: number = KEY_FOLDER_GRACE_MINUTES
  * MILLISECONDS_PER_MINUTE;

/**
 The command that runs `ssh` to a guest: the environment names it as a JSON
 array, or `ssh` on `PATH`.

 @returns executable and its leading words

 @example
 ```ts
 const [program] = utmSshCommand(); // 'ssh'
 ```
 */
export function utmSshCommand(): readonly [
  string,
  ...string[]
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = (process.env[UTM_SSH_COMMAND_ENV] ?? '').trim();
  if (value === '')
    return ['ssh',];
  return parseToolCommand({
    example: JSON.stringify(['ssh',],),
    value,
    variable: UTM_SSH_COMMAND_ENV,
  },);
}

//endregion Constants

//region Keys

/**
 @returns folder holding the base's own keypair

 @example
 ```ts
 const dir = baseKeyDir();
 ```
 */
export function baseKeyDir(): string {
  return join(
    utmDataDir(),
    'base',
  );
}

/**
 @param uuid - machine's own identifier

 @returns folder holding one machine's own keypair

 @example
 ```ts
 const dir = machineKeyDir({ uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B' });
 ```
 */
export function machineKeyDir({ uuid, }: { readonly uuid: string; },): string {
  return join(
    utmDataDir(),
    'keys',
    uuid,
  );
}

/**
 Makes an ed25519 keypair in a folder when none stands there yet.

 @param dir - folder to keep the keypair in

 @returns path of the private key and the public key line

 @throws Error when `ssh-keygen` is not on `PATH`

 @example
 ```ts
 const key = await ensureKeypair({ dir: machineKeyDir({ uuid }) });
 ```
 */
export async function ensureKeypair({ dir, }: { readonly dir: string; },): Promise<{
  readonly privateKeyPath: string;
  readonly publicKey: string;
}> {
  /**
   Private key path.
   */
  const privateKeyPath = join(
    dir,
    'id_ed25519',
  );
  try {
    await access(privateKeyPath,);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    await mkdir(
      dir,
      { recursive: true, },
    );
    await spawn({
      args: [
        '-t',
        'ed25519',
        '-f',
        privateKeyPath,
        '-N',
        '',
        '-C',
        'mvm',
        '-q',
      ],
      command: 'ssh-keygen',
      notFoundRemedy: OPENSSH_REMEDY,
    },);
  }
  return {
    privateKeyPath,
    publicKey: (await readFile(
      `${privateKeyPath}.pub`,
      'utf8',
    )).trim(),
  };
}

/**
 Removes one machine's key folder once its machine and attempt folder are
 proven gone.

 @param uuid - machine's own identifier

 @throws Error when the folder cannot be removed

 @example
 ```ts
 await removeMachineKeyFolder({ uuid });
 ```
 */
export async function removeMachineKeyFolder({ uuid, }: { readonly uuid: string; },): Promise<void> {
  await rm(
    machineKeyDir({ uuid, },),
    { force: true, recursive: true, },
  );
}

/**
 Reads the entries of a key folder, answering none when it does not stand.

 @param keysRoot - folder holding every machine's own key folder

 @returns its entries, or none when the folder does not stand
 */
async function readKeyFolderEntries(keysRoot: string,): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      keysRoot,
      { withFileTypes: true, },
    );
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    if (('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Clears key folders on this computer whose identifier no note names, once each
 folder is older than {@link MACHINE_KEY_FOLDER_GRACE_MS}: create makes a
 machine's key before its note, so a younger folder can still belong to a
 create in flight.

 @param namedIds - identifiers every Mac's notes name

 @throws Error when the keys folder cannot be read or an old folder cannot be
 removed

 @example
 ```ts
 await clearOrphanMachineKeyFolders({ namedIds: new Set(['A4677F4C-4705-4B34-ABF3-E8FBE2F5377B']) });
 ```
 */
export async function clearOrphanMachineKeyFolders({
  namedIds,
}: {
  readonly namedIds: ReadonlySet<string>;
},): Promise<void> {
  /**
   Folder holding every machine's own key folder.
   */
  const keysRoot = join(
    utmDataDir(),
    'keys',
  );
  /**
   Entries standing in the keys folder.
   */
  const entries = await readKeyFolderEntries(keysRoot,);
  /**
   Folders whose identifier no note names.
   */
  const unnamed = entries.filter(function unnamedFolder(entry,) {
    return entry.isDirectory() && (!namedIds.has(entry.name,));
  },);
  /**
   Time the check runs, so every folder is judged by one clock.
   */
  const now = Date.now();
  /**
   Unnamed folders older than any create can take.
   */
  const old = (await Promise.all(unnamed.map(async function age(entry,): Promise<string | undefined> {
    /**
     Full path of the key folder.
     */
    const folder = join(
      keysRoot,
      entry.name,
    );
    /**
     Folder's own modification time.
     */
    const info = await stat(folder,);
    return ((now - info.mtimeMs) > MACHINE_KEY_FOLDER_GRACE_MS) ? folder : undefined;
  },))).filter(function oldFolder(folder,): folder is string {
    return folder !== undefined;
  },);
  await Promise.all(old.map(function remove(folder,) {
    return rm(
      folder,
      { force: true, recursive: true, },
    );
  },),);
}

//endregion Keys

//region Arguments

/**
 Builds ssh's arguments for one command in a guest, through the Mac's alias.

 @param alias - SSH alias of the Mac

 @param address - guest address UTM answered

 @param keyPath - this machine's private key

 @param command - line the guest shell reads

 @returns arguments after ssh's own

 @example
 ```ts
 guestSshArgs({ alias: 'm1', address: '192.0.2.5', keyPath: '/k', command: 'true' });
 ```
 */
export function guestSshArgs({
  address,
  alias,
  command,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly keyPath: string;
  readonly command: string;
},): readonly string[] {
  return [
    '-i',
    keyPath,
    '-J',
    alias,
    '-o',
    'BatchMode=yes',
    '-o',
    'StrictHostKeyChecking=no',
    '-o',
    'UserKnownHostsFile=/dev/null',
    '-o',
    'ConnectTimeout=10',
    '-l',
    UTM_GUEST_USER,
    address,
    command,
  ];
}

//endregion Arguments
