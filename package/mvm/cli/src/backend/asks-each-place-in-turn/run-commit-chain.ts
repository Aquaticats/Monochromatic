/**
 The virtual provider's `run-commit`: one local preflight, then the first offer
 with room in the order the offers are worth trying, this
 workstation first while the `LXO` lines admit the job and last when its load
 passed it over, each provider reached through
 its `run-commit` port and recorded in the provider record.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  machineNameFor,
  namedTemplateNameFor,
  templateNameFor,
} from '../run-commit/run-commit-name-words.ts';
import { nameLimitsOfProvider, } from '../run-commit/place-name-limits.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type MachineKind,
  type VirtualMachineNeed,
} from '../machine-kind.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import type { ProviderName, } from '../provider-records.ts';
import { keepingNoNewTemplate, } from '../run-commit/port-that-keeps-no-new-template.ts';
import { runCommitWithPorts, } from '../run-commit/run-commit-core.ts';
import type { RunCommitOutcome, } from '../run-commit/run-commit-outcome.ts';
import type {
  RunCommitAttempt,
  RunCommitPort,
} from '../run-commit/port.ts';
import { validateNameAcrossChain, } from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  localPriceLine,
  offerPriceLine,
} from './create-offer-lines.ts';
import { gatherCloudOffers, } from './gather-offers.ts';
import { askOrder, } from './creation-order.ts';
import { admitThisWorkstation, } from './run-commit-local-admission.ts';
import { placesTooOldForTheBuildTools, } from './run-commit-places-too-old-for-the-build-tools.ts';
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
  readonly quietReport?: boolean;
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
    ...(args.needs === undefined ? {} : { needs: args.needs, }),
    ...(args.serverType === undefined ? {} : { serverType: args.serverType, }),
    ...(args.provisioningModel === undefined ? {} : { provisioningModel: args.provisioningModel, }),
    ...(args.awsMarket === undefined ? {} : { awsMarket: args.awsMarket, }),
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

 @param root - worktree folder the run starts in

 @returns the ordered attempts
 */
async function buildRunCommitAttempts({
  args,
  ctx,
  digest,
  explicitTemplateName,
  kind,
  legacyTemplateName,
  machineName,
  needs,
  noteLocalHadNoRoom,
  notePassover,
  rl,
  root,
  words,
}: {
  readonly args: VirtualRunCommitArgs;
  readonly ctx: VirtualContext;
  readonly digest: string;
  readonly explicitTemplateName?: string;
  readonly kind: MachineKind;
  readonly legacyTemplateName?: string;
  readonly machineName: string;
  readonly needs: readonly VirtualMachineNeed[];
  readonly noteLocalHadNoRoom: () => void;
  readonly notePassover: (reason: string,) => void;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly root: string;
  readonly words: string;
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
    /**
     Limits of the place this attempt goes to.
     */
    const limits = nameLimitsOfProvider(provider,);
    const templateName = (explicitTemplateName === undefined)
      ? templateNameFor({
        digest,
        limits,
        words,
      },)
      : namedTemplateNameFor({
        limits,
        name: explicitTemplateName,
      },);
    attempts.push({
      ...(answerLine === undefined ? {} : { answerLine, }),
      create,
      machineName: machineNameFor({
        limits,
        words,
      },),
      port: recordedRunCommitPort({
        ctx,
        port,
        provider,
      },),
      provider,
      templateName,
      ...((explicitTemplateName !== undefined) && (templateName !== explicitTemplateName)
        ? { templateNameShortenedFrom: explicitTemplateName, }
        : {}),
      ...((legacyTemplateName === undefined) ? {} : { legacyTemplateName, }),
    },);
  }
  /**
   This workstation's route for this kind of job.
   */
  const route = (kind === 'container') ? 'podman' : 'libvirt';
  /**
   Whether the local route of this kind can run, and whether it takes the job
   before every other place or only after them.
   */
  const admission = await admitThisWorkstation({
    ctx,
    kind,
    ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
    ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
  },);
  if (admission.order === 'never') {
    rl.info(`not trying this workstation for a ${kind} run-commit: ${admission.reason}`,);
    notePassover(`this workstation (${route}): ${admission.reason}`,);
    noteLocalHadNoRoom();
  }
  if (admission.order === 'last')
    rl.info(`trying this workstation for a ${kind} run-commit only after every other place: ${admission.reason}`,);
  /**
   Why this workstation's load passed the job over, or empty text when this
   workstation is not last.
   */
  const lastReason = (admission.order === 'last') ? admission.reason : '';
  /**
   The places this run-commit asks, in the order the chain asks them.
   */
  const order = askOrder({ standing: admission.order, },);
  /**
   Whether this workstation is the last place asked, so the job still has it
   when no other place takes it.
   */
  const workstationLast = order.at(-1,) === 'this-workstation';
  /**
   Adds this workstation's local route of this kind.
   */
  function addLocalAttempt(): void {
    /**
     Port of this workstation's local route, when this build has one.
     */
    const localPort = ctx.runCommitPorts
      .get(route,);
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
      provider: route,
    },);
  }
  if (order.at(0,) === 'this-workstation')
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
   Places whose system cannot run the build tools this command needs. A
   run-commit names no image, so no place is left out for one.
   */
  const exclusions = await placesTooOldForTheBuildTools({
    root,
    words: args.words,
  },);
  if (kind === 'container') {
    for (const reason of exclusions.values())
      notePassover(reason,);
  }
  /**
   Every cloud offer this job may run on, in the order they are worth trying.
   All are read before the first is asked, because a run that finds no room waits
   and asks all of them again.
   */
  const plan = await gatherCloudOffers({
    args: offerArgs,
    ctx,
    exclusions,
    listingFailed: function noteProviderLeftOut({
      provider,
      reason,
    },) {
      /**
       Why no offer of this provider stands among the attempts.
       */
      const why = `its offers could not be listed: ${reason}`;
      rl.info(`not trying the ${provider} provider for this run-commit: ${why}`,);
      notePassover(`the ${provider} provider: ${why}`,);
    },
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
      ...(offerPort === undefined ? {} : {
        port: ((kind === 'container') && (offer.kind === 'virtual-machine'))
          ? keepingNoNewTemplate(offerPort,)
          : offerPort,
      }),
      provider: offer.provider,
    },);
  }
  // Passed over for its load alone, this workstation still runs the job when no other place takes it.
  if (workstationLast) {
    if (ctx.runCommitPorts
      .has(route,))
      addLocalAttempt();
    else {
      notePassover(`this workstation (${route}): ${lastReason}`,);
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
      args: sizedArgs,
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
        args: sizedArgs,
        ctx,
        digest: plan.digest,
        ...((plan.explicitTemplateName === undefined) ? {} : { explicitTemplateName: plan.explicitTemplateName, }),
        kind,
        ...((plan.legacyTemplateName === undefined) ? {} : { legacyTemplateName: plan.legacyTemplateName, }),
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
        root: plan.root,
        words: plan.words,
      },);
      // With no offer at all, the core says so itself.
      if (attempts.length === 0)
        return attempts;
      return [
        await attemptWithRoom({
          attempts,
          ctx,
          localHadNoRoom: workstation.hadNoRoom,
          passovers,
          ...(sizedArgs.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: sizedArgs.quotaWaitSeconds, }),
          rl,
        },),
      ];
    },
    logName: 'runCommitOverChain',
    ...((kind === 'virtual-machine') ? { recordedSize: {}, } : {}),
    validateName: validateNameAcrossChain,
  },);
}

//endregion Operation
