/**
 Asking Amazon for one machine, offer by offer, and what a refusal leaves open.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  nextFleetTurn,
  offersAfterRefusal,
} from './create-offers.ts';
import {
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import {
  createFleetOfOne,
  createLaunchTemplate,
} from './fleet-request.ts';
import {
  writeAwsRecord,
  type AwsMachineRecord,
} from './kept-on-this-computer.ts';
import type { AwsFleetOutcome, } from './machine-answers.ts';
import { awsRetryMs, } from './machine-settings.ts';
import { awsUserData, } from './machine-end.ts';
import {
  awsMachinesIn,
  awsMachinesOfRequest,
} from './machines-found.ts';
import { maskAwsText, } from './masking.ts';
import {
  amazonCodeOf,
  AwsCreateFailureError,
  refusalKindOfCode,
  type AwsRefusalKind,
} from './refusal-kinds.ts';
import type { AwsOffer, } from './sizes-candidates.ts';
import {
  ensureAwsRoles,
  type AwsRoles,
} from './aws-machine-roles.ts';
import { awsBootImageForRegion, } from './stored-image-choice.ts';
import {
  ensureAwsSecurityGroup,
  newestUbuntuImage,
} from './standing-in-region.ts';
import {
  mayStand,
  ROLE_KNOWN_DEADLINE_MS,
  endStrays,
} from './create-ending-what-was-made.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Refusal lines a failed create quotes at most.
 */
const QUOTED_REFUSALS = 5;

/**
 Words of Amazon's refusal of a role it does not know yet.
 */
const UNKNOWN_PROFILE_WORDS: readonly string[] = [
  'iaminstanceprofile',
  'instance profile',
];

//region Turns

/**
 What became of one fleet request.
 */
type TurnAnswer = AwsFleetOutcome;

/**
 Whether a refusal says Amazon does not know the role yet.

 @param answer - what the request answered

 @returns whether it does
 */
function profileNotKnownYet(answer: TurnAnswer,): boolean {
  return (answer.instanceId === '')
    && answer.refusals
      .some(function namesProfile(refusal,) {
        /**
         Its words, whatever their case.
         */
        const words = refusal.message
          .toLowerCase();
        return UNKNOWN_PROFILE_WORDS.some(function isSaid(word,) {
          return words.includes(word,);
        },);
      },);
}

/**
 What one create carries from step to step.
 */
export type Progress = {
  record: AwsMachineRecord;
  /**
   Whether a machine of this create may stand.
   */
  mayStand: boolean;
};

/**
 The machine a fleet request made.
 */
export type Made = {
  readonly instanceId: string;
  readonly offer: AwsOffer;
  readonly roles: AwsRoles;
};

/**
 Asks for one machine, offer by offer.

 @param endsAt - when the machine ends

 @param interrupted - whether a signal asked to stop

 @param kvm - whether the job needs KVM

 @param name - machine name

 @param offers - offers, cheapest first

 @param progress - what the create carries

 @param publicKey - key the machine takes

 @param requestWord - word of this create

 @param templates - launch templates made, by region, filled here

 @param afterSeconds - seconds the machine lives

 @returns the machine

 @throws {@link AwsCreateFailureError} when no offer makes one

 @example
 ```ts
 const made = await askForOne({ afterSeconds: 600, endsAt, interrupted, name: 'dev', offers, progress, publicKey, requestWord, templates });
 ```
 */
export async function askForOne({
  afterSeconds,
  endsAt,
  interrupted,
  kvm,
  name,
  offers,
  progress,
  publicKey,
  requestWord,
  storedDevToolsImage = false,
  templates,
  onStoredImageChoice,
}: {
  readonly afterSeconds: number;
  readonly endsAt: string;
  readonly interrupted: () => boolean;
  readonly kvm: boolean;
  readonly name: string;
  readonly offers: readonly AwsOffer[];
  readonly progress: Progress;
  readonly publicKey: string;
  readonly requestWord: string;
  readonly storedDevToolsImage?: boolean;
  readonly templates: Map<string, string>;
  readonly onStoredImageChoice?: (choice: {
    readonly used: boolean;
    readonly region: string
  }) => void;
},): Promise<Made> {
  /**
   The loop's state: the offers open, what was refused, and until when a role
   not known yet is waited for.
   */
  const state: {
    open: readonly AwsOffer[];
    roleDeadline: number;
    readonly kinds: AwsRefusalKind[];
    readonly lines: string[];
  } = {
    kinds: [],
    lines: [],
    open: offers,
    roleDeadline: 0,
  };
  /**
   Both roles, found or made once, when the first offer is known.
   */
  const roles = ensureAwsRoles();
  // A failure is thrown where the roles are awaited; this keeps it from counting as unheard before that.
  void Promise.allSettled([roles,],);
  while (state.open
    .length
    > 0) {
    if (interrupted())
      throw new AwsCreateFailureError({
        kind: 'interrupted',
        message: 'the create was interrupted before Amazon made a machine: run the create again when you are ready',
      },);
    /**
     The next request.
     */
    const turn = nextFleetTurn(state.open,);
    /**
     Its region.
     */
    const { region, } = turn;
    if (!templates.has(region,)) {
      /**
       What the region has to have, asked at once.
       */
      // oxlint-disable-next-line no-await-in-loop -- one region at a time, in the order of price
      const needed = await Promise.all([
        awsMachinesIn({
          name,
          region,
        },),
        ensureAwsSecurityGroup(region,),
        (storedDevToolsImage)
          ? awsBootImageForRegion({
            nowMs: Date.now(),
            region,
            rl: l,
          },)
          : undefined,
        roles,
      ],);
      /**
       The region's machines of the name, security group and image choice.
       */
      const [
        namesakes,
        securityGroupId,
        storedChoice,
      ] = needed;
      /**
       Image the machine boots.
       */
      const imageId = ((storedChoice?.imageId) === undefined)
        ? await newestUbuntuImage(region,)
        : storedChoice.imageId;
      if (storedChoice !== undefined) {
        l.info(storedChoice.note,);
        onStoredImageChoice?.({
          region,
          used: storedChoice.imageId !== undefined,
        },);
      }
      if (namesakes.length > 0) {
        throw new AwsCreateFailureError({
          kind: 'name-taken',
          message: `a machine named ${name} already stands in ${region}: end it with mvm --backend aws destroy ${name}`,
        },);
      }
      templates.set(
        region,
        // oxlint-disable-next-line no-await-in-loop -- the template of the region about to be asked
        await createLaunchTemplate({
          endsAt,
          imageId,
          name,
          nestedVirtualization: kvm,
          region,
          requestWord,
          securityGroupId,
          userData: awsUserData({
            afterSeconds,
            endsAt,
            openKvm: kvm,
            publicKey,
          },),
        },),
      );
    }
    progress.record = {
      ...progress.record,
      region,
    };
    // oxlint-disable-next-line no-await-in-loop -- the region is kept before it is asked, so that destroy finds a lost answer
    await writeAwsRecord(progress.record,);
    progress.mayStand = true;
    /**
     What the request answered.
     */
    /**
     What one fleet request answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one request at a time
    const answer = await (async function askOnce(): Promise<TurnAnswer> {
      try {
        return await createFleetOfOne({
          instanceTypes: turn.offers
            .map(function typeOf(offer,) {
              return offer.name;
            },),
          market: turn.market,
          region,
          templateId: templates.get(region,) ?? '',
        },);
      }
      catch (error: unknown) {
        if (error instanceof AwsCallError) {
          /**
           Amazon's code, when it refused.
           */
          const code = amazonCodeOf(error.message,);
          if (code !== '') {
            return {
              instanceId: '',
              instanceType: '',
              refusals: [{
                code,
                message: error.message,
              },],
            };
          }
        }
        if (error instanceof AwsSignInError) {
          progress.mayStand = false;
          throw error;
        }
        // Nothing says whether Amazon made the machine, so it is looked for.
        progress.mayStand = !(await endStrays({
          name,
          region,
          requestWord,
        },));
        if (progress.mayStand) {
          throw new AwsCreateFailureError({
            cause: error,
            kind: 'outage',
            message: mayStand({
              endsAt,
              name,
              why: error,
            },),
          },);
        }
        throw error;
      }
    })();
    if (answer.instanceId !== '') {
      /**
       The offer Amazon made.
       */
      const made = turn.offers
        .find(function ofType(offer,) {
          return offer.name === answer.instanceType;
        },)
        ?? turn.offers[0];
      if (made === undefined)
        throw new Error('Amazon made a machine of no offer the request named',);
      return {
        instanceId: answer.instanceId,
        offer: made,
        // oxlint-disable-next-line no-await-in-loop -- the last turn of the loop
        roles: await roles,
      };
    }
    progress.mayStand = false;
    if (profileNotKnownYet(answer,)) {
      state.roleDeadline = (state.roleDeadline === 0)
        ? Date.now() + ROLE_KNOWN_DEADLINE_MS
        : state.roleDeadline;
      if (Date.now() < state.roleDeadline) {
        // oxlint-disable-next-line no-await-in-loop -- the pause before the same request
        await wait(awsRetryMs(),);
        continue;
      }
    }
    /**
     What each refusal says about the next request.
     */
    const kinds = answer.refusals
      .map(function kindOf(refusal,) {
        return refusalKindOfCode(refusal.code,);
      },);
    /**
     The refusals as one line.
     */
    const line = `${region} ${turn.market}: ${
      (answer.refusals
        .length
        === 0)
        ? 'no machine and no reason'
        : Array.from(
          new Set(answer.refusals
            .map(function words(refusal,) {
            return `${refusal.code}: ${maskAwsText(refusal.message,)}`;
          },),),
        )
          .join('; ',)
    }`;
    l.info(`no machine from ${line}`,);
    state.lines
      .push(line,);
    if (kinds.includes('request',)) {
      throw new AwsCreateFailureError({
        kind: 'outage',
        message: `creating ${VM_PREFIX}${name} at AWS failed: ${line}; run mvm --backend aws sizes to see what fits, or name another region with --location and try again`,
      },);
    }
    state.kinds
      .push(...((kinds.length === 0) ? ['capacity' as const,] : kinds),);
    state.open = offersAfterRefusal({
      kinds,
      open: state.open,
      turn,
    },);
  }
  throw new AwsCreateFailureError({
    kind: state.kinds
      .includes('capacity',)
      ? 'capacity'
      : (state.kinds
        .includes('quota',) ? 'quota' : 'outage'),
    message: `creating ${VM_PREFIX}${name} at AWS failed, no offer could be had: ${
      state.lines
        .slice(
          0,
          QUOTED_REFUSALS,
        )
        .join(' | ',)
    }${(state.lines
      .length
      > QUOTED_REFUSALS) ? ' | and further refusals' : ''}; run mvm --backend aws sizes to see what fits, or ask another region with --location`,
  },);
}
