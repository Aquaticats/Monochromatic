/**
 The two ways a push writes as root: the login account stages the file for root
 to install, or root decodes it from the SSH command's input beside the path
 and renames it into place.

 @module
 */

import {
  constants as bufferConstants,
} from 'node:buffer';
import {
  readFile,
  stat,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
} from './masking.ts';
import {
  modeOfHostFile,
  outputOf,
  PUSH_STAGE_SCRIPT,
} from './gcloud-guest-transfer-guest-commands.ts';
import { gcloudPush, } from './scp.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Bytes one base64 group encodes.
 */
const BASE64_BYTES_PER_GROUP = 3;

/**
 Characters one base64 group writes.
 */
const BASE64_CHARACTERS_PER_GROUP = 4;

/**
 The first way of a push: the login account makes a staging folder and `scp`
 puts the file there, then root installs it at the target path and the staging
 folder is removed.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the staging copy or the install fails

 @example
 ```ts
 await copyByLoginThenRoot({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev' });
 ```
 */
export async function copyByLoginThenRoot({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<string> {
  /**
   Staging folder the login account made.
   */
  const folder = (await outputOf({
    name,
    words: [
      'sh',
      '-c',
      PUSH_STAGE_SCRIPT,
    ],
  },)).trim();
  if (!folder.startsWith('/',))
    throw new Error(`the machine named no folder holding the copy, it printed '${folder}'`,);
  /**
   Removes the staging folder and any copy left in it.
   */
  await using _stage = {
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await outputOf({
          name,
          words: [
            'rm',
            '--recursive',
            '--force',
            '--',
            folder,
          ],
        },);
      }
      catch (error: unknown) {
        tagged({
          tag: copyByLoginThenRoot.name,
          l,
        },)
          .warn(`the staging folder ${folder} on ${name} was not removed: ${maskGcloudText({ text: caughtValueText(error,), },)}`,);
      }
    },
  };
  /**
   Guest path of the staged copy.
   */
  const stagedPath = `${folder}/pushed`;
  await gcloudPush({
    guestPath: stagedPath,
    hostPath,
    name,
  },);
  /**
   Permissions the target takes from the host file.
   */
  const mode = await modeOfHostFile(hostPath,);
  await outputOf({
    name,
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'install',
      `--mode=${mode}`,
      '--',
      stagedPath,
      guestPath,
    ],
  },);
  return guestPath;
}

/**
 The second way of a push: the host file travels as base64 on the SSH command's
 own input, and root decodes it beside the target and renames it into place.
 An interrupted stream leaves the target untouched, and the temporary file
 beside it is removed.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the file cannot be written or is too large to hold as text

 @example
 ```ts
 await writeByRootOverSsh({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev' });
 ```
 */
export async function writeByRootOverSsh({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<string> {
  /**
   Local file's metadata, to refuse a file the base64 text cannot hold before
   reading it into memory.
   */
  const { size, } = await stat(hostPath,);
  /**
   Characters the base64 text needs.
   */
  const textLength = Math.ceil(size / BASE64_BYTES_PER_GROUP) * BASE64_CHARACTERS_PER_GROUP;
  if (textLength > bufferConstants.MAX_STRING_LENGTH)
    throw new Error(
      `${hostPath} is ${String(size,)} bytes, which becomes ${String(textLength,)} characters of base64 text, above this runtime's ${String(bufferConstants.MAX_STRING_LENGTH,)} character string bound (about 400 MB of file)`,
    );
  /**
   Bytes sent as base64.
   */
  const bytes = await readFile(hostPath,);
  /**
   Permissions the target takes from the host file.
   */
  const mode = await modeOfHostFile(hostPath,);
  await outputOf({
    input: bytes.toString('base64',),
    name,
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'sh',
      '-c',
      `set -eu
folder=$(dirname -- "$1")
tmp=$(mktemp --tmpdir="$folder")
trap 'rm --force -- "$tmp"' EXIT INT TERM HUP
base64 --decode > "$tmp"
chmod ${mode} -- "$tmp"
mv --force -- "$tmp" "$1"
trap - EXIT`,
      'sh',
      guestPath,
    ],
  },);
  return guestPath;
}
