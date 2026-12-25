/**
 Pulling one file out of an AWS machine, reading as root when the login account
 may not enter the path: the shared `run-commit` script keeps its checkout, its
 metrics file and every file a job writes there below `/root`, which the Ubuntu
 image opens to root alone.

 A path the login account reaches is fetched directly with `scp`. Any other path
 is copied by root into a folder the login account may read, fetched with `scp`
 and removed, and when that fails root sends it as base64 on the SSH command's
 output.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  awsExec,
  awsPull,
} from './ssh-through-session.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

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
function loginAccountMayReach(guestPath: string,): boolean {
  return (guestPath !== '/root') && (!guestPath.startsWith('/root/',));
}

/**
 Makes a folder only the login account may enter, has root copy the named file
 into it as that account's own, and prints the folder.

 This is a guest script, run with `sh -c` and the file's path as its one
 argument.
 */
const PULL_STAGE_SCRIPT: string = [
  'set -eu',
  'folder=$(mktemp --directory)',
  'if ! sudo --non-interactive -- install --mode=0600 --owner="$(id --user)" -- "$1" "$folder/pulled"; then',
  '  rm --recursive --force -- "$folder"',
  '  exit 1',
  'fi',
  'printf \'%s\' "$folder"',
].join('\n',);

/**
 Runs one guest command and answers its standard output, throwing its standard
 error when it exited nonzero.

 @param name - machine name without mvm's prefix

 @param words - guest command words

 @returns standard output

 @throws Error when the command exits nonzero

 @example
 ```ts
 await awsOutputOf({ name: 'wt-e1a2b3c4', words: ['id', '-u'] });
 ```
 */
async function awsOutputOf({
  name,
  words,
}: {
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
  } = await awsExec({
    name,
    words,
  },);
  if (exitCode !== 0)
    throw new Error(`the command on the machine exited ${String(exitCode,)}: ${stderr.trim()}`,);
  return stdout;
}

/**
 What the first pull way came to: the bytes, or why it failed.

 @example
 ```ts
 const first = await copyByRootThenFetch({ guestPath: '/root/a', name: 'wt-1', rl });
 ```
 */
type FirstPullWay =
  | {
    readonly bytes: Buffer;
    readonly why?: undefined;
  }
  | {
    readonly bytes?: undefined;
    readonly why: string;
  };

/**
 Copies the file as root into a folder the login account may read, fetches it
 with `scp`, and removes the folder whether the fetch worked or not.

 @param guestPath - absolute path on the machine

 @param name - machine name without mvm's prefix

 @param rl - logger the removal failure reports through

 @returns the bytes, or why the way failed

 @example
 ```ts
 const first = await copyByRootThenFetch({ guestPath: '/root/a', name: 'wt-1', rl });
 ```
 */
async function copyByRootThenFetch({
  guestPath,
  name,
  rl,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly rl: { readonly warn: (message: string,) => void; };
},): Promise<FirstPullWay> {
  try {
    /**
     Folder on the machine holding the copy, printed by the stage script.
     */
    const folder = (await awsOutputOf({
      name,
      words: [
        'sh',
        '-c',
        PULL_STAGE_SCRIPT,
        'sh',
        guestPath,
      ],
    },)).trim();
    if (!folder.startsWith('/',))
      return { why: `the machine named no folder holding the copy, it printed '${folder}'`, };
    /**
     Removes the copy when this pull ends.
     */
    await using _copy = {
      async [Symbol.asyncDispose](): Promise<void> {
        try {
          await awsOutputOf({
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
          rl.warn(`the copy in ${folder} on ${name} was not removed: ${caughtValueText(error,)}`,);
        }
      },
    };
    return {
      bytes: await awsPull({
        guestPath: `${folder}/pulled`,
        name,
      },),
    };
  }
  catch (error: unknown) {
    return { why: caughtValueText(error,), };
  }
}

//endregion Helpers

//region Pull

/**
 Pulls one file out of an AWS machine, whoever on it may read the file.

 @param guestPath - absolute path on the machine

 @param name - machine name without mvm's prefix

 @returns file contents

 @throws Error when both ways fail, saying what each answered

 @example
 ```ts
 const bytes = await pullFileFromAwsMachine({ guestPath: '/root/out', name: 'wt-e1a2b3c4' });
 ```
 */
export async function pullFileFromAwsMachine({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  /**
   Logger of this pull.
   */
  const rl = tagged({
    tag: pullFileFromAwsMachine.name,
    l,
  },);
  if (loginAccountMayReach(guestPath,)) {
    try {
      return await awsPull({
        guestPath,
        name,
      },);
    }
    catch (error: unknown) {
      rl.debug(`could not fetch ${guestPath} with scp as the login account, so root copies it first: ${caughtValueText(error,)}`,);
    }
  }
  /**
   Result of the first way.
   */
  const first = await copyByRootThenFetch({
    guestPath,
    name,
    rl,
  },);
  if (first.bytes !== undefined)
    return first.bytes;
  rl.warn(`could not copy ${guestPath} by root and fetch it with scp, so root reads it over SSH (this way holds the whole file as one text and ends at about 400 MB): ${first.why}`,);
  try {
    return Buffer.from(
      await awsOutputOf({
        name,
        words: [
          'sudo',
          '--non-interactive',
          '--',
          'base64',
          '--wrap=0',
          '--',
          guestPath,
        ],
      },),
      'base64',
    );
  }
  catch (second: unknown) {
    throw new Error(
      `pulling ${guestPath} from ${name} failed in both ways: copied by root and fetched with scp: ${first.why}; read by root over SSH: ${caughtValueText(second,)}`,
      { cause: second, },
    );
  }
}

//endregion Pull
