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

import { VM_PREFIX, } from '../../config.ts';
import {
  reportQuotaWait,
  type QuotaWaitHolders,
  type QuotaWaitReportState,
} from '../quota-wait-report.ts';
import {
  callerPrefixOf,
  discardFailedGcloudCreate,
} from './create-cleanup.ts';
import {
  GcloudCreateFailureError,
  gcloudFailureText,
  regionNamedInQuotaRefusal,
} from './failure.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import { listGcloudMachines, } from './machine-presence.ts';
import { quotaRefOf, } from './quota-read.ts';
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
export type GcloudQuotaWaitState = QuotaWaitReportState;

/**
 Reads the processors Google Cloud's running mvm machines hold now, and how
 many of them carry the caller's prefix.

 @param name - requested machine name without mvm's prefix

 @param project - project the machines stand in

 @param zones - ordered selected zones to list

 @returns what is known, or why the listing or a machine's size could not be read

 @example
 ```ts
 await gcloudQuotaWaitHolders({ name: 'dev', project, zones });
 ```
 */
export async function gcloudQuotaWaitHolders({
  name,
  project,
  zones,
}: {
  readonly name: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<QuotaWaitHolders> {
  /**
   Caller's machine-name prefix.
   */
  const callerPrefix = callerPrefixOf(name,);
  try {
    /**
     Machines the selected zones list now.
     */
    const machines = await listGcloudMachines({
      project,
      zones,
    },);
    /**
     Running machines, which hold the project's processors.
     */
    const running = machines.filter(function isRunning(machine,) {
      return machine.status === 'running';
    },);
    if (running.length === 0)
      return {
        callerPrefix,
        parts: [{
          callerVcpus: 0,
          known: true,
          mvmVcpus: 0,
          provider: 'Google Cloud',
        },],
      };
    /**
     Types of the running machines' sizes, read best effort from the kept
     answers or the provider.
     */
    const types = await gcloudMachineTypes({
      project,
      wanted: running.map(function wantedOf(machine,) {
        return {
          name: machine.machineType,
          zone: machine.zone,
        };
      },),
      zones: [...new Set(running.map(function zoneOf(machine,) {
        return machine.zone;
      },),),],
    },);
    /**
     Offered type record by zone and name.
     */
    const typeByNameAndZone = new Map(types.map(function pair(type,) {
      return [`${type.zone}\u0000${type.name}`, type,] as const;
    },),);
    let mvmVcpus = 0;
    let callerVcpus = 0;
    for (const machine of running) {
      /**
       Offered type record of this machine's size, when one was read.
       */
      const type = typeByNameAndZone.get(`${machine.zone}\u0000${machine.machineType}`,);
      if (type === undefined) {
        return {
          callerPrefix,
          parts: [{
            known: false,
            provider: 'Google Cloud',
            why: `the processor count of ${machine.fullName} is not known because its machine type ${machine.machineType} was not offered in ${machine.zone}`,
          },],
        };
      }
      mvmVcpus += type.vcpus;
      if (machine.fullName.slice(VM_PREFIX.length,).startsWith(callerPrefix,))
        callerVcpus += type.vcpus;
    }
    return {
      callerPrefix,
      parts: [{
        callerVcpus,
        known: true,
        mvmVcpus,
        provider: 'Google Cloud',
      },],
    };
  }
  catch (error: unknown) {
    return {
      callerPrefix,
      parts: [{
        known: false,
        provider: 'Google Cloud',
        why: Error.isError(error,) ? error.message : String(error,),
      },],
    };
  }
}

/**
 The shared description of one Google Cloud quota refusal: where the wait is,
 which quota is full and the provider's own words.

 @param answer - what the refused create answered

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model the wait retries

 @param otherOptionsHadNoPlace - whether other options of the pass had no place

 @param project - project the commands run in

 @param requestVcpus - virtual CPUs the request needs

 @param zone - zone the create keeps retrying in

 @returns the description a wait line prints

 @example
 ```ts
 gcloudQuotaWaitDescription({ answer, fullName: 'mvm-dev', model: 'SPOT', project, requestVcpus: 4, zone: 'us-central1-a' });
 ```
 */
export function gcloudQuotaWaitDescription({
  answer,
  fullName,
  model,
  otherOptionsHadNoPlace,
  project,
  requestVcpus,
  zone,
}: {
  readonly answer: GcloudAnswer;
  readonly fullName: string;
  readonly model: string;
  readonly otherOptionsHadNoPlace?: boolean;
  readonly project: GcloudProject;
  readonly requestVcpus: number;
  readonly zone: string;
},): {
  readonly chosenBackend: string;
  readonly lead: string;
  readonly quota: string;
  readonly reason: string;
  readonly requestVcpus: number;
  readonly shortLead: string;
} {
  /**
   Refusal words of the answer, masked.
   */
  const text = `${answer.stderr}${answer.stdout}`;
  /**
   Quota name the refusal quoted, empty when it quoted none.
   */
  const metric = quotaRefOf(text,);
  /**
   Region the refusal named, empty when it named none.
   */
  const region = regionNamedInQuotaRefusal(text,);
  /**
   Where the full quota stands, in words.
   */
  const where = (metric === 'CPUS_ALL_REGIONS')
    ? 'for all regions'
    : ((region === '')
      ? (metric === '')
        ? 'in no region this refusal named'
        : 'in a region this refusal did not name'
      : `in region ${region}`);
  /**
   Which quota is full, or what is not known about it.
   */
  const quota = (metric === '')
    ? `Google Cloud's project quota refused ${String(requestVcpus,)} vCPUs, and the quota's name is not known; zone ${zone}`
    : `Quota '${metric}' is full ${where} for ${String(requestVcpus,)} vCPUs requested in ${zone}`;
  /**
   Note that other options of the pass had no place, when any did.
   */
  const other = (otherOptionsHadNoPlace === true) ? '; other options had no place' : '';
  return {
    chosenBackend: 'gcloud',
    lead: `on Google Cloud for ${fullName} in ${zone} on the ${model} model${other}`,
    quota,
    reason: gcloudFailureText({
      answer,
      project: project.id,
    },),
    requestVcpus,
    shortLead: `Google Cloud for ${fullName}`,
  };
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
  tries,
  zone,
}: {
  readonly fullName: string;
  readonly model: string;
  readonly tries?: number;
  readonly zone: string;
},): string {
  const counted = (tries === undefined) ? '' : `: ${String(tries,)} ${(tries === 1) ? 'try was' : 'tries were'} refused`;
  return `Google Cloud accepted ${fullName} in ${zone} after waiting for room${counted}; creating it on the ${model} model now`;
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
   Current moment of this refusal.
   */
  const now = Date.now();
  /**
   The shared description of this wait's place, full quota and refusal words.
   */
  const description = gcloudQuotaWaitDescription({
    answer,
    fullName,
    model,
    ...((otherOptionsHadNoPlace === undefined) ? {} : { otherOptionsHadNoPlace, }),
    project,
    requestVcpus,
    zone,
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
    const startedAt = now;
    quotaWait.startedAt = startedAt;
    if (quotaWaitSeconds !== undefined) {
      quotaWait.deadlineAt = startedAt + (quotaWaitSeconds * GCLOUD_MILLISECONDS_PER_SECOND);
    }
    quotaWait.told = true;
    quotaWait.tries = 1;
    await reportQuotaWait({
      acceptedClause: 'Google Cloud accepts it',
      callerPrefix: callerPrefixOf(name,),
      ...((quotaWaitSeconds === undefined) ? {} : { deadlineSeconds: quotaWaitSeconds, }),
      description,
      forced: true,
      now,
      readHolders: async function readHolders() {
        return await gcloudQuotaWaitHolders({
          name,
          project,
          zones,
        },);
      },
      rl,
      state: quotaWait,
    },);
  }
  else {
    quotaWait.tries = (quotaWait.tries ?? 1) + 1;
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
    await reportQuotaWait({
      acceptedClause: 'Google Cloud accepts it',
      callerPrefix: callerPrefixOf(name,),
      ...((quotaWaitSeconds === undefined) ? {} : { deadlineSeconds: quotaWaitSeconds, }),
      description,
      now,
      readHolders: async function readHolders() {
        return await gcloudQuotaWaitHolders({
          name,
          project,
          zones,
        },);
      },
      rl,
      state: quotaWait,
    },);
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
