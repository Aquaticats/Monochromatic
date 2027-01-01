/**
 Streaming one `gcloud compute ssh` command line on a Google Cloud `run-commit`
 machine, with the guest command started detached in the guest and read back
 through files so a dropped connection neither kills it nor loses what it
 printed.

 @module
 */

import { gcloudGuestCommandWords, } from './run-commit-disk-weight.ts';
import { streamDetachedGcloudCommand, } from './run-commit-detached-stream.ts';
import type { GcloudTarget, } from './target.ts';

//region Streaming

/**
 Runs one guest command line on a Google Cloud machine, starting it detached in
 the guest, streaming both of its streams as they arrive and reconnecting from
 the last committed offsets when the connection drops.

 @param ioWeightAvailable - whether the guest's control groups offer `io.weight`

 @param name - machine name without mvm's prefix

 @param signal - abort signal that stops the command when the run is interrupted

 @param target - resolved machine and connection facts

 @param words - guest command words

 @returns the guest command's exit code, or the machine-gone status when the
 machine is gone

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
   Guest words, wrapped in the disk-weight scope when the guest offers it.
   */
  const guestWords = gcloudGuestCommandWords({
    ...(ioWeightAvailable === undefined ? {} : { ioWeightAvailable, }),
    words,
  },);
  return await streamDetachedGcloudCommand({
    name,
    ...(signal === undefined ? {} : { signal, }),
    target,
    words: guestWords,
  },);
}

//endregion Streaming
