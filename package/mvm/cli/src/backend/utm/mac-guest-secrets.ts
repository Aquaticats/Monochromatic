/**
 The bases' access files and each Mac guest machine's own key on this computer:
 a base's private key and guest password are copied from the Mac and the
 machine gets an ed25519 keypair of its own, every file readable by the account
 alone and every byte kept out of any output, log line or error message.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  hostFileReadFailureDetail,
  runOnHost,
} from '../hosts/index.ts';
import { utmDataDir, } from './config.ts';
import {
  ensureKeypair,
  machineKeyDir,
} from './utm-ssh-keys.ts';
import type { MacGuestKind, } from './mac-guest-starter.ts';

//region Constants

/**
 Guest account the kept macOS base carries.
 */
export const MACOS_GUEST_USER = 'mvm';

/**
 Guest account the kept Windows for Arm base carries.
 */
export const WINDOWS_GUEST_USER = 'mvm';

/**
 Folder inside the macOS base's own folder holding its key and its password,
 read by the account alone.
 */
const BASE_ACCESS_FOLDER = 'access';

/**
 File name of a base's private key inside its local access folder.
 */
const BASE_KEY_FILE = 'guest_key';

/**
 File name of the macOS base's password inside its local access folder.
 */
const BASE_PASSWORD_FILE = 'guestpass.txt';

/**
 File name of a key inside its folder.
 */
const KEY_FILE_NAME = 'id_ed25519';

/**
 Ending of the file beside a copied access file that marks which base the copy
 came from. Each copy has a mark of its own: with one mark for all of them, the
 first renewed copy would make the others look renewed.
 */
const BASE_IDENTITY_ENDING = '.base-identity';

/**
 Permissions of every key and password file mvm keeps.
 */
const SECRET_FILE_MODE = 0o600;

/**
 Permissions of a folder holding a secret.
 */
const SECRET_FOLDER_MODE = 0o700;

//endregion Constants

//region Paths

/**
 Folder on this computer holding one guest kind's base key and password.

 @param kind - guest kind

 @returns folder path

 @example
 ```ts
 macBaseSecretDir('macos');
 ```
 */
export function macBaseSecretDir(kind: MacGuestKind,): string {
  return join(
    utmDataDir(),
    `${kind}-base`,
  );
}

/**
 Folder on this computer holding the macOS base's own key and password.

 @returns folder path

 @example
 ```ts
 const result = macosBaseSecretDir();
 ```
 */
export function macosBaseSecretDir(): string {
  return macBaseSecretDir('macos',);
}

/**
 Folder of the macOS base's access files on the Mac.

 @param baseBundle - path of the kept macOS base bundle on the Mac

 @returns folder path on the Mac
 */
function macosBaseAccessFolderOnMac(baseBundle: string,): string {
  return `${baseBundle.slice(
    0,
    baseBundle.lastIndexOf('/',),
  )}/${BASE_ACCESS_FOLDER}`;
}

//endregion Paths

//region Secrets

/**
 Whether a local file stands, telling only a missing file apart from an error
 reading it.

 @param path - local path to read

 @returns whether the file stands
 */
async function localFileStands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    if (('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Identifies the kept base on the Mac: its bundle path and the bundle's own UUID
 when the Mac's plist tool answers, so a base made anew renews the copies.

 @param alias - SSH alias of the Mac

 @param baseBundle - path of the kept base bundle on the Mac

 @returns identity text
 */
async function baseIdentity({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  /**
   Answer extracting Information.UUID from the bundle's config.plist.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      shellQuote(`plutil -extract Information.UUID raw -o - ${shellQuote(`${baseBundle}/config.plist`,)} 2>/dev/null || true`,),
    ],
  },);
  /**
   UUID the Mac's plist tool printed, empty when it did not answer.
   */
  const extracted = answer.stdout
    .trim();
  return `${baseBundle}\n${extracted}`;
}

/**
 Copies one access file of a base from the Mac into mvm's own folder on this
 computer, readable by the account alone, when it is not there yet or when the
 base is another one. The content stays in memory only and is never printed.

 @param alias - SSH alias of the Mac

 @param baseBundle - path of the kept base bundle on the Mac

 @param kind - guest kind whose base access file is copied

 @param fileName - name of the access file

 @param sourcePathOnMac - source path of the file on the Mac

 @returns path of the local file

 @throws Error when the Mac cannot read the file or it cannot be written
 */
async function ensureBaseSecret({
  alias,
  baseBundle,
  fileName,
  kind,
  sourcePathOnMac,
}: {
  readonly alias: string;
  readonly baseBundle: string;
  readonly fileName: string;
  readonly kind: MacGuestKind;
  readonly sourcePathOnMac: string;
},): Promise<string> {
  /**
   Folder on this computer.
   */
  const dir = macBaseSecretDir(kind,);
  await mkdir(
    dir,
    {
      mode: SECRET_FOLDER_MODE,
      recursive: true,
    },
  );
  await chmod(
    dir,
    SECRET_FOLDER_MODE,
  );
  /**
   Local path.
   */
  const localPath = join(
    dir,
    fileName,
  );
  /**
   Identity of the base the Mac holds now.
   */
  const identity = await baseIdentity({
    alias,
    baseBundle,
  },);
  /**
   Marker path naming the base this local copy came from.
   */
  const markerPath = join(
    dir,
    `${fileName}${BASE_IDENTITY_ENDING}`,
  );
  /**
   Marker text naming the base this local copy came from, empty when absent.
   */
  const marker = (await localFileStands(markerPath,))
    ? (await readFile(
      markerPath,
      'utf8',
    )).trim()
    : '';
  /**
   Identity text as the marker stores it.
   */
  const identityText = identity.trim();
  /**
   Whether the local copy stands and came from this same base.
   */
  const present = (await localFileStands(localPath,))
    && (marker === identityText);
  if (present) {
    await chmod(
      localPath,
      SECRET_FILE_MODE,
    );
    return localPath;
  }
  /**
   Answer carrying the file on standard output.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      shellQuote(`cat ${shellQuote(sourcePathOnMac,)}`,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the ${kind} base's ${fileName} on host ${alias} failed with status ${String(answer.status,)}${hostFileReadFailureDetail(answer,)}`,);
  }
  await writeFile(
    localPath,
    answer.stdout
      .endsWith('\n')
      ? answer.stdout
      : `${answer.stdout}\n`,
    { mode: SECRET_FILE_MODE, },
  );
  await chmod(
    localPath,
    SECRET_FILE_MODE,
  );
  await writeFile(
    markerPath,
    `${identity}\n`,
    { mode: SECRET_FILE_MODE, },
  );
  await chmod(
    markerPath,
    SECRET_FILE_MODE,
  );
  return localPath;
}

/**
 Reads the macOS base's private key from the Mac into mvm's own folder on this
 computer, readable by the account alone.

 @param alias - SSH alias of the Mac

 @param baseBundle - path of the kept macOS base bundle on the Mac

 @returns path of the private key on this computer

 @example
 ```ts
 const result = await ensureMacosBaseKey();
 ```
 */
export async function ensureMacosBaseKey({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  return await ensureBaseSecret({
    alias,
    baseBundle,
    fileName: BASE_KEY_FILE,
    kind: 'macos',
    sourcePathOnMac: `${macosBaseAccessFolderOnMac(baseBundle,)}/${BASE_KEY_FILE}`,
  },);
}

/**
 Reads the macOS base's guest password from the Mac into mvm's own folder on
 this computer, readable by the account alone, for the shutdown inside the
 guest.

 @param alias - SSH alias of the Mac

 @param baseBundle - path of the kept macOS base bundle on the Mac

 @returns path of the password file on this computer

 @example
 ```ts
 const result = await ensureMacosBasePassword();
 ```
 */
export async function ensureMacosBasePassword({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  return await ensureBaseSecret({
    alias,
    baseBundle,
    fileName: BASE_PASSWORD_FILE,
    kind: 'macos',
    sourcePathOnMac: `${macosBaseAccessFolderOnMac(baseBundle,)}/${BASE_PASSWORD_FILE}`,
  },);
}

/**
 Reads the Windows for Arm base's private key from the Mac into mvm's own
 folder on this computer, readable by the account alone.

 @param alias - SSH alias of the Mac

 @param baseBundle - path of the kept Windows base bundle on the Mac

 @returns path of the private key on this computer

 @example
 ```ts
 const result = await ensureWindowsBaseKey();
 ```
 */
export async function ensureWindowsBaseKey({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  return await ensureBaseSecret({
    alias,
    baseBundle,
    fileName: BASE_KEY_FILE,
    kind: 'windows',
    sourcePathOnMac: `${baseBundle}/id_ed25519`,
  },);
}

/**
 Makes an ed25519 keypair of the machine's own on this computer, readable by the
 account alone, in the folder the other providers keep keys in.

 @param uuid - machine UTM identifier

 @returns private key path and public key line

 @example
 ```ts
 const result = await ensureMacMachineKey();
 ```
 */
export async function ensureMacMachineKey({ uuid, }: { readonly uuid: string; },): Promise<{
  readonly privateKeyPath: string;
  readonly publicKey: string;
}> {
  /**
   Folder of the keypair.
   */
  const dir = machineKeyDir({ uuid, },);
  /**
   Keypair made or already standing.
   */
  const key = await ensureKeypair({ dir, },);
  await chmod(
    dir,
    SECRET_FOLDER_MODE,
  );
  await chmod(
    key.privateKeyPath,
    SECRET_FILE_MODE,
  );
  return {
    privateKeyPath: join(
      dir,
      KEY_FILE_NAME,
    ),
    publicKey: key.publicKey,
  };
}

/**
 Makes an ed25519 keypair of the machine's own on this computer.

 @param uuid - machine UTM identifier

 @returns private key path and public key line

 @example
 ```ts
 await ensureMacosMachineKey({ uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B' });
 ```
 */
export async function ensureMacosMachineKey({ uuid, }: { readonly uuid: string; },): Promise<{
  readonly privateKeyPath: string;
  readonly publicKey: string;
}> {
  return await ensureMacMachineKey({ uuid, },);
}

/**
 Path of a Mac guest machine's own private key on this computer.

 @param uuid - machine UTM identifier

 @returns private key path

 @example
 ```ts
 const result = macMachineKeyPath();
 ```
 */
export function macMachineKeyPath({ uuid, }: { readonly uuid: string; },): string {
  return join(
    machineKeyDir({ uuid, },),
    KEY_FILE_NAME,
  );
}

/**
 Path of a macOS machine's own private key on this computer.

 @param uuid - machine UTM identifier

 @returns private key path

 @example
 ```ts
 macosMachineKeyPath({ uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B' });
 ```
 */
export function macosMachineKeyPath({ uuid, }: { readonly uuid: string; },): string {
  return macMachineKeyPath({ uuid, },);
}

//endregion Secrets
