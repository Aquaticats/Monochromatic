/**
 Where the socket of a kept SSH connection stands, and whether that place may be
 used.

 OpenSSH's `ControlMaster` shares one connection through a Unix socket
 (`man ssh_config`, `ControlPath`), and whoever can open the socket can run
 commands on the machine, so the folder holding it is used only when this
 account alone may enter it.

 The socket's name is made of the machine's name and of everything on this host
 that decides which machine a name reaches, so a call that would look the name
 up somewhere else never travels an older connection.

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

import {
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  gcloudNetworkRoute,
} from './config.ts';
import { gcloudDataDir, } from './ssh-key.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Name of the folder, under the account's runtime folder, holding the sockets.
 */
export const GCLOUD_SOCKET_FOLDER_NAME = 'mvm-gcloud-ssh';

/**
 Longest path a Unix socket takes on Linux: `sun_path` in `man 7 unix` holds 108
 bytes, the last of them the terminating NUL.
 */
const SOCKET_PATH_MAX_BYTES = 107;

/**
 Bytes OpenSSH adds to `ControlPath` while it makes the socket: a dot and 16
 random characters (`muxserver_listen` in OpenSSH's `mux.c`).
 */
const SOCKET_TEMPORARY_SUFFIX_BYTES = 17;

/**
 Hexadecimal characters of each half of a socket's name.
 */
const NAME_HASH_CHARACTERS = 12;

/**
 Permission bits of the group and of everyone else.
 */
const OTHERS_MODE_BITS = 0o077;

/**
 Characters OpenSSH would read as something else inside `ControlPath`: `%`
 begins a token, and whitespace, quotes and backslashes are read by its
 configuration parser.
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
 Reads one file of `gcloud`'s configuration, or names that it was not read.

 @param path - file to read

 @returns its text, or the failure's words
 */
async function configurationText(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: configurationText.name,
      l,
    },)
      .debug(`no gcloud configuration read: ${caughtValueText(error,)}`,);
    return 'unread';
  }
}

/**
 Everything on this host that decides which machine a name reaches: what mvm
 itself reads, every `CLOUDSDK_` variable, and the active `gcloud` configuration
 (`gcloud topic configurations`), which names the project and the account. Only
 its hash ever leaves this function.

 @returns the hash
 */
async function reachHash(): Promise<string> {
  /**
   This process's environment.
   */
  const variables = process
    .env;
  /**
   Folder `gcloud` keeps its configurations in, unless the variable moves it.
   */
  const ownConfigDir = join(
    homedir(),
    '.config',
    'gcloud',
  );
  /**
   Folder it keeps them in now.
   */
  const configDir = variables.CLOUDSDK_CONFIG ?? ownConfigDir;
  /**
   File naming the active configuration.
   */
  const activeFile = await configurationText(join(
    configDir,
    'active_config',
  ),);
  /**
   Name of the active configuration.
   */
  const active = variables.CLOUDSDK_ACTIVE_CONFIG_NAME ?? activeFile.trim();
  /**
   Every variable of the Cloud SDK, in a fixed order.
   */
  const cloudSdk = Object.keys(variables,)
    .filter(function ofCloudSdk(key,) {
      return key.startsWith('CLOUDSDK_',);
    },)
    .toSorted()
    .map(function withValue(key,) {
      return `${key}=${variables[key] ?? ''}`;
    },);
  /**
   Settings of the active configuration.
   */
  const settings = await configurationText(join(
    configDir,
    'configurations',
    `config_${active}`,
  ),);
  return shortHash(JSON.stringify([
    variables[GCLOUD_PROJECT_ENV] ?? '',
    variables[GCLOUD_ZONES_ENV] ?? '',
    gcloudNetworkRoute(),
    gcloudDataDir(),
    cloudSdk,
    settings,
  ],),);
}

/**
 The part every socket name of one machine begins with.

 @param name - VM name without the mvm- prefix

 @returns the prefix, ending in a hyphen

 @example
 ```ts
 const prefix = gcloudSocketNamePrefix('dev-01');
 ```
 */
export function gcloudSocketNamePrefix(name: string,): string {
  return `${shortHash(name,)}-`;
}

//endregion Names

//region Folder

/**
 Returned when no folder can hold a socket.
 */
export const NO_SOCKET_FOLDER: unique symbol = Symbol('neither XDG_RUNTIME_DIR nor its mvm folder can hold a kept connection socket',);

/**
 The folder the sockets stand in, made when it is missing, or nothing when no
 folder can be used: `XDG_RUNTIME_DIR` names no absolute path, the path is too
 long for a socket or holds a character OpenSSH would read otherwise, or the
 folder is not this account's alone.

 @returns the folder, or {@link NO_SOCKET_FOLDER}

 @example
 ```ts
 const folder = await gcloudSocketFolder(); // '/run/user/1000/mvm-gcloud-ssh'
 ```
 */
export async function gcloudSocketFolder(): Promise<string | typeof NO_SOCKET_FOLDER> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({
    tag: gcloudSocketFolder.name,
    l,
  },);
  /**
   The account's runtime folder.
   */
  const runtime = process.env
    .XDG_RUNTIME_DIR;
  if ((runtime === undefined) || (!isAbsolute(runtime,))) {
    rl.debug('XDG_RUNTIME_DIR names no folder: each call makes its own connection',);
    return NO_SOCKET_FOLDER;
  }
  /**
   Folder of the sockets.
   */
  const folder = join(
    runtime,
    GCLOUD_SOCKET_FOLDER_NAME,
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
    return NO_SOCKET_FOLDER;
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
      rl.warn(`no connection is kept: ${folder} is not a folder only this account may enter`,);
      return NO_SOCKET_FOLDER;
    }
  }
  catch (error: unknown) {
    rl.warn(`no connection is kept: ${folder} could not be made: ${caughtValueText(error,)}`,);
    return NO_SOCKET_FOLDER;
  }
  return folder;
}

/**
 Path of the socket a call to one machine travels.

 @param folder - folder from {@link gcloudSocketFolder}

 @param name - VM name without the mvm- prefix

 @returns the socket's path

 @example
 ```ts
 const socket = await gcloudSocketPath({ folder, name: 'dev-01' });
 ```
 */
export async function gcloudSocketPath({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): Promise<string> {
  return join(
    folder,
    `${gcloudSocketNamePrefix(name,)}${await reachHash()}`,
  );
}

//endregion Folder
