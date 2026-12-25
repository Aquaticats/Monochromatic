/**
 Resolving the machine one streamed Google Cloud command connects to, or writing
 the gone sentence and answering that the machine is gone.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
import {
  GcloudMachineNotFoundError,
  machineStatusSaysGone,
} from './find-machine.ts';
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
