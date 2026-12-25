/**
 Which provider's machine a virtual `run-commit` gets: the offers in their
 order, a provider whose quota refused giving way to the others, and a wait for
 whichever has room first once a pass over the offers found none.

 The provider-neutral core walks one list once and ends on its last refusal.
 This provider has several places to run a job, so it makes the machine here and
 hands the core the one attempt that got it.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  beamQuotaRetryIntervalMs,
  MILLISECONDS_PER_SECOND,
} from '../beam/quota-wait.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import {
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from '../gcloud/failure.ts';
import { gcloudQuotaRetryIntervalMs, } from '../gcloud/quota-wait.ts';
import { kindOfGcloudRunCommitFailure, } from '../gcloud/run-commit-failure.ts';
import { isLocalCapacityFailure, } from '../local-capacity-failure.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import { runCommitExhaustedMessage, } from '../run-commit/run-commit-refusal-message.ts';
import type { CreatedMachine, } from '../types.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import type { OfferFailureKind, } from './create-failure-kinds.ts';

//region Quota refusals

/**
 Offers of this workstation, which has no quota to wait for.
 */
const WORKSTATION_PROVIDERS: ReadonlySet<string> = new Set([
  'libvirt',
  'podman',
],);

/**
 How far one create refusal says a provider's quota reaches: not a quota at all,
 everything the provider offers, or one machine family of one Google Cloud
 region.
 */
type QuotaReach = 'none' | 'one-family' | 'whole-provider';

/**
 Reads how far the quota behind one create refusal reaches.

 Google Cloud's own words in the message say whether the quota is the project's
 or one family's in one region, read as its own create reads them. A Beam account
 quota covers every tier.

 @param error - what the provider's create threw

 @param provider - provider that threw it

 @returns the reach of the quota

 @example
 ```ts
 quotaReachOf({ error: new BeamCreateFailureError({ kind: 'account-quota', message: 'full' }), provider: 'beam' }); // 'whole-provider'
 ```
 */
function quotaReachOf({
  error,
  provider,
}: {
  readonly error: unknown;
  readonly provider: string;
},): QuotaReach {
  if (provider === 'beam') {
    return (kindOfBeamCreateFailure(error,) === 'account-quota') ? 'whole-provider' : 'none';
  }
  if (provider === 'gcloud') {
    if (kindOfGcloudRunCommitFailure(error,) !== 'quota')
      return 'none';
    return (optionQuotaRefusalOf({
      status: 1,
      stderr: caughtValueText(error,),
      stdout: '',
      timedOut: false,
    },) === NO_OPTION_QUOTA_REFUSAL)
      ? 'whole-provider'
      : 'one-family';
  }
  if (provider === 'beam-container') {
    return (kindOfContainerRouteFailure(error,) === 'quota') ? 'whole-provider' : 'none';
  }
  return 'none';
}

/**
 Whether two offers draw on the same family quota: the same provider, region,
 provisioning model and machine family.

 @param refused - offer whose family quota refused

 @param other - offer still to be asked

 @returns whether asking the other would ask the same quota again

 @example
 ```ts
 drawsOnSameFamilyQuota({ other, refused });
 ```
 */
function drawsOnSameFamilyQuota({
  other,
  refused,
}: {
  readonly other: RunCommitAttempt;
  readonly refused: RunCommitAttempt;
},): boolean {
  /**
   Region, model and family of one offer, joined for comparing.
   */
  function quotaOf({ create, }: RunCommitAttempt,): string {
    /**
     Zone the offer pinned, whose region ends before its last hyphen.
     */
    const location = create.location ?? '';
    return [
      location.slice(
        0,
        location.lastIndexOf('-',),
      ),
      create.provisioningModel ?? '',
      (create.serverType ?? '').split('-',)[0],
    ].join('/',);
  }
  return (other.provider === refused.provider) && (quotaOf(other,) === quotaOf(refused,));
}

//endregion Quota refusals

/**
 Reads the kind of one refused create as the all-full question asks it.

 @param error - what the provider's create threw

 @param provider - provider that threw it

 @returns the failure kind

 @example
 ```ts
 failureKindOf({ error: new Error('no answer'), provider: 'gcloud' }); // 'outage'
 ```
 */
function failureKindOf({
  error,
  provider,
}: {
  readonly error: unknown;
  readonly provider: string;
},): OfferFailureKind {
  if (provider === 'beam')
    return kindOfBeamCreateFailure(error,);
  if (provider === 'gcloud') {
    /**
     Kind the Google Cloud run-commit create gave its failure.
     */
    const kind = kindOfGcloudRunCommitFailure(error,);
    return ((kind === 'capacity') || (kind === 'quota')) ? kind : 'outage';
  }
  if (WORKSTATION_PROVIDERS.has(provider,))
    return isLocalCapacityFailure(error,) ? 'capacity' : 'outage';
  return kindOfContainerRouteFailure(error,);
}

//region One pass

/**
 What one pass over the offers came to.
 */
type OfferPass = {
  /**
   The offer that made the machine, with what the core needs of it.
   */
  readonly made?: {
    readonly attempt: RunCommitAttempt;
    readonly created: CreatedMachine;
    readonly templatePresent: boolean;
  };
  /**
   One sentence per refused offer, in the order asked.
   */
  readonly refusals: readonly string[];
  /**
   Providers that refused for a quota.
   */
  readonly quotaRefused: ReadonlySet<string>;
  /**
   What kind each refusal was, by the provider that refused.
   */
  readonly kinds: readonly {
    readonly kind: OfferFailureKind;
    readonly provider: string;
  }[];
  /**
   What the last refused create threw.
   */
  readonly lastError?: unknown;
  /**
   Whether the last refusal ends the run, so no wait follows it.
   */
  readonly ended: boolean;
};

/**
 Asks the offers in order until one makes the machine. A refusal for a whole
 provider's quota leaves that provider's other offers out of this pass, and a
 refusal for one family's quota puts them behind the other providers' offers.

 @param attempts - offers in price order

 @param machineName - ephemeral machine name without mvm's prefix

 @param report - says one line of progress

 @param templateName - worktree template name

 @returns what the pass came to

 @example
 ```ts
 const pass = await askOffers({ attempts, machineName: 'wt-e1', report, templateName: 'wt' });
 ```
 */
async function askOffers({
  attempts,
  machineName,
  report,
  templateName,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly machineName: string;
  readonly report: (line: string,) => void;
  readonly templateName: string;
},): Promise<OfferPass> {
  /**
   Refusals in the order asked.
   */
  const refusals: string[] = [];
  /**
   Providers that refused for a quota.
   */
  const quotaRefused = new Set<string>();
  /**
   Kind of each refusal, by provider.
   */
  const kinds: {
    readonly kind: OfferFailureKind;
    readonly provider: string;
  }[] = [];
  /**
   Offers still to ask, and what the last refusal threw.
   */
  const state: {
    queue: readonly RunCommitAttempt[];
    lastError?: unknown;
  } = { queue: attempts, };
  while (state.queue
    .length
    > 0) {
    /**
     The next offer, and those behind it.
     */
    const [
      attempt,
      ...rest
    ] = state.queue;
    if (attempt === undefined)
      break;
    state.queue = rest;
    /**
     Whether this provider already holds the worktree template.
     */
    // oxlint-disable-next-line no-await-in-loop -- offers are asked one at a time, stopping at the first that answers
    const templatePresent = (await attempt.port
      .listTemplates()).includes(templateName,);
    /**
     Full provider machine name.
     */
    const fullName = attempt.port
      .fullNameOf(machineName,);
    try {
      /**
       What the provider create answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one create at a time
      const created = await attempt.port
        .createMachine({
          ...attempt.create,
          name: machineName,
          templateName,
          templatePresent,
        },);
      return {
        ended: false,
        made: {
          attempt,
          created,
          templatePresent,
        },
        kinds,
        quotaRefused,
        refusals,
      };
    }
    catch (error: unknown) {
      /**
       What this refusal said, in words a person reads.
       */
      const reason = caughtValueText(error,);
      refusals.push(`${attempt.provider}: ${reason}`,);
      state.lastError = error;
      kinds.push({
        kind: failureKindOf({
          error,
          provider: attempt.provider,
        },),
        provider: attempt.provider,
      },);
      /**
       How far the refusing quota reaches.
       */
      const reach = quotaReachOf({
        error,
        provider: attempt.provider,
      },);
      if ((reach === 'none') && (!attempt.port
        .isRecoverableCreateFailure(error,))) {
        return {
          ended: true,
          kinds,
          lastError: error,
          quotaRefused,
          refusals,
        };
      }
      report(`the ${attempt.provider} create did not take ${fullName}: ${reason}`,);
      if (reach === 'none')
        continue;
      quotaRefused.add(attempt.provider,);
      if (reach === 'whole-provider') {
        state.queue = rest.filter(function ofAnotherProvider(other,) {
          return other.provider !== attempt.provider;
        },);
        continue;
      }
      /**
       Offers that another family, region or model may still take.
       */
      const open = rest.filter(function asksAnotherQuota(other,) {
        return !drawsOnSameFamilyQuota({
          other,
          refused: attempt,
        },);
      },);
      state.queue = [
        ...open.filter(function ofAnotherProvider(other,) {
          return other.provider !== attempt.provider;
        },),
        ...open.filter(function ofThisProvider(other,) {
          return other.provider === attempt.provider;
        },),
      ];
    }
  }
  return {
    ended: false,
    kinds,
    lastError: state.lastError,
    quotaRefused,
    refusals,
  };
}

//endregion One pass

//region Waiting for room

/**
 Makes the machine on the first offer that has room. When a pass over the offers
 makes none and a provider refused for its quota, the cloud offers are asked
 again until one makes it or the caller's deadline passes.

 Each provider is asked with a quota wait of zero, so none waits by itself while
 another has room. The first pass that finds this workstation, Beam and Google
 Cloud all full tells the owner, once for the run.

 @param ctx - virtual context, which tells the owner and keeps the records

 @param localHadNoRoom - whether this workstation was passed over before any create

 @param attempts - offers in the order they are first asked, at least one

 @param machineName - ephemeral machine name without mvm's prefix

 @param passovers - offers passed over before any create, with why

 @param quotaWaitSeconds - longest the wait may last, or omitted to wait until a signal ends the process

 @param rl - logger

 @param templateName - worktree template name

 @returns one attempt whose machine already stands, for the core to drive

 @throws Error naming every refusal and passover when no offer makes the machine

 @example
 ```ts
 const attempt = await attemptWithRoom({ attempts, machineName: 'wt-e1', passovers: [], rl, templateName: 'wt' });
 ```
 */
export async function attemptWithRoom({
  attempts,
  ctx,
  localHadNoRoom,
  machineName,
  passovers,
  quotaWaitSeconds,
  rl,
  templateName,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly ctx: VirtualContext;
  readonly localHadNoRoom: boolean;
  readonly machineName: string;
  readonly passovers: readonly string[];
  readonly quotaWaitSeconds?: number;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly templateName: string;
},): Promise<RunCommitAttempt> {
  /**
   The offers as asked, none of them waiting at its own provider.
   */
  const unwaiting = attempts.map(function withoutOwnWait(attempt,): RunCommitAttempt {
    return {
      ...attempt,
      create: {
        ...attempt.create,
        quotaWaitSeconds: 0,
      },
    };
  },);
  /**
   The offers of the pass to come, and when the wait for room began.
   */
  const state: {
    offers: readonly RunCommitAttempt[];
    waitingSince?: number;
    ownerTold: boolean;
  } = {
    offers: unwaiting,
    ownerTold: false,
  };
  for (;;) {
    /**
     Whether this pass asks again after a wait, when its refusals are not news.
     */
    const askingAgain = state.waitingSince !== undefined;
    /**
     What asking the offers came to.
     */
    // oxlint-disable-next-line no-await-in-loop -- one pass, then one pause, then the next
    const pass = await askOffers({
      attempts: state.offers,
      machineName,
      report: function sayOnce(line,): void {
        if (!askingAgain)
          rl.info(line,);
      },
      templateName,
    },);
    if (pass.made !== undefined) {
      const {
        attempt,
        created,
        templatePresent,
      } = pass.made;
      return {
        ...attempt,
        port: {
          ...attempt.port,
          createMachine: function alreadyMade(): Promise<CreatedMachine> {
            return Promise.resolve(created,);
          },
          listTemplates: function asSeenByTheCreate(): Promise<readonly string[]> {
            return Promise.resolve(templatePresent ? [templateName,] : [],);
          },
        },
      };
    }
    /**
     Full name every cloud provider knows the machine by.
     */
    const fullName = `mvm-${machineName}`;
    if ((!state.ownerTold) && allProvidersFull({
      beamKinds: pass.kinds
        .filter(function onBeam({ provider, },) {
          return (provider === 'beam') || (provider === 'beam-container');
        },)
        .map(function kindOf({ kind, },) {
          return kind;
        },),
      gcloudKinds: pass.kinds
        .filter(function onGoogle({ provider, },) {
          return provider === 'gcloud';
        },)
        .map(function kindOf({ kind, },) {
          return kind;
        },),
      localCapacityRefusal: localHadNoRoom || pass.kinds
        .some(function fullHere({
          kind,
          provider,
        },) {
          return WORKSTATION_PROVIDERS.has(provider,) && (kind === 'capacity');
        },),
    },)) {
      state.ownerTold = true;
      // oxlint-disable-next-line no-await-in-loop -- told once, before the wait begins
      await tellOwnerAllFull({
        ctx,
        name: machineName,
        refusals: [
          ...passovers,
          ...pass.refusals,
        ],
      },);
    }
    /**
     Whether the deadline the caller gave has passed.
     */
    const deadlineAt = (quotaWaitSeconds === undefined)
      ? undefined
      : (state.waitingSince ?? Date.now()) + (quotaWaitSeconds * MILLISECONDS_PER_SECOND);
    /**
     Providers this pass saw full.
     */
    const full = [...pass.quotaRefused,];
    if (pass.ended || (full.length === 0)
      || ((deadlineAt !== undefined) && (Date.now() >= deadlineAt))) {
      if ((pass.refusals
        .length
        === 1) && (passovers.length === 0))
        throw pass.lastError;
      /**
       How long the run waited, when its deadline ended a wait.
       */
      const waited = (askingAgain && (!pass.ended) && (full.length > 0))
        ? `. It waited ${String(quotaWaitSeconds,)} seconds for room before the deadline passed`
        : '';
      throw new Error(
        `${
          runCommitExhaustedMessage({
            fullName,
            passovers,
            refusals: pass.refusals,
          },)
        }${waited}`,
        { cause: pass.lastError, },
      );
    }
    if (!askingAgain) {
      state.waitingSince = Date.now();
      /**
       How the wait ends, in words.
       */
      const until = (quotaWaitSeconds === undefined)
        ? 'the process receives SIGINT or SIGTERM'
        : `${String(quotaWaitSeconds,)} seconds pass`;
      rl.info(
        `waiting for room for ${fullName}: ${full.join(' and ',)} refused for a full quota; asking every cloud offer again until one has room or ${until}`,
      );
    }
    // The record kept for the owner holds the name a next create claims.
    // oxlint-disable-next-line no-await-in-loop -- cleared before the next pass claims the name again
    await ctx.records
      .remove(machineName,);
    state.offers = unwaiting.filter(function inACloud(attempt,) {
      return !WORKSTATION_PROVIDERS.has(attempt.provider,);
    },);
    /**
     Pause before the next pass, the shortest retry interval of the two providers.
     */
    const interval = Math.min(
      beamQuotaRetryIntervalMs(),
      gcloudQuotaRetryIntervalMs(),
    );
    // oxlint-disable-next-line no-await-in-loop -- one pause between two passes
    await wait((deadlineAt === undefined)
      ? interval
      : Math.max(
        0,
        Math.min(
          interval,
          deadlineAt - Date.now(),
        ),
      ),);
  }
}

//endregion Waiting for room
