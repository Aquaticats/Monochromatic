/**
 Where the socket of a kept SSH connection to a host stands, and whether that
 place may be used.

 OpenSSH's `ControlMaster` shares one connection through a Unix socket
 (`man ssh_config`, `ControlPath`), and whoever can open the socket can run
 commands on the host, so the folder holding it is used only when this account
 alone may enter it.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  lstat,
  mkdir,
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  isAbsolute,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Name of the folder, under the account's runtime folder, holding the sockets.
 */
export const HOST_SOCKET_FOLDER_NAME = 'mvm-host-ssh';

/**
 Longest path a Unix socket takes on Linux: `sun_path` in `man 7 unix` holds 108
 bytes, the last of them the terminating NUL.
 */
const SOCKET_PATH_MAX_BYTES = 107;

/**
 Bytes OpenSSH adds to `ControlPath` while it makes the socket.
 */
const SOCKET_TEMPORARY_SUFFIX_BYTES = 17;

/**
 Hexadecimal characters of a socket's name.
 */
const NAME_HASH_CHARACTERS = 12;

/**
 Permission bits of the group and of everyone else.
 */
const OTHERS_MODE_BITS = 0o077;

/**
 Characters OpenSSH would read as something else inside `ControlPath`.
 */
const UNUSABLE_PATH_CHARACTERS: readonly string[] = [
  '%',
  ' ',
  '\t',
  '\n',
  '"',
  "'",
  '\\',
];

//endregion Constants

//region Names

/**
 First characters of the SHA-256 of one text.

 @param text - text to name

 @returns the hexadecimal name part
 */
function shortHash(text: string,): string {
  /**
   The whole digest.
   */
  const digest = createHash('sha256',)
    .update(text,)
    .digest('hex',);
  return digest.slice(
    0,
    NAME_HASH_CHARACTERS,
  );
}

/**
 Reads the account's SSH configuration, or names that it was not read.

 @returns its text, or empty text when absent
 */
async function sshConfigurationText(): Promise<string> {
  try {
    return await readFile(
      join(
        homedir(),
        '.ssh',
        'config',
      ),
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: sshConfigurationText.name,
      l,
    },)
      .debug(`no SSH configuration read: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 The part every socket name of one host begins with.

 @param alias - SSH alias as the hosts file spells it

 @returns the prefix, ending in a hyphen
 
 @example
 ```ts
 hostSocketNamePrefix('a-host');
 ```
 */
export function hostSocketNamePrefix(alias: string,): string {
  return `${shortHash(alias,)}-`;
}

//endregion Names

//region Folder

/**
 Returned when no folder can hold a socket.
 */
export const NO_HOST_SOCKET_FOLDER: unique symbol = Symbol('a kept connection needs an absolute XDG_RUNTIME_DIR folder',);

/**
 The folder the sockets stand in, made when it is missing, or nothing when no
 folder can be used.

 @returns the folder, or {@link NO_HOST_SOCKET_FOLDER}
 
 @example
 ```ts
 const folder = await hostSocketFolder();
 ```
 */
export async function hostSocketFolder(): Promise<string | typeof NO_HOST_SOCKET_FOLDER> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({
    tag: hostSocketFolder.name,
    l,
  },);
  /**
   The account's runtime folder.
   */
  const runtime = process.env
    .XDG_RUNTIME_DIR;
  if ((runtime === undefined) || (!isAbsolute(runtime,))) {
    rl.debug('XDG_RUNTIME_DIR names no folder: each call makes its own connection',);
    return NO_HOST_SOCKET_FOLDER;
  }
  /**
   Folder of the sockets.
   */
  const folder = join(
    runtime,
    HOST_SOCKET_FOLDER_NAME,
  );
  /**
   Length of the longest path OpenSSH binds there.
   */
  const longest = Buffer.byteLength(join(
    folder,
    `${'0'.repeat(NAME_HASH_CHARACTERS,)}-${'0'.repeat(NAME_HASH_CHARACTERS,)}`,
  ),) + SOCKET_TEMPORARY_SUFFIX_BYTES;
  if ((longest > SOCKET_PATH_MAX_BYTES) || UNUSABLE_PATH_CHARACTERS.some(function held(character,) {
    return folder.includes(character,);
  },)) {
    rl.warn(`no connection is kept: ${folder} is too long for a socket or holds a character OpenSSH reads otherwise`,);
    return NO_HOST_SOCKET_FOLDER;
  }
  try {
    await mkdir(
      folder,
      {
        mode: 0o700,
        recursive: true,
      },
    );
    /**
     What stands at the path, a link not followed.
     */
    const found = await lstat(folder,);
    if ((!found.isDirectory())
      || (found.uid !== process.getuid?.())
      || ((found.mode & OTHERS_MODE_BITS) !== 0)) {
      rl.warn('no connection is kept: the socket folder is not a folder only this account may enter',);
      return NO_HOST_SOCKET_FOLDER;
    }
  }
  catch (error: unknown) {
    rl.warn(`no connection is kept: the socket folder could not be made: ${caughtValueText(error,)}`,);
    return NO_HOST_SOCKET_FOLDER;
  }
  return folder;
}

/**
 Path of the socket a call to one host travels.

 @param folder - folder from {@link hostSocketFolder}

 @param alias - SSH alias as the hosts file spells it

 @returns the socket's path
 
 @example
 ```ts
 const socket = await hostSocketPath({ alias: 'a-host', folder: '/run/user/1000/mvm-host-ssh' });
 ```
 */
export async function hostSocketPath({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<string> {
  /**
   Everything on this host that decides what the alias reaches, as a hash.
   */
  const reach = shortHash(JSON.stringify([
    alias,
    process.env
      .HOME
      ?? '',
    await sshConfigurationText(),
  ],),);
  return join(
    folder,
    `${hostSocketNamePrefix(alias,)}${reach}`,
  );
}

//endregion Folder
