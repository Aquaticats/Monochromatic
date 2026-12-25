/**
 The two ways a pull reads a file as root: root copies it for scp to fetch, or
 root sends it as base64 on the SSH command's output.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
} from './masking.ts';
import {
  outputOf,
  PULL_STAGE_SCRIPT,
} from './gcloud-guest-transfer-guest-commands.ts';
import { gcloudPull, } from './scp.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 The first way of a pull: root copies the file where the login account may
 read it, and `scp` fetches the copy, which is then removed because the
 machine's disk is kept for the next run.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the copy or the fetch fails

 @example
 ```ts
 await copyByRootThenScp({ guestPath: '/root/a', name: 'dev' });
 ```
 */
export async function copyByRootThenScp({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  /**
   Folder on the machine holding the copy.
   */
  const folder = (await outputOf({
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
    throw new Error(`the machine named no folder holding the copy, it printed '${folder}'`,);
  /**
   Removes the copy.
   */
  await using _copy = {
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
          tag: copyByRootThenScp.name,
          l,
        },)
          .warn(`the copy in ${folder} on ${name} was not removed: ${maskGcloudText({ text: caughtValueText(error,), },)}`,);
      }
    },
  };
  return await gcloudPull({
    guestPath: `${folder}/pulled`,
    name,
  },);
}

/**
 The second way of a pull: root reads the file and the SSH command's output
 carries it. The whole file is held as one base64 string, so V8's longest
 string bounds the size this way can carry at about 400 MB.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the file cannot be read

 @example
 ```ts
 await readByRootOverSsh({ guestPath: '/root/a', name: 'dev' });
 ```
 */
export async function readByRootOverSsh({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  return Buffer.from(
    await outputOf({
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
