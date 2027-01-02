/**
 Asking Google Cloud's zone operations about one machine that is gone, to tell
 whether Google preempted it or somebody deleted it.

 Google keeps `compute.instances.preempted` for each machine it takes and
 `delete` for each one somebody ends. The question is asked for that one machine
 only, once its listing says it is gone, and repeated inside a bounded wait
 because the operation can appear a few seconds after the connection breaks.
 Google's Spot VM page (read on 2027-01-01) gives a preempted Spot VM at most
 30 seconds to shut down after the ACPI signal; 35 seconds leaves room past
 that documented 30-second shutdown. A question that fails or finds no operation
 leaves the reason unknown.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { RunCommitMachineGoneReason, } from '../run-commit/machine-gone.ts';
import { gcloudAnswerPauseMs, } from './a-gcloud-call-that-got-no-answer.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import { LIST_TIMEOUT_MS, } from './config.ts';
import {
  GCLOUD_KEEP_WARNINGS,
  gcloudZonesArgument,
} from './listing-arguments.ts';
import { isRecord, } from './record-fields.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Environment variable overriding {@link GCLOUD_GONE_OPERATION_WAIT_MS}, in
 milliseconds, for a test that cannot wait the real bound; invalid or
 non-positive values keep the default.
 */
export const GCLOUD_GONE_OPERATION_WAIT_ENV: string = 'MVM_GCLOUD_GONE_OPERATION_WAIT_MS';

/**
 Longest the ask repeats while the operation has not appeared, in milliseconds:
 Google's documented 30-second Spot VM shutdown plus a five-second margin.
 */
const GCLOUD_GONE_OPERATION_WAIT_MS = 35_000;

/**
 Operation type Google records when it preempts a Spot VM.
 */
const PREEMPTED_OPERATION_TYPE = 'compute.instances.preempted';

/**
 Operation type Google records when somebody deletes a machine.
 */
const DELETE_OPERATION_TYPE = 'delete';

//endregion Constants

//region Reading the wait

/**
 Reads the bounded wait for a gone machine's operation.

 @returns milliseconds from {@link GCLOUD_GONE_OPERATION_WAIT_ENV}, or the default

 @example
 ```ts
 gcloudGoneOperationWaitMs(); // 35_000 without the variable
 ```
 */
export function gcloudGoneOperationWaitMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_GONE_OPERATION_WAIT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : GCLOUD_GONE_OPERATION_WAIT_MS;
}

//endregion Reading the wait

//region Asking for the operations

/**
 Asks Google Cloud for the operations of one gone machine, waiting inside a
 bounded time for the operation to appear.

 @param fullName - full machine name Google Cloud knows it by

 @param project - project the machine stood in

 @param zones - zones to ask, one zone when the machine's zone is known

 @returns the reason the operation states, or unknown when it does not appear

 @example
 ```ts
 const reason = await gcloudGoneOperationReason({ fullName: 'mvm-dev-01', project, zones: ['us-central1-a'] });
 ```
 */
export async function gcloudGoneOperationReason({
  fullName,
  project,
  zones,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<RunCommitMachineGoneReason> {
  /**
   When the bounded wait ends.
   */
  const deadline = Date.now() + gcloudGoneOperationWaitMs();
  /**
   Failed questions already said at info level: the first one is enough.
   */
  const saidFailures = new Set<string>();
  for (;;) {
    /**
     Time left in the bound.
     */
    const remainingMs = deadline - Date.now();
    if (remainingMs <= 0)
      return { kind: 'unknown', };
    /**
     What the operations listing answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one listing is read before the next only while the operation is late
    const answer = await runGcloud({
      args: [
        'compute',
        'operations',
        'list',
        ...project.projectArgs,
        gcloudZonesArgument(zones,),
        `--filter=targetLink:instances/${fullName}`,
        '--format=json(operationType,targetLink)',
        GCLOUD_KEEP_WARNINGS,
      ],
      deadlineMs: Math.min(
        remainingMs,
        LIST_TIMEOUT_MS,
      ),
    },);
    /**
     Operations of this machine the listing answered.
     */
    let operations: readonly unknown[] = [];
    try {
      /**
       Parsed JSON answer of the listing.
       */
      const parsed = parseGcloudJson({
        answer,
        project: project.id,
        what: 'operations list',
      },);
      if (!Array.isArray(parsed,))
        throw new Error('the operations listing answered no list',);
      operations = parsed;
    }
    catch (error: unknown) {
      if (saidFailures.size === 0) {
        tagged({
          l,
          tag: gcloudGoneOperationReason.name,
        },)
          .info(`could not ask Google Cloud's operations why the machine is gone: ${caughtValueText(error,)}`,);
        saidFailures.add(caughtValueText(error,),);
      }
    }
    /**
     Whether the listing named a delete of this machine.
     */
    let deleted = false;
    for (const operation of operations) {
      if (!isRecord(operation,))
        continue;
      /**
       Target link text of this operation.
       */
      const { targetLink, } = operation;
      if ((typeof targetLink) !== 'string')
        continue;
      if (!targetLink.endsWith(`/instances/${fullName}`,))
        continue;
      if (operation.operationType === PREEMPTED_OPERATION_TYPE)
        return { kind: 'spot-taken-back', };
      if (operation.operationType === DELETE_OPERATION_TYPE)
        deleted = true;
    }
    if (deleted) {
      return {
        kind: 'because',
        words: 'Google recorded that the machine was deleted',
      };
    }
    /**
     Pause before the next ask, short enough not to overrun the bound.
     */
    const pauseMs = Math.max(
      1,
      Math.min(
        gcloudAnswerPauseMs(),
        deadline - Date.now(),
      ),
    );
    // oxlint-disable-next-line no-await-in-loop -- deliberate wait for a late operation before asking again
    await wait(pauseMs,);
  }
}

//endregion Asking for the operations
