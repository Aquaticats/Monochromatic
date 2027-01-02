/**
 Local keypair, cloud-init seed and upload of one Hyper-V machine's files.
 */

import {
  access,
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { createIso, } from '../../iso9660.ts';
import { spawn, } from '../../spawn.ts';
import { uploadBaseFile, } from './base-image-host.ts';
import { runHostPowerShell, } from './operations.ts';
import {
  hyperVDataDir,
  hyperVMachineKeyDir,
} from './local-paths.ts';
import { HYPER_V_GUEST_USER, } from './guest-user.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Mode of a private folder holding machine data.
 */
const PRIVATE_DIRECTORY_MODE = 0o700;

/**
 Ensures one machine's ed25519 keypair exists locally, generating it when it is
 absent, and answers its public key line.

 @param name - machine name

 @returns public key line

 @example
 ```ts
 const publicKey = await ensureMachineKeypair('web-1');
 // 'ssh-ed25519 AAAA... mvm'
 ```
 */
export async function ensureMachineKeypair(name: string,): Promise<string> {
  /**
   Folder holding this machine's key.
   */
  const dir = hyperVMachineKeyDir(name,);
  /**
   Private key path.
   */
  const privatePath = join(
    dir,
    'id_ed25519',
  );
  /**
   Public key path.
   */
  const publicPath = `${privatePath}.pub`;
  await mkdir(
    dir,
    {
      mode: PRIVATE_DIRECTORY_MODE,
      recursive: true,
    },
  );
  await chmod(
    dir,
    PRIVATE_DIRECTORY_MODE,
  );
  /**
   Whether the private key already stands.
   */
  const exists = await (async function privateKeyStands(): Promise<boolean> {
    try {
      await access(privatePath,);
      return true;
    }
    catch (error: unknown) {
      l.debug(`checking private key ${privatePath} failed: ${caughtValueText(error,)}`,);
      return false;
    }
  })();
  if (!exists) {
    await spawn({
      args: [
        '-t',
        'ed25519',
        '-f',
        privatePath,
        '-N',
        '',
        '-C',
        'mvm',
        '-q',
      ],
      command: 'ssh-keygen',
      notFoundRemedy: 'the hyper-v backend needs an OpenSSH client with ssh-keygen on PATH',
    },);
  }
  return (await readFile(
    publicPath,
    'utf8',
  )).trim();
}

/**
 Cloud-init NoCloud seed ISO bytes carrying the machine's key and DHCP network settings,
 so the switch's own server gives each machine its own address by its hardware
 address.

 @param hostname - guest hostname

 @param publicKey - public key line

 @returns ISO bytes

 @example
 ```ts
 const seed = seedIsoBytes({
   hostname: 'mvm-web-1',
   publicKey: 'ssh-ed25519 AAAA... mvm',
 });
 ```
 */
export function seedIsoBytes({
  hostname,
  publicKey,
}: {
  readonly hostname: string;
  readonly publicKey: string;
},): Uint8Array {
  /**
   Text encoder for the seed files.
   */
  const encoder = new TextEncoder();
  /**
   Cloud-init user data creating the guest account with this machine's key.
   */
  const userData = [
    '#cloud-config',
    `hostname: ${hostname}`,
    'users:',
    `  - name: ${HYPER_V_GUEST_USER}`,
    '    sudo: ALL=(ALL) NOPASSWD:ALL',
    '    shell: /bin/bash',
    '    ssh_authorized_keys:',
    `      - ${publicKey}`,
    'ssh_pwauth: false',
    '',
  ]
    .join('\n',);
  /**
   Cloud-init meta data naming the instance.
   */
  const metaData = `instance-id: ${hostname}\nlocal-hostname: ${hostname}\n`;
  /**
   Cloud-init network configuration asking the Default Switch for DHCP on the
   first Ethernet device.
   */
  const networkConfig = [
    'version: 2',
    'ethernets:',
    '  primary:',
    '    match:',
    '      name: "e*"',
    '    dhcp4: true',
    '',
  ]
    .join('\n',);
  return createIso({
    files: [
      {
        data: encoder.encode(userData,),
        name: 'user-data',
      },
      {
        data: encoder.encode(metaData,),
        name: 'meta-data',
      },
      {
        data: encoder.encode(networkConfig,),
        name: 'network-config',
      },
    ],
    volumeId: 'cidata',
  },);
}

/**
 Uploads bytes to one file on the Windows host through its standard input, so
 no argument carries the binary.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @param bytes - file content

 @example
 ```ts
 await writeHostBinary({
   alias: 'x13-win',
   bytes: new Uint8Array([1, 2, 3]),
   path: 'C:\\ProgramData\\mvm\\seed.iso',
 });
 ```
 */
export async function writeHostBinary({
  alias,
  bytes,
  path,
}: {
  readonly alias: string;
  readonly path: string;
  readonly bytes: Uint8Array;
},): Promise<void> {
  /**
   Folder on the host receiving the file.
   */
  const folder = path.slice(
    0,
    Math.max(
      path.lastIndexOf('\\',),
      path.lastIndexOf('/',),
    ),
  );
  /**
   Local data folder holding the temporary upload.
   */
  await mkdir(
    hyperVDataDir(),
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Local scratch folder holding the bytes for one scp copy.
   */
  const localFolder = await mkdtemp(join(
    hyperVDataDir(),
    'upload-',
  ),);
  /**
   Cleanup removing the scratch folder when this function ends.
   */
  await using cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        localFolder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Local path of the bytes for the copy.
   */
  const localPath = join(
    localFolder,
    'file.bin',
  );
  await writeFile(
    localPath,
    bytes,
  );
  /**
   What making the remote folder answered.
   */
  const made = await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null`,
  },);
  if (made.status !== 0) {
    throw new Error(`making ${folder} on host ${alias} failed with status ${String(made.status,)}: ${made.stderr
      .trim()}`,);
  }
  await uploadBaseFile({
    alias,
    localPath,
    remotePath: path.replaceAll(
      '\\',
      '/',
    ),
  },);
}
