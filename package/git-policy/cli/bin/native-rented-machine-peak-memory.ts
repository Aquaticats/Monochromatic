/**
 What one rented machine's own memory readings come to, and where a caller writes the lines a follower prints.

 An action streams its output through a log the follower asks for page by page (`bin/native-rented-machine-log-follow.ts`),
 and the machine keeps one sample a second of what its own `/proc/meminfo` showed in use
 (`bin/native-rented-machine-command.ts`, `samplesReadLineOf`). This module reads those samples back and answers the
 highest reading, which a call prints beside the action's status.

 The three functions were the region "Reading the machine back" of `bin/native-rented-machine.ts` and moved here whole,
 because that file stands at the length limit the repository's linter gives a file and this is the one region of it that
 needs nothing else of the driver but the machine's name and the backend a caller resolved.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import type {
  GuestFacts,
} from './mvm-guest-guest-facts.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
} from './mvm-guest-bounds.ts';
import {
  captureHostCommand,
} from './mvm-guest-step-command.ts';
import {
  type MemoryPeak,
  peakMemoryOfSamples,
  samplesReadLineOf,
} from './native-rented-machine-command.ts';

//region Reading the machine back

/**
 The samples file's own text, read out of the machine.

 @param chosen - the machine the call drives

 @param backend - the backend this call drives, which decides where the samples file is

 @returns one memory reading per line, as the machine wrote them

 @example
 ```ts
 const text = await readTheSamples({ chosen, backend });
 ```
 */
async function readTheSamples({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<string> {
  return await captureHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      samplesReadLineOf(),
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}

/**
 The memory one call's action read from the machine's own `/proc/meminfo` at its highest, in MiB.

 @param chosen - the machine the call drives

 @param backend - the backend this call drives, which decides where the samples file is

 @param readSamples - how the samples are read back, which a control replaces to read a fixture

 @returns the highest reading, or that the machine answered nothing

 @example
 ```ts
 const peak = await peakMemoryOfTheMachine({ chosen, backend });
 ```
 */
export async function peakMemoryOfTheMachine({
  chosen,
  backend,
  readSamples = readTheSamples,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly readSamples?: (page: {
    readonly chosen: GuestFacts;
    readonly backend: GuestBackend;
  },) => Promise<string>;
},): Promise<MemoryPeak> {
  return peakMemoryOfSamples({ text: await readSamples({
    chosen,
    backend,
  },), },);
}

/**
 Write the machine's own lines to this call's standard output as they arrive.

 @param text - the whole lines a page held

 @example
 ```ts
 writeToThisCall('compiling one\n');
 ```
 */
export function writeToThisCall(text: string,): void {
  process.stdout
    .write(text,);
}

//endregion Reading the machine back
