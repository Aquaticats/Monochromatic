/**
 What SSH needs to reach a Linux guest on the Mac: the guest account, the
 command that runs `ssh`, the keypairs this computer keeps and the arguments
 that make ssh jump through the Mac's alias.

 @module
 */

import {
  access,
  mkdir,
  readFile,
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
