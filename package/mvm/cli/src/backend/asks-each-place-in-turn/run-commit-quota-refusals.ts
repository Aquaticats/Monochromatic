/**
 What one refused create of a virtual `run-commit` says about room: how far a
 quota reaches, which offers draw on the same one, and whether this workstation,
 Beam and Google Cloud are all full.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { kindOfAwsCreateFailure, } from '../aws/refusal-kinds.ts';
import { kindOfAwsRunCommitFailure, } from '../aws/run-commit-failure.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import {
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from '../gcloud/failure.ts';
import { kindOfGcloudRunCommitFailure, } from '../gcloud/run-commit-failure.ts';
import { isLocalCapacityFailure, } from '../local-capacity-failure.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';
import { allProvidersFull, } from './create-all-full.ts';
import {
  isNotAboutRoom,
  type OfferFailureKind,
} from './create-failure-kinds.ts';

//region Quota refusals

/**
 The kind of one refusal and the provider that gave it.
 */
export type ProviderRefusalKind = {
  readonly kind: OfferFailureKind;
  readonly provider: string;
};

/**
 Offers of this workstation, which has no quota to wait for.
 */
export const WORKSTATION_PROVIDERS: ReadonlySet<string> = new Set([
  'libvirt',
  'podman',
],);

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

 @param error - what the provider's create threw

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
  if (provider === 'aws') {
    return (kindOfAwsCreateFailure(error,) === 'quota') ? 'whole-provider' : 'none';
  }
  return 'none';
}

/**
 Region, provisioning model and machine family one offer asks for, joined for
 comparing.

 @param create - create arguments of the offer, whose zone ends its region before the last hyphen

 @returns the joined words

 @example
 ```ts
 familyQuotaOf(attempt,); // 'us-east1/SPOT/n4'
 ```
 */
function familyQuotaOf({ create, }: RunCommitAttempt,): string {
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
export function drawsOnSameFamilyQuota({
  other,
  refused,
}: {
  readonly other: RunCommitAttempt;
  readonly refused: RunCommitAttempt;
},): boolean {
  return (other.provider === refused.provider) && (familyQuotaOf(other,) === familyQuotaOf(refused,));
}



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
export function failureKindOf({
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
  if (provider === 'aws')
    return kindOfAwsRunCommitFailure(error,);
  return kindOfContainerRouteFailure(error,);
}

/**
 Whether one pass found this workstation, Beam and Google Cloud all full, the
 question a `create` asks before it tells the owner.

 @param kinds - kind of each refusal of the pass, by provider

 @param localHadNoRoom - whether this workstation was passed over before any create

 @returns whether all three had no room

 @example
 ```ts
 everyPlaceFull({ kinds: [{ kind: 'account-quota', provider: 'beam' }, { kind: 'quota', provider: 'gcloud' }], localHadNoRoom: true }); // true
 ```
 */
export function everyPlaceFull({
  kinds,
  localHadNoRoom,
}: {
  readonly kinds: readonly ProviderRefusalKind[];
  readonly localHadNoRoom: boolean;
},): boolean {
  /**
   Kinds of the refusals of the providers named.

   @param providers - provider words to keep

   @returns their refusal kinds
   */
  function kindsOf(providers: ReadonlySet<string>,): readonly OfferFailureKind[] {
    return kinds.filter(function ofThese({ provider, },) {
      return providers.has(provider,);
    },)
      .map(function kindOnly({ kind, },) {
        return kind;
      },);
  }
  return allProvidersFull({
    awsKinds: kindsOf(new Set(['aws',],),),
    beamKinds: kindsOf(new Set([
      'beam',
      'beam-container',
    ],),),
    gcloudKinds: kindsOf(new Set(['gcloud',],),),
    localCapacityRefusal: localHadNoRoom
      || kindsOf(WORKSTATION_PROVIDERS,)
        .includes('capacity',),
  },);
}

//endregion Quota refusals

//region Refusals the person is told of

/**
 The refusals of one pass over the offers that are not about room.

 @param kinds - kind of each refusal, by provider, in the order asked

 @param refusals - one sentence per refusal, in the same order

 @returns the sentences of those that are not about room

 @example
 ```ts
 refusalsNotAboutRoom({ kinds: [{ kind: 'request', provider: 'beam' }], refusals: ['beam: no token'] }); // ['beam: no token']
 ```
 */
export function refusalsNotAboutRoom({
  kinds,
  refusals,
}: {
  readonly kinds: readonly ProviderRefusalKind[];
  readonly refusals: readonly string[];
},): readonly string[] {
  return refusals.filter(function notAboutRoom(
    _refusal,
    index,
  ) {
    /**
     Kind and provider of the same refusal.
     */
    const refused = kinds[index];
    return (refused !== undefined) && isNotAboutRoom(refused.kind,);
  },);
}

//endregion Refusals the person is told of
