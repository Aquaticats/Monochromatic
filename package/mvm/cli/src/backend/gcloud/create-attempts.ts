/**
 Running the ordered zone attempts of one Google Cloud create: spot first,
 standard in the same zone on a capacity refusal, the next zone on a standard
 capacity refusal, the quota wait or immediate refusal on a quota refusal, and
 cleanup of what a failed, interrupted or unreadable create left.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  gcloudNetworkRoute,
  type GcloudNetworkRoute,
} from './config.ts';
import { readCreateAnswer, } from './create-answer.ts';
import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
  createMayStandSentence,
  outcomeAfterRefusal,
} from './create-cleanup.ts';
import {
  gcloudCreateArgs,
  gcloudLabelsOf,
} from './create-arguments.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { describeGcloudCreate, } from './create-size-line.ts';
import {
  MODELS_TO_TRY,
  type GcloudCreateAttempt,
  type GcloudCreatePlan,
  type GcloudProvisioningModel,
} from './create-size.ts';
import {
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  gcloudQuotaAcceptedLine,
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

//endregion Constants

//region Result types

/**
 The machine one create attempt made, with the line naming its size and price.

 @example
 ```ts
 const made: GcloudMadeMachine = { attempt, line, machine, model: 'SPOT' };
 ```
 */
export type GcloudMadeMachine = {
  /**
   Zone and type attempt that made the machine.
   */
  readonly attempt: GcloudCreateAttempt;
  /**
   Size line the create logged and returns.
   */
  readonly line: string;
  /**
   Machine read from the create answer.
   */
  readonly machine: GcloudMachine;
  /**
   Provisioning model that accepted the request.
   */
  readonly model: GcloudProvisioningModel;
};

/**
 The outcome of one create attempt run: the machine made, or an interruption.

 @example
 ```ts
 const outcome: GcloudCreateOutcome = { interrupted: false, made };
 ```
 */
export type GcloudCreateOutcome = {
  /**
   Whether a signal interrupted the create before a machine was made.
   */
  readonly interrupted: boolean;
  /**
   The machine made, absent when a signal interrupted the create.
   */
  readonly made?: GcloudMadeMachine;
};

//endregion Result types

//region Create attempts

/**

 Runs every ordered zone attempt of one Google Cloud create, handling signals,
 quota waits, capacity fallbacks and failed-create cleanup.

 @param fullName - full machine name with mvm's prefix

 @param image - image the caller named, if any

 @param labels - labels the machine and its disk carry

 @param name - requested machine name without mvm's prefix

 @param plan - ordered zone attempts and floors

 @param project - the project the commands run in

 @param publicKey - trimmed host public key line

 @param route - network route the backend uses

 @param rl - logger the create reports through

 @param zones - ordered selected zone names

 @returns the machine made, with its size line

 @throws Error when every zone refused or failed, a create failed, an answer was
 unreadable, or a quota wait ended on its deadline

 @example
 ```ts
 const made = await runGcloudCreateAttempts({ fullName: 'mvm-dev', labels: 'mvm=true', name: 'dev', plan, project, publicKey, route, rl, zones });
 ```
 */
export async function runGcloudCreateAttempts({
  fullName,
  image,
  labels,
  name,
  plan,
  project,
  publicKey,
  quotaWaitSeconds,
  route,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly image?: string;
  readonly labels: string;
  readonly name: string;
  readonly plan: GcloudCreatePlan;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly quotaWaitSeconds?: number;
  readonly route: GcloudNetworkRoute;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<GcloudCreateOutcome> {
  /**
   What this create has done so far.
   */
  const state: {
    readonly refusals: string[];
    made?: GcloudMadeMachine;
    interrupted?: NodeJS.Signals;
  } = { refusals: [], };
  /**
   What the quota wait has done so far.
   */
  const quotaWait: GcloudQuotaWaitState = { told: false, };
  /**
   Signal handed to the running command so an interruption kills it.
   */
  const abort = new AbortController();
  /**
   Handler for both signals an interruption arrives as.

   @param signal - the signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (state.interrupted !== undefined)
      return;
    state.interrupted = signal;
    abort.abort();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Removes the two signal handlers once this create is done with them.
   */
  function detachSignals(): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  for (const attempt of plan.attempts) {
    if ((state.interrupted !== undefined) || (state.made !== undefined))
      break;
    /**
     Whether a standard capacity refusal in this zone moves the create to the
     next zone rather than the next model in this one.
     */
    let nextZone = false;
    for (const model of MODELS_TO_TRY) {
      if ((state.interrupted !== undefined) || (state.made !== undefined)
        || nextZone)
        break;
      for (;;) {
        if (state.interrupted !== undefined)
          break;
        /**
         The size line this attempt logs before asking Google Cloud.
         */
        const line = describeGcloudCreate({
          attempt,
          floors: plan.floors,
          fullName,
          model,
        },);
        rl.info(line,);
        /**
         What this attempt's create command answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- one create attempt at a time, so a quota refusal waits and retries the same request
        const answer = await runGcloud({
          args: [
            'compute',
            'instances',
            'create',
            fullName,
            ...gcloudCreateArgs({
              attempt,
              ...((image === undefined) ? {} : { image, }),
              labels,
              model,
              projectArgs: project.projectArgs,
              publicKey,
              route,
            },),
          ],
          deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
          signal: abort.signal,
        },);
        if (state.interrupted !== undefined)
          break;
        if ((!answer.timedOut) && (answer.status === 0)) {
          /**
           What reading the create answer found.
           */
          const read = readCreateAnswer({
            answer,
            project,
          },);
          if (read.machine === undefined) {
            /**
             What discarding a machine this unreadable answer may have left
             came to.
             */
            // oxlint-disable-next-line no-await-in-loop -- one bounded removal before reporting the failure
            const outcome = await discardFailedGcloudCreate({
              fullName,
              project,
              rl,
              zones,
            },);
            detachSignals();
            throw new Error(
              `creating ${name} failed on Google Cloud as ${attempt.machineType} in ${attempt.zone} (${model}) after an answer this code could not read: ${read.problem}.${
                discardFailedCreateSentence({
                  fullName,
                  name,
                  outcome,
                },)
              }`,
            );
          }
          if (quotaWait.told) {
            rl.info(gcloudQuotaAcceptedLine({
              fullName,
              model,
              zone: attempt.zone,
            },),);
          }
          state.made = {
            attempt,
            line,
            machine: read.machine,
            model,
          };
          break;
        }
        if ((!answer.timedOut) && isQuotaExceededRefusal(answer,)) {
          /**
           Whether the quota refusal retries the same request or ends on a
           signal.
           */
          // oxlint-disable-next-line no-await-in-loop -- one refusal waits for room before the same request is tried again
          const next = await handleGcloudQuotaRefusal({
            answer,
            fullName,
            model,
            name,
            project,
            quotaWait,
            ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
            requestVcpus: attempt.vcpus,
            rl,
            signal: abort.signal,
            zone: attempt.zone,
            zones,
          },);
          if (next === 'interrupted')
            break;
          continue;
        }
        if ((!answer.timedOut) && isZoneCapacityRefusal(answer,)) {
          /**
           What discarding any machine this refusal left came to.
           */
          // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying the next model or zone
          const outcome = await discardFailedGcloudCreate({
            fullName,
            project,
            rl,
            zones,
          },);
          state.refusals
            .push(
            `${attempt.machineType} in ${attempt.zone} (${model}): ${gcloudFailureText({
              answer,
              project: project.id,
            },)}${discardFailedCreateSentence({
              fullName,
              name,
              outcome,
            },)}`,
            );
          rl.info(
            `${attempt.machineType} in ${attempt.zone} on ${model} was refused for capacity; ${
              (model === 'SPOT')
                ? 'trying standard in the same zone'
                : 'trying the next zone'
            }`,
          );
          if (model === 'STANDARD') {
            nextZone = true;
          }
          break;
        }
        /**
         Why this create failed, masked.
         */
        const reason = gcloudFailureText({
          answer,
          project: project.id,
        },);
        /**
         Whether the refusal says another machine already holds this name.
         */
        const nameTaken = (!answer.timedOut) && isNameTakenRefusal(answer,);
        detachSignals();
        /**
         What became of any machine this refusal left; a name conflict leaves
         another caller's machine alone.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded removal of the machine this refusal may have left
        const outcome = await outcomeAfterRefusal({
          fullName,
          nameTaken,
          project,
          rl,
          zones,
        },);
        throw new Error(
          `creating ${name} on Google Cloud as ${attempt.machineType} in ${attempt.zone} (${model}) failed: ${reason}.${
            (nameTaken)
              ? ` ${createMayStandSentence({ name, },)}`
              : discardFailedCreateSentence({
                fullName,
                name,
                outcome,
              },)
          }`,
        );
      }
    }
  }
  if (state.interrupted !== undefined) {
    /**
     The signal that interrupted this create.
     */
    const signal = state.interrupted;
    detachSignals();
    rl.info(`received ${signal} while creating ${fullName}; removing any machine of that name this create left`,);
    /**
     What became of the machine of this create's name.
     */
    const outcome = await discardFailedGcloudCreate({
      fullName,
      project,
      rl,
      zones,
    },);
    /**
     What discarding left came to, in words.
     */
    const removed = discardFailedCreateSentence({
      fullName,
      name,
      outcome,
    },);
    process.stderr
      .write(`mvm: the create of ${fullName} on Google Cloud was interrupted by ${signal}.${removed === '' ? ` ${fullName} was not left on Google Cloud's listing.` : removed}\n`,);
    process.kill(
      process.pid,
      signal,
    );
    return { interrupted: true, };
  }
  detachSignals();
  if (state.made === undefined) {
    throw new Error(
      `creating ${name} failed: no Google Cloud zone could take a machine: ${state.refusals
        .length
        === 0 ? 'no zone answered' : state.refusals
          .join('; ',)}`,
    );
  }
  return {
    interrupted: false,
    made: state.made,
  };
}

//endregion Create attempts
