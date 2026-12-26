/**
 The commit a capture names as what the app was built from.

 @example
 ```ts
 import { shortCommit, } from './short-commit.ts';
 await shortCommit(packageRoot,);
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { SHORT_COMMIT_LENGTH, } from './records.ts';

/**
 The short commit the app was built from.

 The repository's own Git wrapper refuses a call from anywhere but the root of the tree ("not at the root of the git
 repository", `require-root`), so the call is made from the root and the folder argument is only what the root is
 looked up from.

 @param directory - a folder inside the repository

 @returns the abbreviated commit

 @example
 ```ts
 await shortCommit(packageRoot,); // '1d83d06e33'
 ```
 */
export async function shortCommit(directory: string,): Promise<string> {
  /**
   What git answered.
   */
  const answer = await runCommand({
    command: 'git',
    args: [
      '-C',
      join(
        directory,
        '..',
        '..',
        '..',
      ),
      'rev-parse',
      `--short=${String(SHORT_COMMIT_LENGTH,)}`,
      'HEAD',
    ],
    cwd: directory,
  },);
  if (answer.status !== 0)
    throw new CheckFailureError(`git rev-parse failed: ${answer.stderr}`);
  return answer.stdout
    .trim();
}
