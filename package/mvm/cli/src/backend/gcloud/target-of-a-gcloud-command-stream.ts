/**
 Resolving the machine one streamed Google Cloud command connects to, or writing
 the gone sentence and answering that the machine is gone.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  MACHINE_STILL_STANDS,
  runCommitMachineGoneSentence,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import {
  GcloudMachineNotFoundError,
  machineStatusSaysGone,
} from './find-machine.ts';
import { maskGcloudText, } from './masking.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

/**
 What resolving the stream's machine answered: its connection facts, or that the
 listing answered without it or named it stopped or terminated.
 */
export type GcloudCommandStreamTarget =
  | { readonly kind: 'gone'; }
    | {
      readonly kind: 'target';
      readonly target: GcloudTarget;
    };

/**
 Resolves the machine of a streamed command, or answers that the listing said it
 is gone.

 @param name - machine name without mvm's prefix

 @returns the target, or gone after writing the gone sentence

 @throws Error when the listing failed for a reason other than a missing machine

 @example
 ```ts
 const resolved = await targetOfGcloudCommandStream('dev');
 if (resolved.kind === 'target') await connect(resolved.target);
 ```
 */
export async function targetOfGcloudCommandStream(name: string,): Promise<GcloudCommandStreamTarget> {
  /**
   What the listing resolved, without writing anything yet.
   */
  const resolved = await resolvedTargetOf(name,);
  if (resolved.kind === 'gone') {
    process.stderr
      .write(`${runCommitMachineGoneSentence({
      fullName: `${VM_PREFIX}${name}`,
      provider: 'gcloud',
    })}\n`,);
  }
  return resolved;
}

/**
 Asks the listing whether the named Google Cloud machine still exists after a
 named result file failed to come back, as a loss during a command asks.

 @param name - machine name without mvm's prefix

 @returns why the machine is gone when the listing says it is, or that it stands

 @throws Error when the listing failed for a reason other than a missing machine

 @example
 ```ts
 const reason = await gcloudMachineGoneReasonOf('dev');
 ```
 */
export async function gcloudMachineGoneReasonOf(name: string,): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
  /**
   What the listing resolved.
   */
  const resolved = await resolvedTargetOf(name,);
  return (resolved.kind === 'gone') ? { kind: 'unknown', } : MACHINE_STILL_STANDS;
}

/**
 Asks Google Cloud whether a machine still exists after a named result file
 failed to come back, treating an unanswered listing as still standing rather
 than as a lost machine.

 @param name - machine name without mvm's prefix

 @param rl - logger the unanswered question reports through

 @returns why the machine is gone, or that it stands

 @example
 ```ts
 const reason = await gcloudMachineGoneAfterPull({ name: 'dev', rl });
 ```
 */
export async function gcloudMachineGoneAfterPull({
  name,
  rl,
}: {
  readonly name: string;
  readonly rl: { readonly debug: (message: string,) => void };
},): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
  try {
    return await gcloudMachineGoneReasonOf(name,);
  }
  catch (error: unknown) {
    rl.debug(`could not ask Google Cloud whether ${name} still exists after a file pull failed: ${
      maskGcloudText({
        text: caughtValueText(error,),
      },)
    }`,);
    return MACHINE_STILL_STANDS;
  }
}

/**
 Resolves the machine of a streamed command, answering gone when the listing
 answered without it or named it stopped or terminated.

 @param name - machine name without mvm's prefix

 @returns the target, or gone

 @throws Error when the listing failed for a reason other than a missing machine
 */
async function resolvedTargetOf(name: string,): Promise<GcloudCommandStreamTarget> {
  try {
    /**
     Machine and connection facts the listing resolved.
     */
    const target = await resolveGcloudTarget({ name, },);
    if (machineStatusSaysGone(target.machine,)) {
      return { kind: 'gone', };
    }
    return {
      kind: 'target',
      target,
    };
  }
  catch (error: unknown) {
    if (error instanceof GcloudMachineNotFoundError) {
      return { kind: 'gone', };
    }
    throw error;
  }
}
