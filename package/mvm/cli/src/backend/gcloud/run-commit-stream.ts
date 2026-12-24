/**
 Streaming one `gcloud compute ssh` command line on a Google Cloud `run-commit`
 machine, with the host's standard output and standard error inherited so the
 guest command's own output arrives while it runs.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { StringDecoder, } from 'node:string_decoder';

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
import { shortProjectForm, } from './masking.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';
import {
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';
import { gcloudGuestCommandWords, } from './run-commit-disk-weight.ts';

//region Masking

/**
 One chunked stream writer that replaces the project id wherever it appears,
 carrying a tail across chunk boundaries so a split id is still masked.

 @param projectId - project id to mask, or empty when none is known

 @returns write and end functions taking one chunk and the destination sink
 */
function projectIdMaskingWriter(projectId: string,): {
  readonly write: (
    chunk: Buffer,
    sink: { write: (text: string,) => unknown; },
  ) => void;
  readonly end: (sink: { write: (text: string,) => unknown; },) => void;
} {
  /**
   Masked form printed in the project id's place.
   */
  const short = shortProjectForm(projectId,);
  /**
   Decoder keeping multi-byte characters whole across chunks.
   */
  const decoder = new StringDecoder('utf8',);
  /**
   Tail held for the next chunk so a split project id is masked.
   */
  const pending = { carry: '', };
  /**
   Replaces every project id occurrence in one text.

   @param text - decoded text to mask

   @returns the masked text
   */
  function replace(text: string,): string {
    return (projectId === '') ? text : text.replaceAll(
      projectId,
      short,
    );
  }
  return {
    end(sink,): void {
      /**
       Decoded tail flushed at the end of the stream.
       */
      const rest = replace(`${pending.carry}${decoder.end()}`,);
      pending.carry = '';
      if (rest !== '')
        sink.write(rest,);
    },
    write(
      chunk,
      sink,
    ): void {
      /**
       Decoded text including the carried tail.
       */
      const text = `${pending.carry}${decoder.write(chunk,)}`;
      /**
       Characters kept back until the next chunk could complete a project id.
       */
      const keep = Math.max(
        0,
        projectId.length - 1,
      );
      /**
       Characters that can be written now without risking a split id.
       */
      const safeCut = Math.max(
        0,
        text.length - keep,
      );
      /**
       Length of a project-id prefix that a suffix of the safe head would
       start, so the cut moves back before it and the split id stays whole.
       */
      const guardLength = Math.min(
        projectId.length - 1,
        safeCut,
      );
      /**
       Adjusted cut that leaves no partial project-id prefix at the head's end.
       */
      const cut = (function adjustedCut(): number {
        for (let length = guardLength; length > 0; length -= 1) {
          if (projectId.startsWith(text.slice(
            safeCut - length,
            safeCut
          ),))
            return safeCut - length;
        }
        return safeCut;
      })();
      /**
       Text safe to mask and write now.
       */
      const head = text.slice(
        0,
        cut,
      );
      pending.carry = text.slice(cut,);
      if (head !== '')
        sink.write(replace(head,),);
    },
  };
}

//endregion Masking

//region Streaming

/**
 Runs one guest command line through `gcloud compute ssh`, streaming both
 streams and answering the guest command's exit code.

 @param ioWeightAvailable - whether the guest's control groups offer `io.weight`

 @param name - machine name without mvm's prefix

 @param signal - abort signal that stops the command when the run is interrupted

 @param target - resolved machine and connection facts

 @param words - guest command words

 @returns the guest command's exit code

 @throws {@link ExecutableNotFoundError} when the configured `gcloud` command cannot be started

 @example
 ```ts
 const exitCode = await streamGcloudCommand({ name: 'dev-01', target, words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamGcloudCommand({
  ioWeightAvailable,
  name,
  signal,
  target,
  words,
}: {
  readonly ioWeightAvailable?: boolean;
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
  readonly words: readonly string[];
},): Promise<number> {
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
   State of the spawned command: its refusal to start, when it had one.
   */
  const state: { startError?: unknown; } = {};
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
  return exitCode;
}

//endregion Streaming
