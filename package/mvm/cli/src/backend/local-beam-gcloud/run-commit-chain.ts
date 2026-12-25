/**
 The virtual provider's `run-commit`: one local preflight, then the cheapest
 offer of the kind the job's declared needs select that has room, this
 workstation first while the `LXO` lines admit the job and last when its load
 passed it over, each provider reached through
 its `run-commit` port and recorded in the provider record.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type MachineKind,
  type VirtualMachineNeed,
} from '../machine-kind.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import type { ProviderName, } from '../provider-records.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';
import type { RunCommitOutcome, } from '../run-commit/run-commit-outcome.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from '../run-commit/port.ts';
import {
  localRefusalReason,
  validateNameAcrossChain,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  localPriceLine,
  offerPriceLine,
} from './create-offer-lines.ts';
import { planCloudOffers, } from './create-offers.ts';
import { jobAsk, } from './job-ask.ts';
import { attemptWithRoom, } from './run-commit-provider-with-room.ts';
import { recordedRunCommitPort, } from './run-commit-record.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Arguments

/**
 The parsed arguments one virtual `run-commit` receives.
 */
export type VirtualRunCommitArgs = {
  readonly name?: string;
  readonly prefix?: string;
  readonly quotaWaitSeconds?: number;
  readonly vcpus?: number;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly pull?: readonly string[];
  readonly words: readonly string[];
};

/**
 Builds the provider create arguments an offer pinned.

 @param args - the offer's virtual create request

 @returns create arguments for one port's createMachine

 @example
 ```ts
 const create = createArgsFromOffer({ name: 'wt-e1', provisioningModel: 'SPOT', serverType: 'n4-highcpu-4', zone: 'z' });
 ```
 */
function createArgsFromOffer(args: VirtualCreateRequest,): RunCommitAttempt['create'] {
  return {
    ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
    ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
    ...(args.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...(args.cpuTier === undefined ? {} : { cpuTier: args.cpuTier, }),
    ...(args.location === undefined ? {} : { location: args.location, }),
    ...(args.serverType === undefined ? {} : { serverType: args.serverType, }),
    ...(args.provisioningModel === undefined ? {} : { provisioningModel: args.provisioningModel, }),
  };
}

//endregion Arguments

//region Attempts

/**
 Why one provider cannot carry a `run-commit` job, in words a person reads.

 @param provider - provider word a port was looked up for

 @returns the sentence naming what cannot work there and why

 @example
 ```ts
 runCommitPortAbsenceReason('gcloud-run');
 ```
 */
function runCommitPortAbsenceReason(provider: ProviderName,): string {
  if (provider === 'gcloud-run') {
    return 'a Google Cloud Run job has no standing filesystem between executions and refuses file push and pull, so run-commit cannot prepare its checkout and run in it over several steps or bring a named result file back';
  }
  return 'this build has no run-commit port for it';
}

/**
 Builds this run's ordered provider attempts: this workstation when the kind's
 local route can run and the `LXO` lines admit the job, then every cloud offer of
 that kind in hourly price order that has a run-commit port, then this
 workstation when its load alone passed it over.

 @param ctx - virtual context

 @param kind - machine kind the job's needs select

 @param machineName - ephemeral machine name without mvm's prefix

 @param needs - validated needs

 @param args - parsed run-commit arguments

 @param noteLocalHadNoRoom - records that this workstation cannot run the job

 @param notePassover - records one offer that cannot run the job, with why

 @param rl - logger

 @returns the ordered attempts
 */
async function buildRunCommitAttempts({
  args,
  ctx,
  kind,
  machineName,
  needs,
  noteLocalHadNoRoom,
  notePassover,
  rl,
}: {
  readonly args: VirtualRunCommitArgs;
  readonly ctx: VirtualContext;
  readonly kind: MachineKind;
  readonly machineName: string;
  readonly needs: readonly VirtualMachineNeed[];
  readonly noteLocalHadNoRoom: () => void;
  readonly notePassover: (reason: string,) => void;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<readonly RunCommitAttempt[]> {
  /**
   Attempts collected in the order they will be tried.
   */
  const attempts: RunCommitAttempt[] = [];
  /**
   Providers already recorded as passed over, so several offers of one provider
   name it once.
   */
  const skippedProviders = new Set<ProviderName>();
  /**
   Adds one provider port to the attempts, wrapped in the provider record.
   */
  function addAttempt({
    answerLine,
    create,
    port,
    provider,
  }: {
    readonly answerLine?: string;
    readonly create: RunCommitAttempt['create'];
    readonly port?: RunCommitPort;
    readonly provider: ProviderName;
  },): void {
    if (port === undefined) {
      if (!skippedProviders.has(provider)) {
        skippedProviders.add(provider,);
        /**
         Sentence naming what cannot work on this provider and why.
         */
        const reason = runCommitPortAbsenceReason(provider,);
        rl.info(`not trying the ${provider} provider for this run-commit: ${reason}`,);
        notePassover(`the ${provider} provider: ${reason}`,);
      }
      return;
    }
    attempts.push({
      ...(answerLine === undefined ? {} : { answerLine, }),
      create,
      port: recordedRunCommitPort({
        ctx,
        machineName,
        port,
        provider,
      },),
      provider,
    },);
  }
  /**
   Why this workstation's load passed it over, or empty text.
   */
  const loadReason = { said: '', };
  /**
   Whether the local route of this kind can run, and whether it takes the job
   before every other place or only after them.
   */
  const localAdmitted = await (async function localReady(): Promise<'no' | 'yes' | 'last'> {
    /**
     Toolchain answer of this kind's local route.
     */
    const toolchain = (kind === 'container')
      ? await ctx.containerToolchain()
      : await ctx.toolchain();
    if (!toolchain.usable) {
      rl.info(`not trying this workstation for a ${kind} run-commit: ${toolchain.reason}`,);
      notePassover(`this workstation (${kind === 'container' ? 'podman' : 'libvirt'}): ${toolchain.reason}`,);
      noteLocalHadNoRoom();
      return 'no';
    }
    /**
     This machine's readings at the moment of the run.
     */
    const probe = await ctx.probeResources();
    ctx.logReadings(probe,);
    /**
     Why the machine is passed over, or empty text.
     */
    const reason = localRefusalReason({
      ask: jobAsk({
        kind,
        ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
        ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
      },),
      probe,
    },);
    if (reason === '')
      return 'yes';
    loadReason.said = reason;
    rl.info(`trying this workstation for a ${kind} run-commit only after every other place: ${reason}`,);
    return 'last';
  })();
  /**
   Adds this workstation's local route of this kind.
   */
  function addLocalAttempt(): void {
    /**
     Local provider and port of this kind.
     */
    const local = (kind === 'container')
      ? {
        port: ctx.runCommitPorts
          .get('podman',),
        provider: 'podman' as const,
      }
      : {
        port: ctx.runCommitPorts
          .get('libvirt',),
        provider: 'libvirt' as const,
      };
    /**
     Port of this workstation's local route, when this build has one.
     */
    const localPort = local.port;
    addAttempt({
      answerLine: localPriceLine({
        kind,
        pricedOn: localDateString(ctx.now(),),
      },),
      create: createArgsFromOffer({
        name: machineName,
        ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
        ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
      },),
      ...(localPort === undefined ? {} : { port: localPort, }),
      provider: local.provider,
    },);
  }
  if (localAdmitted === 'yes')
    addLocalAttempt();
  /**
   The virtual create request cloud offers are priced and ordered from.
   */
  const offerArgs: VirtualCreateRequest = {
    name: machineName,
    needs,
    ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
    ...(args.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
  };
  /**
   Beam's published tier prices read at this choice.
   */
  const beamPrices = await ctx.readBeamPriceList();
  /**
   Compute Engine prices for a virtual-machine job, or the named absence for a container job.
   */
  const gcloudPrices = (kind === 'virtual-machine')
    ? await ctx.readGcloudPriceList()
    : {
      reason: 'a container job uses no Compute Engine offer',
      status: 'unavailable' as const,
    };
  /**
   Compute Engine offers for a virtual-machine job.
   */
  const gcloudOffers = (kind === 'virtual-machine')
    ? await (async function listGcloud(): Promise<readonly GcloudPricedOffer[]> {
      try {
        return await ctx.listGcloudOffers({
          args: offerArgs,
          prices: gcloudPrices,
        },);
      }
      catch (error: unknown) {
        /**
         Why no Google Cloud offer stands among the attempts.
         */
        const reason = `its offers could not be listed: ${caughtValueText(error,)}`;
        rl.info(`not trying the gcloud provider for this run-commit: ${reason}`,);
        notePassover(`the gcloud provider: ${reason}`,);
        return [];
      }
    })()
    : [];
  /**
   Cloud Run prices for a container job, or the named absence for a virtual-machine job.
   */
  const cloudRunPrices = (kind === 'container')
    ? await ctx.readCloudRunPriceList()
    : {
      reason: 'a virtual machine job uses no Cloud Run offer',
      status: 'unavailable' as const,
    };
  /**
   Cloud Run offers for a container job.
   */
  const cloudRunOffers = (kind === 'container')
    ? await (async function listCloudRun(): Promise<readonly CloudRunPricedOffer[]> {
      try {
        return await ctx.listCloudRunOffers({
          args: offerArgs,
          prices: cloudRunPrices,
        },);
      }
      catch (error: unknown) {
        /**
         Why no Cloud Run offer stands among the attempts.
         */
        const reason = `its offers could not be listed: ${caughtValueText(error,)}`;
        rl.info(`not trying the gcloud-run provider for this run-commit: ${reason}`,);
        notePassover(`the gcloud-run provider: ${reason}`,);
        return [];
      }
    })()
    : [];
  /**
   Every cloud offer of the needed kind in hourly price order.
   */
  const plan = planCloudOffers({
    args: offerArgs,
    beamPrices,
    cloudRunOffers,
    cloudRunPrices,
    // A run-commit names no image, so no place is left out for one.
    exclusions: new Map(),
    gcloudOffers,
    gcloudPrices,
  },);
  for (const note of plan.notes)
    rl.info(note,);
  for (const offer of plan.offers) {
    /**
     Port of the provider this offer runs on, when this build has one.
     */
    const offerPort = ctx.runCommitPorts
      .get(offer.provider,);
    addAttempt({
      answerLine: offerPriceLine(offer,),
      create: createArgsFromOffer(offer.args,),
      ...(offerPort === undefined ? {} : { port: offerPort, }),
      provider: offer.provider,
    },);
  }
  // Passed over for its load alone, this workstation still runs the job when no other place takes it.
  if (localAdmitted === 'last') {
    if (ctx.runCommitPorts
      .has((kind === 'container') ? 'podman' : 'libvirt',))
      addLocalAttempt();
    else {
      notePassover(`this workstation (${kind === 'container' ? 'podman' : 'libvirt'}): ${loadReason.said}`,);
      noteLocalHadNoRoom();
    }
  }
  return attempts;
}

//endregion Attempts

//region Operation

/**
 Runs one command line on the cheapest offer of the kind the job needs through
 the virtual provider, records the provider that ran it and returns its status.

 @param args - parsed run-commit arguments

 @param ctx - virtual context

 @returns the command's exit status and whether its machine is gone

 @example
 ```ts
 const outcome = await runCommitOverChain({ args: { words: ['uname'] }, ctx });
 ```
 */
export async function runCommitOverChain({
  args,
  ctx,
}: {
  readonly args: VirtualRunCommitArgs;
  readonly ctx: VirtualContext;
},): Promise<RunCommitOutcome> {
  /**
   Logger scoped to this run.
   */
  const rl = tagged({
    tag: 'runCommitOverChain',
    l,
  },);
  /**
   Validated needs the job declared.
   */
  const needs = validateVirtualMachineNeeds(args.needs ?? [],);
  /**
   Kind the job's needs select.
   */
  const kind = machineKindForNeeds(needs,);
  return await runCommitWithPorts({
    args: {
      ...args,
      needs,
    },
    attemptsFor: async function virtualAttempts({
      notePassover,
      plan,
    }) {
      /**
       Offers passed over, kept here too for the refusal that names them.
       */
      const passovers: string[] = [];
      /**
       Whether this workstation could not take the job.
       */
      const workstation = { hadNoRoom: false, };
      /**
       Every offer this job may run on, in price order.
       */
      const attempts = await buildRunCommitAttempts({
        args,
        ctx,
        kind,
        machineName: plan.machineName,
        needs,
        noteLocalHadNoRoom: function noteNoRoom(): void {
          workstation.hadNoRoom = true;
        },
        notePassover: function notePassoverTwice(reason: string,): void {
          passovers.push(reason,);
          notePassover(reason,);
        },
        rl,
      },);
      // With no offer at all, the core says so itself.
      if (attempts.length === 0)
        return attempts;
      return [
        await attemptWithRoom({
          attempts,
          ctx,
          localHadNoRoom: workstation.hadNoRoom,
          machineName: plan.machineName,
          passovers,
          ...(args.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
          rl,
          templateName: plan.templateName,
        },),
      ];
    },
    logName: 'runCommitOverChain',
    validateName: validateNameAcrossChain,
  },);
}

//endregion Operation
