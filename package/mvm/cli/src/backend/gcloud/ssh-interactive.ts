/**
 Running one `gcloud` command attached to this process's own terminal streams,
 for an interactive shell.

 The runner in `./runner.ts` captures both streams and cannot hand a terminal
 to the command; a shell needs the process's own input, output and error, and a
 nonzero exit becomes the process's exit status rather than a captured answer.

 @module
 */

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  GCLOUD_REMEDY,
  gcloudCommand,
} from './config.ts';

//region Interactive run

/**
 What one interactive run answered.

 @example
 ```ts
 const answer: GcloudInteractiveAnswer = { status: 0, timedOut: false };
 ```
 */
export type GcloudInteractiveAnswer = {
  /**
   Exit status, or absent when the command ended by a signal.
   */
  readonly status?: number;
  /**
   Whether the caller's abort signal ended the command.
   */
  readonly timedOut: boolean;
};

/**
 Runs one `gcloud` command with this process's standard input, output and error
 inherited, for an interactive session.

 @param args - words after the executable's own, without `--format=json`

 @param signal - abort signal that stops the command

 @returns the command's exit status

 @throws {@link ExecutableNotFoundError} when the `gcloud` command cannot be started

 @example
 ```ts
 const answer = await runGcloudInteractive({ args: ['compute', 'ssh', 'ubuntu@mvm-dev', '--zone=us-central1-a'] });
 ```
 */
export async function runGcloudInteractive({
  args,
  signal,
}: {
  readonly args: readonly string[];
  readonly signal?: AbortSignal;
},): Promise<GcloudInteractiveAnswer> {
  /**
   Command mvm runs for Google Cloud, read at call time.
   */
  const [executable, ...leading] = gcloudCommand();
  try {
    await nanoSpawn(
      executable,
      [
        ...leading,
        ...args,
      ],
      {
        stderr: 'inherit',
        stdin: 'inherit',
        stdout: 'inherit',
        ...(signal === undefined ? {} : { signal, }),
      },
    );
    return {
      status: 0,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      throw new ExecutableNotFoundError({
        cause: error,
        executable,
        remedy: GCLOUD_REMEDY,
      },);
    }
    if (error instanceof SubprocessError) {
      return {
        ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
        timedOut: error.isCanceled && (signal?.aborted !== true),
      };
    }
    throw error;
  }
}

//endregion Interactive run
