/**
 The host SSH keypair the Google Cloud backend keeps and the host-key policy
 file it trusts.

 Only the public half of this keypair goes into an instance's metadata; the
 private half stays on this host under the backend's data folder and is never
 copied into a guest. The keypair is generated on first use with the host's
 `ssh-keygen`, as the OVHcloud and Hetzner backends generate theirs, and
 `MVM_GCLOUD_DATA_DIR` moves the folder so tests and throwaway homes never touch
 the account's own key.

 @module
 */

import {
  access,
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DATA_DIR, } from '../../config.ts';
import { spawn, } from '../../spawn.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Data folder

/**
 Environment variable moving the directory holding this backend's host SSH
 keypair and host-key policy file.
 */
export const GCLOUD_DATA_DIR_ENV = 'MVM_GCLOUD_DATA_DIR';

/**
 Directory holding the host SSH keypair and known-hosts file, unless moved.
 */
export const GCLOUD_DATA_DIR: string = join(
  DATA_DIR,
  'gcloud',
);

/**
 Advice shown when the `ssh-keygen` command cannot be found or started.
 */
export const GCLOUD_OPENSSH_REMEDY =
  'The gcloud backend needs an OpenSSH client (`ssh-keygen` for its host keypair), on PATH; install the host package that provides it.';

/**
 Where the Google Cloud backend keeps its host keypair and known-hosts file now:
 {@link GCLOUD_DATA_DIR}, or the directory {@link GCLOUD_DATA_DIR_ENV} names.

 @returns absolute directory path

 @example
 ```ts
 const directory = gcloudDataDir();
 ```
 */
export function gcloudDataDir(): string {
  /**
   Override from the environment, when one is set and non-empty.
   */
  const override = process.env[GCLOUD_DATA_DIR_ENV];
  return ((override === undefined) || (override === '')) ? GCLOUD_DATA_DIR : override;
}

/**
 Path of the managed private key under {@link gcloudDataDir}.

 @returns absolute path of the private key file

 @example
 ```ts
 gcloudPrivateKeyPath(); // '<data dir>/id_ed25519'
 ```
 */
export function gcloudPrivateKeyPath(): string {
  return join(
    gcloudDataDir(),
    'id_ed25519',
  );
}

/**
 Path of the managed public key beside {@link gcloudPrivateKeyPath}.

 @returns absolute path of the public key file

 @example
 ```ts
 gcloudPublicKeyPath(); // '<data dir>/id_ed25519.pub'
 ```
 */
export function gcloudPublicKeyPath(): string {
  return `${gcloudPrivateKeyPath()}.pub`;
}

/**
 Path of the host-key policy file under {@link gcloudDataDir}.

 The file is OpenSSH's known-hosts format and is passed to every `gcloud compute
 ssh` and `gcloud compute scp` call, so a machine's first connection records its
 host key there and a later changed key is refused.

 @returns absolute path of the known-hosts file

 @example
 ```ts
 gcloudKnownHostsPath(); // '<data dir>/known_hosts'
 ```
 */
export function gcloudKnownHostsPath(): string {
  return join(
    gcloudDataDir(),
    'known_hosts',
  );
}

//endregion Data folder

//region Keypair

/**
 Makes sure the managed host keypair exists on disk, generating it with the
 host's `ssh-keygen` when it does not.

 @throws {@link ExecutableNotFoundError} when `ssh-keygen` does not exist

 @example
 ```ts
 await ensureGcloudKeypair();
 ```
 */
export async function ensureGcloudKeypair(): Promise<void> {
  /**
   Logger scoped to this helper so generation is namespaced.
   */
  const rl = tagged({
    tag: ensureGcloudKeypair.name,
    l,
  },);
  /**
   Path of the private key this backend uses.
   */
  const keyPath = gcloudPrivateKeyPath();
  try {
    await access(keyPath,);
    return;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    rl.info(`generating managed ed25519 host keypair in ${gcloudDataDir()} for the gcloud backend`,);
  }
  await mkdir(
    gcloudDataDir(),
    { recursive: true, },
  );
  await spawn({
    args: [
      '-t',
      'ed25519',
      '-f',
      keyPath,
      '-N',
      '',
      '-C',
      'mvm',
      '-q',
    ],
    command: 'ssh-keygen',
    notFoundRemedy: GCLOUD_OPENSSH_REMEDY,
  },);
}

/**
 Reads the managed host public key line from disk, ensuring the keypair exists
 first.

 @returns the trimmed public key line for instance metadata

 @throws {@link ExecutableNotFoundError} when the keypair is absent and
 `ssh-keygen` cannot start

 @example
 ```ts
 const publicKey = await readGcloudPublicKey();
 ```
 */
export async function readGcloudPublicKey(): Promise<string> {
  await ensureGcloudKeypair();
  return (await readFile(
    gcloudPublicKeyPath(),
    'utf8',
  )).trim();
}

//endregion Keypair
