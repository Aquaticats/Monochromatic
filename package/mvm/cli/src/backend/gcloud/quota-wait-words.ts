/**
 The shared words of a Google Cloud quota wait: the processor holders read from
 the listing, the description of a refusal and the accepted line.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { QuotaWaitHolders, } from '../quota-wait-report.ts';
import { callerPrefixOf, } from './create-cleanup.ts';
import {
  gcloudFailureText,
  regionNamedInQuotaRefusal,
} from './failure.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import { listGcloudMachines, } from './machine-presence.ts';
import { quotaRefOf, } from './quota-read.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';

//region Holder counts and lines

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
      return [
        `${type.zone}\u0000${type.name}`,
        type,
      ] as const;
    },),);
    /**
     Processors all running mvm machines hold in the project.
     */
    let mvmVcpus = 0;
    /**
     Processors running mvm machines under the caller's prefix hold.
     */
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
      /**
       Machine name without mvm's prefix.
       */
      const unprefixed = machine.fullName
        .slice(VM_PREFIX.length,);
      if (unprefixed.startsWith(callerPrefix,))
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
        why: caughtValueText(error,),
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
    shortLead: `on Google Cloud for ${fullName}`,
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
  /**
   Clause naming the refused tries, or empty text when none was counted.
   */
  const counted = (tries === undefined) ? '' : `: ${String(tries,)} ${(tries === 1) ? 'try was' : 'tries were'} refused`;
  return `Google Cloud accepted ${fullName} in ${zone} after waiting for room${counted}; creating it on the ${model} model now`;
}


/**
 Logs the accepted line when a wait for room preceded the accepted request.

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model that accepted the request

 @param quotaWait - what the wait has done so far

 @param rl - logger the line prints through

 @param zone - zone that accepted the request

 @example
 ```ts
 sayGcloudQuotaAccepted({ fullName: 'mvm-dev', model: 'SPOT', quotaWait, rl, zone: 'us-central1-a' });
 ```
 */
export function sayGcloudQuotaAccepted({
  fullName,
  model,
  quotaWait,
  rl,
  zone,
}: {
  readonly fullName: string;
  readonly model: string;
  readonly quotaWait: {
    readonly told: boolean;
    readonly tries?: number;
  };
  readonly rl: {
    readonly info: (message: string,) => void;
  };
  readonly zone: string;
},): void {
  if (quotaWait.told) {
    rl.info(gcloudQuotaAcceptedLine({
      fullName,
      model,
      ...((quotaWait.tries === undefined) ? {} : { tries: quotaWait.tries, }),
      zone,
    },),);
  }
}

/**
 Logs the accepted line of a Google Cloud run-commit option when a wait for room
 preceded the accepted request.

 @param option - option whose model and zone accepted the request

 @param quotaWait - what the wait has done so far

 @param rl - logger the line prints through

 @param setup - run-commit setup naming the full machine

 @example
 ```ts
 sayGcloudRunCommitQuotaAccepted({ option, quotaWait, rl, setup });
 ```
 */
export function sayGcloudRunCommitQuotaAccepted({
  option,
  quotaWait,
  rl,
  setup,
}: {
  readonly option: {
    readonly attempt: {
      readonly zone: string;
    };
    readonly model: string;
  };
  readonly quotaWait: {
    readonly told: boolean;
    readonly tries?: number;
  };
  readonly rl: {
    readonly info: (message: string,) => void;
  };
  readonly setup: {
    readonly fullName: string;
  };
},): void {
  sayGcloudQuotaAccepted({
    fullName: setup.fullName,
    model: option.model,
    quotaWait,
    rl,
    zone: option.attempt
      .zone,
  },);
}

//endregion Holder counts and lines
