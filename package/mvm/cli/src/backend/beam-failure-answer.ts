// Turns a Beam runner failure into its answer, or names a missing executable.
//
// What:  keeps the exit status and both streams of a failed `beam` command, or
//        throws the advice every backend gives when `beam` cannot be started.

import { SubprocessError, } from 'nano-spawn';

import {
  CommandArgumentTooLongError,
  ExecutableNotFoundError,
  isArgumentTooLong,
  isMissingExecutable,
} from '../spawn-errors.ts';
import { BEAM_REMEDY, } from './beam-configuration.ts';
import type { BeamAnswer, } from './beam-command-runner.ts';

/**
 Turns a nano-spawn failure into a Beam answer, keeping the exit status and both
 streams, or throws when the executable itself could not be started.

 @param error - rejection from nano-spawn

 @param executable - the configured executable, named when it is missing

 @returns the answer the failed command gave

 @throws {@link ExecutableNotFoundError} when the executable is missing

 @example
 ```ts
 const answer = beamFailureAnswer({ error, executable: 'beam' });
 ```
 */
export function beamFailureAnswer({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): BeamAnswer {
  if (isArgumentTooLong(error,))
    throw new CommandArgumentTooLongError();
  if (isMissingExecutable(error,)) {
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: BEAM_REMEDY,
    },);
  }
  if (error instanceof SubprocessError) {
    return {
      stderr: error.stderr,
      stdout: error.stdout,
      ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
      ...(error.signalName === undefined ? {} : { signalName: error.signalName, }),
      timedOut: error.isCanceled,
    };
  }
  throw error;
}
