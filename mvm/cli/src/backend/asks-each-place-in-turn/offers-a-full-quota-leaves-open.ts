/**
 What a provider's full quota leaves open: how far the quota behind one refused
 create reaches, and which of the offers behind it draw on another one.

 `create` and `run-commit` both read it here, so neither asks a quota again that
 has just refused.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { kindOfAwsCreateFailure, } from '../aws/refusal-kinds.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import {
  kindOfGcloudCreateFailure,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from '../gcloud/failure.ts';
import {
  GcloudRunCommitFailureError,
  kindOfGcloudRunCommitFailure,
} from '../gcloud/run-commit-failure.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region How far a quota reaches

/**
 How far one create refusal says a provider's quota reaches: not a quota at all,
 everything the provider offers, or one machine family of one Google Cloud
 region.
 */
export type QuotaReach = 'none' | 'one-family' | 'whole-provider';

/**
 Reads how far the quota behind one create refusal reaches.

 Google Cloud's own words in the message say whether the quota is the project's
 or one family's in one region, read as its own create reads them. A Beam account
 quota covers every tier.

 @param error - what the provider's create threw, for `create` or for `run-commit`

 @param provider - provider that threw it

 @returns the reach of the quota

 @example
 ```ts
 quotaReachOf({ error: new BeamCreateFailureError({ kind: 'account-quota', message: 'full' }), provider: 'beam' }); // 'whole-provider'
 ```
 */
export function quotaReachOf({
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
    /**
     Kind the refusal carries, each create having its own class of failure.
     */
    const kind = (error instanceof GcloudRunCommitFailureError)
      ? kindOfGcloudRunCommitFailure(error,)
      : kindOfGcloudCreateFailure(error,);
    if (kind !== 'quota')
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
  if (provider === 'aws') {
    return (kindOfAwsCreateFailure(error,) === 'quota') ? 'whole-provider' : 'none';
  }
  return 'none';
}

//endregion How far a quota reaches

//region Offers left open

/**
 What says which quota an offer draws on: its provider, and the place, market and
 machine type its create asks for.
 */
export type QuotaDraw = {
  readonly provider: string;
  readonly create: Pick<VirtualCreateRequest, 'location' | 'provisioningModel' | 'serverType'>;
};

/**
 Region, provisioning model and machine family one offer asks for, joined for
 comparing.

 @param create - create arguments of the offer, whose zone ends its region before the last hyphen

 @returns the joined words

 @example
 ```ts
 familyQuotaOf({ create, provider: 'gcloud' }); // 'us-east1/SPOT/n4'
 ```
 */
function familyQuotaOf({ create, }: QuotaDraw,): string {
  /**
   Zone the offer pinned.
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

/**
 The offers a refusing quota leaves open, in the order they stood: all of them
 when no quota refused, those of other providers when a provider's whole quota
 did, and those outside one family, region and market when that quota did.

 @param drawOf - reads what an offer draws on

 @param reach - how far the refusing quota reaches

 @param refused - offer that was refused

 @param rest - offers still to be asked

 @returns the offers worth asking

 @example
 ```ts
 const open = offersLeftOpen({ drawOf, reach: 'whole-provider', refused: offer, rest });
 ```
 */
export function offersLeftOpen<const TOffer,>({
  drawOf,
  reach,
  refused,
  rest,
}: {
  readonly drawOf: (offer: TOffer,) => QuotaDraw;
  readonly reach: QuotaReach;
  readonly refused: TOffer;
  readonly rest: readonly TOffer[];
},): readonly TOffer[] {
  if (reach === 'none')
    return rest;
  /**
   What the refused offer drew on.
   */
  const full = drawOf(refused,);
  /**
   The family quota it drew on.
   */
  const fullFamily = familyQuotaOf(full,);
  return rest.filter(function drawsOnAnotherQuota(other,) {
    /**
     What this offer draws on.
     */
    const draw = drawOf(other,);
    if (draw.provider !== full.provider)
      return true;
    return (reach === 'one-family') && (familyQuotaOf(draw,) !== fullFamily);
  },);
}

//endregion Offers left open
