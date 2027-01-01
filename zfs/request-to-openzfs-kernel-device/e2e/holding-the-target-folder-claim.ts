// Holds the claim that the archive build uses the Cargo target folder the job names.

import {
  execFile,
} from 'node:child_process';
import {
  promisify,
} from 'node:util';

import {
  THE_TARGET_FOLDER_LINE,
} from './building-the-add-tests-archive-here.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

/**
 What a shell makes of the target folder line when it starts with the given folder in its environment, or with none.

 @param given - environment entries beside the search path

 @returns the folder Cargo is given

 @example
 ```ts
 await targetFolderFrom({ CARGO_TARGET_DIR: '/a folder/of the job' });
 ```
 */
async function targetFolderFrom(given: Readonly<Record<string, string>>,): Promise<string> {
  /**
   `promisify` in the shape Node gives it for `execFile`, whose general shape trips strict-void-return.
   */
  const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
  /**
   The shell's answer, which is the folder and nothing else.
   */
  const { stdout, } = await promisifyExecFile(execFile,)(
    'sh',
    [
      '-ec',
      `${THE_TARGET_FOLDER_LINE}\nprintf '%s' "$CARGO_TARGET_DIR"`,
    ],
    {
      env: {
        PATH: process.env
          .PATH
          ?? '',
        ...given,
      },
    },
  );
  return stdout;
}

/**
 Hold the claim that the archive build uses the target folder the job names, and target beside the crate when it names
 none.

 @example
 ```ts
 await holdTheTargetFolderClaim();
 ```
 */
export async function holdTheTargetFolderClaim(): Promise<void> {
  hold({
    claim: 'the archive build uses the target folder the job names, and target beside the crate when it names none',
    holds: ((await targetFolderFrom({},)) === 'target')
      && ((await targetFolderFrom({ CARGO_TARGET_DIR: '/a folder/of the job', },)) === '/a folder/of the job'),
  },);
}
