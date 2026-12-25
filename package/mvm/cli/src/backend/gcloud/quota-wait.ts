/**
 Waiting for room under Google Cloud's project quota, the two lines a wait
 prints, the bounded pause between two tries, and the refusal a create reports
 when the wait ends.

 The quota limit is read at run time through `gcloud quotas info describe`, never
 typed into mvm as a number. A refusal for one machine family in one region is
 handled before this wait, because another family or region may still have room.
 This wait runs when a refusal is for the whole project's processor quota or
 when a pass over the priced options ends without a machine and at least one
 option refused for a family-and-region quota, even when other options had no
 place; it then goes through all options again. A quota refusal is not a
 capacity refusal: spot and standard consume the same CPU quota, so the wait
 retries the same request instead of asking for standard.

 @module
 */

import { QUOTA_WAIT_WAY_OUT, } from '../quota-wait-way-out.ts';
import { discardFailedGcloudCreate, } from './create-cleanup.ts';
import {
  GcloudCreateFailureError,
  gcloudFailureText
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { buildQuotaRefusalMessage, } from './quota-refusal.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';

//region Constants

/**
 Delay between two tries at a full quota, in milliseconds: as long as Beam's
 quota wait (`QUOTA_RETRY_INTERVAL_MS` in `../beam/quota-wait.ts`), for the
 reason and the measurement written there.
 */
export const GCLOUD_QUOTA_RETRY_INTERVAL_MS = 20_000;

/**
 Environment variable overriding {@link GCLOUD_QUOTA_RETRY_INTERVAL_MS}, in
 milliseconds, for a caller that needs retries sooner; invalid or non-positive
 values keep the default.
 */
export const GCLOUD_QUOTA_RETRY_INTERVAL_ENV = 'MVM_GCLOUD_QUOTA_RETRY_MS';

/**
 Reads the delay between two quota retries.

 @returns milliseconds from {@link GCLOUD_QUOTA_RETRY_INTERVAL_ENV}, or
 {@link GCLOUD_QUOTA_RETRY_INTERVAL_MS} when unset or unusable

 @example
 ```ts
 gcloudQuotaRetryIntervalMs(); // GCLOUD_QUOTA_RETRY_INTERVAL_MS without the variable
 ```
 */
export function gcloudQuotaRetryIntervalMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[GCLOUD_QUOTA_RETRY_INTERVAL_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : GCLOUD_QUOTA_RETRY_INTERVAL_MS;
}

/**
 Milliseconds in one second, the factor between a caller's seconds and a
 deadline in milliseconds.
 */
export const GCLOUD_MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region State and lines

/**
 What one create's wait for room under Google Cloud's quota has done so far:
 when it began, when the caller's deadline passes, and whether it printed its
 one waiting line.
 */
export type GcloudQuotaWaitState = {
  startedAt?: number;
  deadlineAt?: number;
  told: boolean;
};

/**
 The one line a create prints when it starts waiting for room.

 @param deadlineSeconds - caller's wait deadline in seconds, or omitted when none was given

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model the wait retries

 @param otherOptionsHadNoPlace - whether other options of the pass were refused for capacity or left out

 @param reason - Google Cloud's own refusal words, masked

 @param requestVcpus - virtual CPUs the request needs

 @param zone - zone the create keeps retrying in

 @returns the waiting line

 @example
 ```ts
 gcloudQuotaWaitStartLine({ fullName: 'mvm-dev', model: 'SPOT', reason: 'Quota exceeded', requestVcpus: 4, zone: 'us-central1-a' });
 ```
 */
export function gcloudQuotaWaitStartLine({
  deadlineSeconds,
  fullName,
  model,
  otherOptionsHadNoPlace,
  reason,
  requestVcpus,
  zone,
}: {
  readonly deadlineSeconds?: number;
  readonly fullName: string;
  readonly model: string;
  readonly otherOptionsHadNoPlace?: boolean;
  readonly reason: string;
  readonly requestVcpus: number;
  readonly zone: string;
},): string {
  /**
   How the wait ends, in words.
   */
  const until = (deadlineSeconds === undefined)
    ? 'the process receives SIGINT or SIGTERM'
    : `${String(deadlineSeconds,)} seconds pass`;
  /**
   Note that other options of the pass had no place, when any did.
   */
  const otherOptionsClause = (otherOptionsHadNoPlace === true)
    ? '; other options had no place'
    : '';
  return `waiting for room on Google Cloud for ${fullName} in ${zone} on the ${model} model: Google Cloud's project quota refused a request for ${String(requestVcpus,)} vCPUs (${reason})${otherOptionsClause}; retrying until Google Cloud accepts it or ${until}; ${QUOTA_WAIT_WAY_OUT}`;
}

/**
 The one line a create prints when Google Cloud accepts a request after waiting.

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model that accepted the request

 @param zone - zone that accepted the request

 @returns the accepted line

 @example
 ```ts
 gcloudQuotaAcceptedLine({ fullName: 'mvm-dev', model: 'SPOT', zone: 'us-central1-a' });
 ```
 */
export function gcloudQuotaAcceptedLine({
  fullName,
  model,
  zone,
}: {
  readonly fullName: string;
  readonly model: string;
  readonly zone: string;
},): string {
  return `Google Cloud accepted ${fullName} in ${zone} after waiting for room; creating it on the ${model} model now`;
}

//endregion State and lines

//region Waiting

/**
 Resolves after a delay or as soon as the abort signal fires, clearing the timer
 so a signalled wait holds no handle.

 @param delayMs - longest the wait may last in milliseconds

 @param signal - abort signal that ends the wait at once

 @example
 ```ts
 await waitForGcloudQuotaRetry({ delayMs: 1_000, signal: abort.signal });
 ```
 */
function waitForGcloudQuotaRetry({
  delayMs,
  signal,
}: {
  readonly delayMs: number;
  readonly signal: AbortSignal;
},): Promise<void> {
  if (signal.aborted)
    return Promise.resolve();
  /**
   Promise and resolver that end this wait once.
   */
  const {
    promise,
    resolve,
  } = Promise.withResolvers<void>();
  /**
   The timer that ends the delay, kept so abort can clear it.
   */
  const timer: {
    handle?: ReturnType<typeof setTimeout>;
  } = {};
  /**
   Ends this wait once, clearing the timer, removing the abort listener and
   resolving.
   */
  function finish(): void {
    if (timer.handle !== undefined)
      clearTimeout(timer.handle,);
    signal.removeEventListener(
      'abort',
      finish,
    );
    resolve();
  }
  timer.handle = setTimeout(
    finish,
    delayMs,
  );
  signal.addEventListener(
    'abort',
    finish,
    { once: true, },
  );
  return promise;
}

/**
 Handles one Google Cloud quota refusal of a create: removes anything the
 refusal left, prints the waiting line the first time, waits out its retry delay
 or its deadline, and throws the deadline refusal when the deadline has passed.

 @param answer - what the refused create answered

 @param fullName - full machine name the create asked for

 @param model - provisioning model the create keeps retrying

 @param name - requested machine name without mvm's prefix

 @param otherOptionsHadNoPlace - whether other options of the pass were refused for capacity or left out

 @param project - the project the commands run in

 @param quotaWait - what this create's wait has done so far

 @param quotaWaitSeconds - longest this create waits in seconds, or omitted for no deadline

 @param requestVcpus - virtual CPUs the request needs

 @param rl - logger the wait reports through

 @param signal - abort signal that ends the wait when the create is interrupted

 @param zone - zone the create keeps retrying in

 @param zones - ordered selected zones for the machine counts

 @returns `retry` to try the same request again, or `interrupted` when a signal ended the wait

 @example
 ```ts
 const next = await handleGcloudQuotaRefusal({ answer, fullName: 'mvm-dev', model: 'SPOT', name: 'dev', project, quotaWait, requestVcpus: 4, rl, signal, zone, zones });
 ```
 */
export async function handleGcloudQuotaRefusal({
  answer,
  fullName,
  model,
  name,
  otherOptionsHadNoPlace,
  project,
  quotaWait,
  quotaWaitSeconds,
  requestVcpus,
  rl,
  signal,
  zone,
  zones,
}: {
  readonly answer: GcloudAnswer;
  readonly fullName: string;
  readonly model: string;
  readonly name: string;
  readonly otherOptionsHadNoPlace?: boolean;
  readonly project: GcloudProject;
  readonly quotaWait: GcloudQuotaWaitState;
  readonly quotaWaitSeconds?: number;
  readonly requestVcpus: number;
  readonly rl: GcloudLog;
  readonly signal: AbortSignal;
  readonly zone: string;
  readonly zones: readonly string[];
},): Promise<'interrupted' | 'retry'> {
  /**
   Removes any machine or disk this refusal may have left.

   @returns what discarding came to
   */
  async function discard(): Promise<Awaited<ReturnType<typeof discardFailedGcloudCreate>>> {
    return await discardFailedGcloudCreate({
      fullName,
      project,
      rl,
      zones,
    },);
  }
  /**
   Google Cloud's own refusal words, masked, for the waiting line.
   */
  const reason = gcloudFailureText({
    answer,
    project: project.id,
  },);
  if (quotaWait.startedAt === undefined) {
    if (quotaWaitSeconds === 0) {
      /**
       What discarding the refusal left came to.
       */
      const outcome = await discard();
      throw new GcloudCreateFailureError({
        kind: 'quota',
        message: await buildQuotaRefusalMessage({
          answer,
          fullName,
          name,
          outcome,
          project,
          quotaWaitSeconds,
          waited: 'zero',
          zones,
        },),
      });
    }
    /**
     What discarding the refusal left came to.
     */
    const outcome = await discard();
    if (outcome.failure !== '') {
      throw new GcloudCreateFailureError({
        kind: 'quota',
        message: await buildQuotaRefusalMessage({
          answer,
          fullName,
          name,
          outcome,
          project,
          ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
          waited: 'none',
          zones,
        },),
      },);
    }
    /**
     The moment this wait for room began.
     */
    const startedAt = Date.now();
    quotaWait.startedAt = startedAt;
    if (quotaWaitSeconds !== undefined) {
      quotaWait.deadlineAt = startedAt + (quotaWaitSeconds * GCLOUD_MILLISECONDS_PER_SECOND);
    }
    quotaWait.told = true;
    rl.info(gcloudQuotaWaitStartLine({
      ...((quotaWaitSeconds === undefined) ? {} : { deadlineSeconds: quotaWaitSeconds, }),
      fullName,
      model,
      ...((otherOptionsHadNoPlace === undefined) ? {} : { otherOptionsHadNoPlace, }),
      reason,
      requestVcpus,
      zone,
    },),);
  }
  else {
    if ((quotaWait.deadlineAt !== undefined) && (Date.now() >= quotaWait.deadlineAt)) {
      /**
       What discarding the refusal left came to.
       */
      const outcome = await discard();
      throw new GcloudCreateFailureError({
        kind: 'quota',
        message: await buildQuotaRefusalMessage({
          answer,
          fullName,
          name,
          outcome,
          project,
          ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
          waited: 'deadline',
          zones,
        },),
      });
    }
    /**
     What discarding the refusal left came to.
     */
    const outcome = await discard();
    if (outcome.failure !== '') {
      throw new GcloudCreateFailureError({
        kind: 'quota',
        message: await buildQuotaRefusalMessage({
          answer,
          fullName,
          name,
          outcome,
          project,
          ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
          waited: 'none',
          zones,
        },),
      },);
    }
  }
  if (signal.aborted)
    return 'interrupted';
  /**
   Interval between quota retries.
   */
  const retryIntervalMs = gcloudQuotaRetryIntervalMs();
  /**
   Milliseconds left before this wait's deadline, or one retry interval when the
   caller gave no deadline.
   */
  const remaining = (quotaWait.deadlineAt === undefined)
    ? retryIntervalMs
    : Math.max(
      0,
      quotaWait.deadlineAt - Date.now(),
    );
  /**
   How long this retry waits before trying the same request again.
   */
  const delayMs = Math.min(
    retryIntervalMs,
    remaining,
  );
  if (delayMs > 0) {
    await waitForGcloudQuotaRetry({
      delayMs,
      signal,
    },);
  }
  if (signal.aborted)
    return 'interrupted';
  if ((quotaWait.deadlineAt !== undefined) && (Date.now() >= quotaWait.deadlineAt)) {
    /**
     What discarding the refusal left came to.
     */
    const outcome = await discard();
    throw new GcloudCreateFailureError({
      kind: 'quota',
      message: await buildQuotaRefusalMessage({
        answer,
        fullName,
        name,
        outcome,
        project,
        ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
        waited: 'deadline',
        zones,
      },),
    },);
  }
  return 'retry';
}

//endregion Waiting
