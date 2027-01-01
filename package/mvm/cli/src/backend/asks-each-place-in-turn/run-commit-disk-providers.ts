/**
 Why a provider cannot take a `run-commit` job at all, or cannot take one that
 asks for a disk size, in the words a person reads.

 @module
 */

import { providersWithoutDiskSize, } from '../disk-size-providers.ts';
import {
  type LocalAdmission,
  admitThisWorkstation,
} from './run-commit-local-admission.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { MachineKind, } from '../machine-kind.ts';
import { PROVIDER_NAMES, } from '../provider-record-types.ts';
import type { ProviderName, } from '../provider-records.ts';
import type { VirtualRunCommitArgs, } from './run-commit-chain-arguments.ts';
import type { Passover, } from '../run-commit/run-commit-plan.ts';

export { passoverReasonOf, } from '../run-commit/run-commit-plan.ts';

/**
 Passover for an offer whose provider listing could not be read.

 @param reason - sentence naming the provider and what failed

 @returns the passover record

 @example
 ```ts
 listingFailedPassover('the gcloud provider: its offers could not be listed');
 ```
 */
export function listingFailedPassover(reason: string,): Passover {
  return {
    kind: 'listing-failed',
    reason,
  };
}

/**
 Passover for an offer left out because of the size asked for.

 @param reason - sentence naming the provider and the size reason

 @returns the passover record

 @example
 ```ts
 sizeAskedPassover('the beam provider: cannot choose a disk size');
 ```
 */
export function sizeAskedPassover(reason: string,): Passover {
  return {
    kind: 'size-asked',
    reason,
  };
}

//region Sentences

/**
 Why one provider cannot carry a `run-commit` job, in words a person reads.

 @param provider - provider word a port was looked up for

 @returns the sentence naming what cannot work there and why

 @example
 ```ts
 runCommitPortAbsenceReason('gcloud-run');
 ```
 */
export function runCommitPortAbsenceReason(provider: ProviderName,): string {
  if (provider === 'gcloud-run') {
    return 'a Google Cloud Run job has no standing filesystem between executions and refuses file push and pull, so run-commit cannot prepare its checkout and run in it over several steps or bring a named result file back';
  }
  return 'this build has no run-commit port for it';
}

/**
 Finds the providers a disk size leaves out of a `run-commit` and reports each
 one once.

 @param diskGiB - disk size asked, or omitted when none was asked

 @param notePassover - records each passed-over provider for the refusal

 @param rl - logger

 @returns the excluded providers with their sentences

 @example
 ```ts
 const excluded = diskProvidersPassedOver({ diskGiB: 100, notePassover, rl });
 ```
 */
export function diskProvidersPassedOver({
  diskGiB,
  notePassover,
  rl,
}: {
  readonly diskGiB?: number;
  readonly notePassover: (passover: Passover,) => void;
  readonly rl: { readonly info: (message: string,) => void; };
},): ReadonlyMap<ProviderName, string> {
  /**
   Providers left out because a disk size was asked and they cannot choose one.
   */
  const diskExcluded = providersWithoutDiskSize({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    providers: PROVIDER_NAMES,
  },);
  for (const [provider, reason] of diskExcluded) {
    rl.info(`not trying the ${provider} provider for this run-commit: ${reason}`,);
    notePassover(sizeAskedPassover(`the ${provider} provider: ${reason}`,),);
  }
  return diskExcluded;
}

/**
 Decides whether this workstation is asked for one `run-commit` job, passing
 over a provider that cannot choose the disk size asked.

 @param args - parsed run-commit arguments

 @param ctx - virtual context

 @param kind - kind of machine the job runs on

 @param notePassover - records each passed-over provider for the refusal

 @param rl - logger

 @returns when this workstation is asked

 @example
 ```ts
 const admission = await admitRunCommitWorkstation({ args, ctx, kind, notePassover, rl });
 ```
 */
export async function admitRunCommitWorkstation({
  args,
  ctx,
  kind,
  notePassover,
  rl,
}: {
  readonly args: VirtualRunCommitArgs;
  readonly ctx: VirtualContext;
  readonly kind: MachineKind;
  readonly notePassover: (passover: Passover,) => void;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<LocalAdmission> {
  /**
   Providers left out because a disk size was asked and they cannot choose one.
   */
  const diskExcluded = diskProvidersPassedOver({
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    notePassover,
    rl,
  },);
  /**
   This workstation's route for this kind of job.
   */
  const route = (kind === 'container') ? 'podman' : 'libvirt';
  /**
   Why this workstation's route is left out for the disk size, when it is.
   */
  const diskReason = diskExcluded.get(route,);
  if (diskReason !== undefined) {
    return {
      order: 'never',
      reason: diskReason,
      sizeAsked: true,
    };
  }
  return await admitThisWorkstation({
    ctx,
    kind,
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
}

//endregion Sentences
