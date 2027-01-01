/**
 One pass over the offers of a run-commit chain: asking each place in order with
 its own names and telling its refusals apart.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { RunCommitAttempt, } from '../run-commit/port.ts';
import type { RunCommitLockHolder, } from '../run-commit/run-commit-locks.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  offersLeftOpen,
  quotaReachOf,
  type QuotaDraw,
} from './offers-a-full-quota-leaves-open.ts';
import {
  failureKindOf,
  WORKSTATION_PROVIDERS,
  type ProviderRefusalKind,
} from './run-commit-quota-refusals.ts';
import { runCommitRefusedForNoMachine, } from '../run-commit/no-machine-refusal.ts';

/**
 Holds this offer's template lock names and lists the provider's templates.

 @param attempt - offer whose provider is listed

 @param lockHolder - holder receiving the lock names

 @param newTemplateName - new template name for this offer's place

 @returns template names the provider lists
 */
async function holdAndListTemplates({
  attempt,
  lockHolder,
  newTemplateName,
}: {
  readonly attempt: RunCommitAttempt;
  readonly lockHolder: RunCommitLockHolder;
  readonly newTemplateName: string;
},): Promise<readonly string[]> {
  await lockHolder.hold({
    ...((attempt.legacyTemplateName === undefined) ? {} : { legacyTemplateName: attempt.legacyTemplateName, }),
    provider: attempt.provider,
    templateName: newTemplateName,
  },);
  return await attempt.port
    .listTemplates();
}

//region One pass

/**
 What one pass over the offers came to.
 */
export type OfferPass = {
  /**
   The offer that made the machine, with what the core needs of it.
   */
  readonly made?: {
    readonly attempt: RunCommitAttempt;
    readonly created: CreatedMachine;
    readonly machineName: string;
    readonly templateName: string;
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
  readonly kinds: readonly ProviderRefusalKind[];
  /**
   What the last refused create threw.
   */
  readonly lastError?: unknown;
  /**
   Whether every offer that refused in this pass refused for lack of machines,
   so no machine could be had and no command started.
   */
  readonly everyRefusalHadNoMachine: boolean;
  /**
   Whether the last refusal ends the run, so no wait follows it.
   */
  readonly ended: boolean;
};

/**
 What says which quota one attempt draws on.

 @param create - create arguments of the attempt

 @param provider - provider it asks

 @returns both, as a quota's reach is read from them

 @example
 ```ts
 whatAnAttemptDrawsOn(attempt).provider; // 'gcloud'
 ```
 */
function whatAnAttemptDrawsOn({
  create,
  provider,
}: RunCommitAttempt,): QuotaDraw {
  return {
    create,
    provider,
  };
}

/**
 Asks the offers in order until one makes the machine. A refusal for a quota
 leaves out of this pass the other offers that draw on the same one, and the rest
 keep the order of their prices.

 @param attempts - offers in price order

 @param lockHolder - holder of the lock names this run holds

 @param report - says one line of progress

 @returns what the pass came to

 @example
 ```ts
 const pass = await askOffers({ attempts, machineName: 'wt-e1', report, templateName: 'wt' });
 ```
 */
export async function askOffers({
  attempts,
  lockHolder,
  report,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly lockHolder: RunCommitLockHolder;
  readonly report: (line: string,) => void;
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
  const kinds: ProviderRefusalKind[] = [];
  /**
   Offers still to ask, what the last refusal threw, and whether every refusal
   so far left no machine to rent.
   */
  const state: {
    queue: readonly RunCommitAttempt[];
    lastError?: unknown;
    allNoMachine: boolean;
  } = {
    allNoMachine: true,
    queue: attempts,
  };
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
     Machine name this place built for the offer.
     */
    const machineName = attempt.machineName ?? 'run-e0000';
    /**
     Template name this place built for the offer.
     */
    const newTemplateName = attempt.templateName ?? 'run-00000000';
    /**
     Templates this provider holds now.
     */
    // oxlint-disable-next-line no-await-in-loop -- offers are asked one at a time, stopping at the first that answers
    const listed = await holdAndListTemplates({
      attempt,
      lockHolder,
      newTemplateName,
    },);
    /**
     Template name used, falling back to yesterday's name when that one stands.
     */
    const templateName = ((!listed.includes(newTemplateName,))
      && (attempt.legacyTemplateName !== undefined)
      && listed.includes(attempt.legacyTemplateName,))
      ? attempt.legacyTemplateName
      : newTemplateName;
    /**
     Whether this provider already holds the worktree template.
     */
    const templatePresent = listed.includes(templateName,);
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
        everyRefusalHadNoMachine: state.allNoMachine,
        made: {
          attempt: {
            ...attempt,
            machineName,
            named: {
              created,
              machineName,
              templateName,
              templatePresent,
            },
            templateName,
          },
          created,
          machineName,
          templateName,
          templatePresent: created.templatePresent ?? templatePresent,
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
      /**
       Kind of this refusal.
       */
      const kind = failureKindOf({
        error,
        provider: attempt.provider,
      },);
      kinds.push({
        kind,
        provider: attempt.provider,
      },);
      state.allNoMachine &&= runCommitRefusedForNoMachine({
        error,
        provider: attempt.provider,
      },);
      /**
       Whether a signal ended the create. Whoever sent it wants the job nowhere
       else, this workstation included.
       */
      const interrupted = kind === 'interrupted';
      /**
       How far the refusing quota reaches.
       */
      const reach = quotaReachOf({
        error,
        provider: attempt.provider,
      },);
      if (interrupted || ((reach === 'none') && (!attempt.port
        .isRecoverableCreateFailure(error,)))) {
        /**
         This workstation, when it stands last for its load: it has not been asked
         yet, and takes what no other place takes.
         */
        const here = (interrupted || WORKSTATION_PROVIDERS.has(attempt.provider,))
          ? []
          : rest.filter(function onThisWorkstation(other,) {
            return WORKSTATION_PROVIDERS.has(other.provider,);
          },);
        if (here.length > 0) {
          report(`the ${attempt.provider} create did not take ${fullName}: ${reason}; no dearer machine is asked`,);
          state.queue = here;
          continue;
        }
        return {
          ended: true,
          everyRefusalHadNoMachine: (kinds.length > 0) && state.allNoMachine,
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
      state.queue = offersLeftOpen({
        drawOf: whatAnAttemptDrawsOn,
        reach,
        refused: attempt,
        rest,
      },);
    }
  }
  return {
    ended: false,
    everyRefusalHadNoMachine: (kinds.length > 0) && state.allNoMachine,
    kinds,
    lastError: state.lastError,
    quotaRefused,
    refusals,
  };
}

//endregion One pass
