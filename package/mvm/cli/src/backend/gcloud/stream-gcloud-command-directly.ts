/**
 Streaming one `gcloud compute ssh` command line on a Google Cloud machine
 directly over the connection, for a command whose own end is the connection's
 end, such as the clearing script that halts the bake machine.

 Unlike the detached stream, this returns `ssh`'s own status when the guest
 halts and the connection closes before the command's status crosses it.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import {
  GCLOUD_REMEDY,
  gcloudCommand,
} from './config.ts';
import { projectIdMaskingWriter, } from './project-id-masking-writer.ts';
import { gcloudGuestCommandWords, } from './run-commit-disk-weight.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';
import {
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';

//region Streaming

/**
 Runs one guest command line through `gcloud compute ssh`, streaming both
 streams and answering the guest command's exit code.

 @param ioWeightAvailable - whether the guest's control groups offer `io.weight`

 @param marker - text whose appearance on standard output shows the guest command started, when the caller needs it

 @param name - machine name without mvm's prefix

 @param signal - abort signal that stops the command when the caller is interrupted

 @param target - resolved machine and connection facts

 @param words - guest command words

 @returns the guest command's exit code, or `ssh`'s own status when the connection closes first, and whether the marker appeared

 @throws {@link ExecutableNotFoundError} when the configured `gcloud` command cannot be started

 @example
 ```ts
 const answer = await streamGcloudCommandDirectly({ name: 'dev-01', target, words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamGcloudCommandDirectly({
  ioWeightAvailable,
  marker,
  name,
  signal,
  target,
  words,
}: {
  readonly ioWeightAvailable?: boolean;
  readonly marker?: string;
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
  readonly words: readonly string[];
},): Promise<{
  readonly exitCode: number;
  readonly sawMarker: boolean
}> {
  /**
   Command mvm runs for Google Cloud, read at call time.
   */
  const [executable, ...leading] = gcloudCommand();
  /**
   Guest words, wrapped in the disk-weight scope when the guest offers it.
   */
  const guestWords = gcloudGuestCommandWords({
    ...(ioWeightAvailable === undefined ? {} : { ioWeightAvailable, }),
    words,
  },);
  /**
   Line the remote shell reads.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words: guestWords,
  },);
  /**
   Bytes the start marker carries, when the caller named one.
   */
  const markerBytes = (marker === undefined)
    ? undefined
    : Buffer.from(
      marker,
      'utf8',
    );
  /**
   State of the spawned command: whether the marker appeared, the bytes kept from the last chunk, and its refusal to start when it had one.
   */
  const state: {
    sawMarker: boolean;
    tail: Buffer;
    startError?: unknown
  } = {
    sawMarker: false,
    tail: Buffer.alloc(0,),
  };
  /**
   Exit status the child reported, resolved when it closes.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exitCode = await new Promise<number>(function runGcloudSsh(resolve,) {
    /**
     Child process running the gcloud command.
     */
    const child = startProcess(
      executable,
      [
        ...leading,
        'compute',
        'ssh',
        `${gcloudGuestAccountOf(target.machine
          .labels,)}@${VM_PREFIX}${name}`,
        ...targetSshArgs(target,),
        `--command=${command}`,
      ],
      {
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Masker on the child's standard output.
     */
    const stdoutMasker = projectIdMaskingWriter(target.project
      .id,);
    /**
     Masker on the child's standard error.
     */
    const stderrMasker = projectIdMaskingWriter(target.project
      .id,);
    child.stdout
      ?.on(
      'data',
      function forwardStdout(chunk: Buffer,): void {
        if ((markerBytes !== undefined) && (!state.sawMarker)) {
          /**
           Bytes of this chunk after the kept tail, searched for the marker.
           */
          const whole = Buffer.concat([
            state.tail,
            chunk,
          ],);
          if (whole.includes(markerBytes,))
            state.sawMarker = true;
          state.tail = whole.subarray(
            Math.max(
              0,
              whole.length - (markerBytes.length - 1),
            ),
          );
        }
        stdoutMasker.write(
          chunk,
          process.stdout,
        );
      },
      );
    child.stderr
      ?.on(
      'data',
      function forwardStderr(chunk: Buffer,): void {
        stderrMasker.write(
          chunk,
          process.stderr,
        );
      },
      );
    /**
     Timer that kills a command that outlives its bound.
     */
    const timeout = setTimeout(
      function stopStuckCommand(): void {
        child.kill('SIGKILL',);
      },
      GCLOUD_EXEC_TIMEOUT_MS,
    );
    /**
     Handler that kills the child when this run is interrupted.
     */
    function onAbort(): void {
      child.kill('SIGKILL',);
    }
    signal?.addEventListener(
      'abort',
      onAbort,
      { once: true, },
    );
    if (signal?.aborted === true)
      onAbort();
    /**
     Removes this child's listeners and timer once it closes or fails to start.
     */
    const cleanup = {
      [Symbol.dispose](): void {
        clearTimeout(timeout,);
        signal?.removeEventListener(
          'abort',
          onAbort,
        );
      },
    };
    child.once(
      'error',
      function onStartError(error: unknown,): void {
        cleanup[Symbol.dispose]();
        state.startError = error;
        resolve(1,);
      },
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        stdoutMasker.end(process.stdout,);
        stderrMasker.end(process.stderr,);
        cleanup[Symbol.dispose]();
        resolve(((typeof code) === 'number') ? code : 1,);
      },
    );
  },);
  /**
   Refusal the kernel gave when the command could not start, if it did.
   */
  const { startError, } = state;
  if (startError !== undefined) {
    if (isMissingExecutable(startError,)) {
      throw new ExecutableNotFoundError({
        cause: startError,
        executable,
        remedy: GCLOUD_REMEDY,
      },);
    }
    if (Error.isError(startError,))
      throw startError;
    throw new Error(`the gcloud command could not be started: ${caughtValueText(startError,)}`,);
  }
  return {
    exitCode,
    sawMarker: state.sawMarker,
  };
}

//endregion Streaming
