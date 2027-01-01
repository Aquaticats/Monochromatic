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
import { callerPrefixOf, } from '../gcloud/create-cleanup.ts';
import { gcloudQuotaRetryIntervalMs, } from '../gcloud/quota-wait.ts';
import {
  reportQuotaWait,
  type QuotaWaitHolders,
  type QuotaWaitReportState,
} from '../quota-wait-report.ts';
import type { VmInfo, } from '../../list.ts';
import {
  isProviderName,
  type ProviderName,
} from '../provider-records.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import type { RunCommitLockHolder, } from '../run-commit/run-commit-locks.ts';
import { RunCommitNoMachineError, } from '../run-commit/no-machine-refusal.ts';
import { askOffers, } from './run-commit-offer-pass.ts';
import { runCommitExhaustedMessage, } from '../run-commit/run-commit-refusal-message.ts';
import type { CreatedMachine, } from '../types.ts';
import type { VirtualContext, } from './chain-types.ts';
import { tellOwnerAllFull, } from './create-all-full.ts';
import {
  offersLeftOpen,
  quotaReachOf,
  type QuotaDraw,
} from './offers-a-full-quota-leaves-open.ts';
import {
  everyPlaceFull,
  failureKindOf,
  WORKSTATION_PROVIDERS,
  type ProviderRefusalKind,
  refusalsNotAboutRoom,
} from './run-commit-quota-refusals.ts';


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

 @param lockHolder - holder of the lock names this run holds

 @param passovers - offers passed over before any create, with why

 @param quotaWaitSeconds - longest the wait may last, or omitted to wait until a signal ends the process

 @param rl - logger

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
  lockHolder,
  passovers,
  quotaWaitSeconds,
  rl,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly ctx: VirtualContext;
  readonly localHadNoRoom: boolean;
  readonly lockHolder: RunCommitLockHolder;
  readonly passovers: readonly string[];
  readonly quotaWaitSeconds?: number;
  readonly rl: { readonly info: (message: string,) => void; };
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
    report: QuotaWaitReportState;
  } = {
    offers: unwaiting,
    ownerTold: false,
    report: { told: false, },
  };
  /**
   Reads the processors mvm's running machines hold across the cloud providers
   this wait asks.

   @param callerPrefix - caller's machine-name prefix

   @returns what is known, or why it could not be read

   @example
   ```ts
   await readHolders('dev-');
   ```
   */
  async function readHolders(callerPrefix: string,): Promise<QuotaWaitHolders> {
    /**
     Cloud providers this wait asks.
     */
    /**
     Provider names of the cloud offers, narrowed to a provider this build knows.
     */
    const providerNames: ProviderName[] = state.offers
      .map(function providerOf(attempt,) {
        return attempt.provider;
      },)
      .filter(function isKnownProvider(provider: string,): provider is ProviderName {
        return isProviderName(provider,);
      },)
      .filter(function inACloud(provider,) {
        return !WORKSTATION_PROVIDERS.has(provider,);
      },);
    /**
     Cloud providers this wait asks, without duplicates.
     */
    const providers: ProviderName[] = [...new Set(providerNames,),];
    /**
     One holder part per provider, known or unknown.
     */
    const parts: QuotaWaitHolders['parts'][number][] = [];
    for (const provider of providers) {
      /**
       Processors running machines of this provider hold.
       */
      let mvmVcpus = 0;
      /**
       Processors running machines under the caller's prefix hold.
       */
      let callerVcpus = 0;
      /**
       Rows the provider's listing holds now, when it answered.
       */
      let rows: readonly VmInfo[] = [];
      /**
       Why this provider's count is not known, or empty text.
       */
      let unknown = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one provider's listing at a time
        rows = await ctx.providers[provider]
          .list();
      }
      catch (error: unknown) {
        parts.push({
          known: false,
          provider,
          why: `listing could not be read: ${caughtValueText(error,)}`,
        },);
        continue;
      }
      for (const row of rows) {
        /**
         Lower-cased state the provider's listing gave this machine.
         */
        const rowState = row.state
          .toLowerCase();
        if (rowState !== 'running')
          continue;
        if (row.vcpus === undefined) {
          unknown = `the processor count of ${row.name} is not known because the ${provider} listing names none`;
          break;
        }
        mvmVcpus += row.vcpus;
        /**
         Unprefixed machine name the listing gave.
         */
        const { name, } = row;
        if (name.startsWith(callerPrefix,)
          || name.startsWith(`mvm-${callerPrefix}`,))
          callerVcpus += row.vcpus;
      }
      parts.push((unknown === '')
        ? {
          callerVcpus,
          known: true,
          mvmVcpus,
          provider,
        }
        : {
          known: false,
          provider,
          why: unknown,
        },);
    }
    return {
      callerPrefix,
      parts,
    };
  }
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
      lockHolder,
      report: function sayOnce(line,): void {
        if (!askingAgain)
          rl.info(line,);
      },
    },);
    if (pass.made !== undefined) {
      /**
       The winning offer, its machine and whether it held the template.
       */
      const {
        attempt,
        created,
        machineName,
        templateName,
        templatePresent,
      } = pass.made;
      /**
       Refusals of other places that are not about room, such as a bad
       configuration, which the person is told of when the job runs here.
       */
      const notAboutRoom = WORKSTATION_PROVIDERS.has(attempt.provider,) ? refusalsNotAboutRoom(pass,) : [];
      if (notAboutRoom.length > 0)
        rl.info(`a cloud refused for a reason that is not room: ${notAboutRoom.join('; ',)}`,);
      if (attempt.templateNameShortenedFrom !== undefined)
        rl.info(`the template name ${attempt.templateNameShortenedFrom} is too long for ${attempt.provider}, so it is kept as ${templateName}`,);
      return {
        ...attempt,
        named: {
          created,
          machineName,
          templateName,
          templatePresent,
        },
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
    const firstNamed = state.offers[0]
      ?.machineName
      ?? 'run-e0000';
    /**
     Full name of the first offer machine.
     */
    const fullName = (state.offers[0] === undefined) ? `mvm-${firstNamed}` : state.offers[0]
      .port
      .fullNameOf(firstNamed,);
    if ((!state.ownerTold) && everyPlaceFull({
      kinds: pass.kinds,
      localHadNoRoom,
    },)) {
      state.ownerTold = true;
      // oxlint-disable-next-line no-await-in-loop -- told once, before the wait begins
      await tellOwnerAllFull({
        ctx,
        name: firstNamed,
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
      /**
       Whether every refused offer refused for lack of machines, so no machine
       could be had and the command was never started.
       */
      const noMachine = pass.everyRefusalHadNoMachine;
      if ((pass.refusals
        .length
        === 1) && (passovers.length === 0)) {
        if (noMachine)
          throw new RunCommitNoMachineError({
            cause: pass.lastError,
            message: caughtValueText(pass.lastError,),
          },);
        throw pass.lastError;
      }
      /**
       How long the run waited, when its deadline ended a wait.
       */
      const waited = (askingAgain
        && (!pass.ended)
        && (full.length > 0))
        ? `. It waited ${String(quotaWaitSeconds,)} seconds for room before the deadline passed`
        : '';
      /**
       Sentence naming every refused offer and every passed-over one.
       */
      const message = `${
        runCommitExhaustedMessage({
          fullName,
          passovers,
          refusals: pass.refusals,
        },)
      }${waited}`;
      throw noMachine
        ? new RunCommitNoMachineError({
          cause: pass.lastError,
          message,
        },)
        : new Error(
          message,
          { cause: pass.lastError, },
        );
    }
    /**
     Report state of this wait, shared with the other passes.
     */
    const { report, } = state;
    if (!askingAgain) {
      state.waitingSince = Date.now();
      report.startedAt = state.waitingSince;
      if (quotaWaitSeconds !== undefined) {
        report.deadlineAt = state.waitingSince
          + (quotaWaitSeconds * MILLISECONDS_PER_SECOND);
      }
      report.told = true;
    }
    report.tries = (report.tries ?? 0)
      + 1;
    /**
     Processors the first offer's create asks for, when it named any.
     */
    const offeredVcpus = state.offers[0]
      ?.create
      .vcpus;
    // oxlint-disable-next-line no-await-in-loop -- one report line after the pass that found no room
    await reportQuotaWait({
      acceptedClause: 'one cloud offer has room',
      callerPrefix: callerPrefixOf(firstNamed,),
      ...((quotaWaitSeconds === undefined) ? {} : { deadlineSeconds: quotaWaitSeconds, }),
      description: {
        chosenBackend: 'auto',
        lead: `for ${fullName}: ${full.join(' and ',)} refused for a full quota`,
        quota: `the quotas of ${full.join(' and ',)} are full; each refusal says which quota and where`,
        reason: pass.refusals
          .join('; ',),
        ...((offeredVcpus === undefined) ? {} : { requestVcpus: offeredVcpus, }),
        shortLead: `for ${fullName} on ${full.join(' and ',)}`,
      },
      forced: !askingAgain,
      now: Date.now(),
      readHolders: async function readHoldersForThisName() {
        return await readHolders(callerPrefixOf(firstNamed,),);
      },
      rl,
      state: report,
    },);
    // The record kept for the owner holds the name a next create claims.
    for (const offer of state.offers) {
      if (offer.machineName !== undefined) {
        // oxlint-disable-next-line no-await-in-loop -- cleared before the next pass claims the name again
        await ctx.records
          .remove(offer.machineName,);
      }
    }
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
