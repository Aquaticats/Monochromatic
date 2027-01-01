/**
 Streaming one Google Cloud guest command line through the port, telling a
 command's own exit status from a machine that is gone.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { runCommitCommandWasLost, } from '../run-commit/command-was-lost.ts';
import {
  guestCommandOutcomeOf,
  type GuestCommandOutcome,
} from '../run-commit/connection-lost.ts';
import {
  MACHINE_STILL_STANDS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudRunCommitMachineState, } from './run-commit-machine-state.ts';
import { streamGcloudCommand, } from './run-commit-stream.ts';
import {
  gcloudMachineGoneReasonOf,
  targetOfGcloudCommandStream,
} from './target-of-a-gcloud-command-stream.ts';

//region Streaming

/**
 Streams one guest command line and tells a gone machine apart from the
 command's own exit status.

 @param ioWeightAvailable - whether a fresh guest offers `io.weight`

 @param machines - machines this port created, by unprefixed name

 @param name - machine name without mvm's prefix

 @param rl - logger the question reports through

 @param signal - abort signal ending the stream when interrupted

 @param words - guest command words

 @returns the stream's outcome

 @example
 ```ts
 const outcome = await gcloudStreamOutcome({ name: 'dev', rl, words: ['true'] });
 ```
 */
export async function gcloudStreamOutcome({
  ioWeightAvailable,
  machines,
  name,
  rl,
  signal,
  words,
}: {
  readonly ioWeightAvailable?: boolean;
  readonly machines: ReadonlyMap<string, GcloudRunCommitMachineState>;
  readonly name: string;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<GuestCommandOutcome> {
  /**
   Zone the machine stood in, when its create recorded it.
   */
  const recorded = machines.get(name,);
  /**
   Zone to ask operations in, or nothing when no create recorded the machine.
   */
  const zone = (recorded === undefined) ? undefined : recorded.zone;
  /**
   Resolved machine and connection facts, or absent when the machine is gone.
   */
  const resolved = await targetOfGcloudCommandStream({
    name,
    ...(zone === undefined ? {} : { zone, }),
  },);
  if (resolved.kind === 'gone') {
    return {
      code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
      detail: 'the machine is gone',
      goneReason: resolved.reason ?? { kind: 'unknown', },
      kind: 'connection-lost',
    };
  }
  /**
   Exit status the streamed command reported.
   */
  const code = await streamGcloudCommand({
    ...(ioWeightAvailable === undefined ? {} : { ioWeightAvailable, }),
    name,
    ...(signal === undefined ? {} : { signal, }),
    target: resolved.target,
    words,
  },);
  // The detached stream gave up or its machine went away: the command may still be writing there, so the run is
  // a lost one and keeps no template, with the status that says which loss it was.
  if (runCommitCommandWasLost(code,)) {
    /**
     Why Google Cloud's operation says the machine is gone, when the stream ended with its gone status.
     */
    if (code === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS) {
      /**
       Reason the listing and operations answered.
       */
      const reason = await reasonAfterLoss({
        name,
        rl,
        ...(zone === undefined ? {} : { zone, }),
      },);
      return {
        code,
        detail: `the command stream ended with status ${String(code,)}`,
        kind: 'connection-lost',
        goneReason: reason,
      };
    }
    return {
      code,
      detail: `the command stream ended with status ${String(code,)}`,
      kind: 'connection-lost',
    };
  }
  return guestCommandOutcomeOf({
    code,
    detail: `gcloud compute ssh exited ${String(code,)}`,
  },);
}

/**
 Asks why a machine whose command stream ended with the gone status is gone,
 keeping unknown when the question fails.

 @param name - machine name without mvm's prefix

 @param rl - logger a failed question reports through

 @param zone - zone the machine stood in, when known

 @returns the stated reason, or unknown
 */
async function reasonAfterLoss({
  name,
  rl,
  zone,
}: {
  readonly name: string;
  readonly rl: GcloudLog;
  readonly zone?: string;
},): Promise<RunCommitMachineGoneReason> {
  try {
    /**
     Reason the listing and operations answer.
     */
    const reason = await gcloudMachineGoneReasonOf({
      name,
      ...(zone === undefined ? {} : { zone, }),
    },);
    return (reason === MACHINE_STILL_STANDS) ? { kind: 'unknown', } : reason;
  }
  catch (error: unknown) {
    rl.debug(`could not ask Google Cloud why ${name} is gone after its command stream: ${caughtValueText(error,)}`,);
    return { kind: 'unknown', };
  }
}

//endregion Streaming
