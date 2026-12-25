/**
 Guest commands and small checks shared by pulls and pushes into a Google Cloud
 machine.

 @module
 */

import {
  stat,
} from 'node:fs/promises';

import { gcloudExec, } from './ssh.ts';

/**
 Bits that name a host file's permission flags.
 */
const HOST_PERMISSION_BITS = 0o777;

/**
 Radix of the octal text `chmod` and `install` read.
 */
const OCTAL_RADIX = 8;

//region Guest words: the shell lines the machine runs

/**
 Makes a folder only the login account may enter, has root copy the named file
 into it as that account's own, and prints the folder.
 */
export const PULL_STAGE_SCRIPT: string = [
  'set -eu',
  'folder=$(mktemp --directory)',
  'if ! sudo --non-interactive -- install --mode=0600 --owner="$(id --user)" -- "$1" "$folder/pulled"; then',
  '  rm --recursive --force -- "$folder"',
  '  exit 1',
  'fi',
  'printf \'%s\' "$folder"',
].join('\n',);

/**
 Makes a folder the login account may write in, under its temporary folder or
 home, and prints it.
 */
export const PUSH_STAGE_SCRIPT: string = [
  'set -eu',
  `base=\${TMPDIR:-\${HOME:-/tmp}}`,
  'folder=$(mktemp --directory --tmpdir="$base")',
  'printf \'%s\' "$folder"',
].join('\n',);

//endregion Guest words

/**
 Runs one command of a transfer and answers its standard output.

 @param input - text handed to the command's standard input, when any

 @param name - VM name without the mvm- prefix

 @param words - guest command words

 @returns the command's standard output

 @throws Error with the command's standard error when it exited nonzero

 @example
 ```ts
 await outputOf({ name: 'dev', words: ['id', '-u'] });
 ```
 */
export async function outputOf({
  input,
  name,
  words,
}: {
  readonly input?: string;
  readonly name: string;
  readonly words: readonly string[];
},): Promise<string> {
  /**
   What the command answered.
   */
  const {
    exitCode,
    stderr,
    stdout,
  } = await gcloudExec({
    ...(input === undefined ? {} : { input, }),
    name,
    words,
  },);
  if (exitCode !== 0)
    throw new Error(`the command on the machine exited ${String(exitCode,)}: ${stderr.trim()}`,);
  return stdout;
}

/**
 Whether the login account may reach a path itself: `/root` and every path
 below it belong to root alone on the images mvm boots.

 @param guestPath - absolute path on the machine

 @returns whether the login account may read or write it

 @example
 ```ts
 loginAccountMayReach('/root/a'); // false
 ```
 */
export function loginAccountMayReach(guestPath: string,): boolean {
  return (guestPath !== '/root') && (!guestPath.startsWith('/root/',));
}

/**
 The mode word `install` and `chmod` read for a host file's permissions.

 @param hostPath - local file

 @returns four-digit octal mode

 @throws Error when the file cannot be read

 @example
 ```ts
 await modeOfHostFile('/tmp/a');
 ```
 */
export async function modeOfHostFile(hostPath: string,): Promise<string> {
  /**
   Host file's metadata.
   */
  const { mode, } = await stat(hostPath,);
  return `0${(mode & HOST_PERMISSION_BITS).toString(OCTAL_RADIX)}`;
}
