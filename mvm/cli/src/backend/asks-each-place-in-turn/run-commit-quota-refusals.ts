/**
 What the refused creates of a virtual `run-commit` say about room: the kind of
 each, whether this workstation, Beam and Google Cloud are all full, and which
 refusals the person is told of.

 @module
 */

import { kindOfAwsRunCommitFailure, } from '../aws/run-commit-failure.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import { kindOfGcloudRunCommitFailure, } from '../gcloud/run-commit-failure.ts';
import { isLocalCapacityFailure, } from '../local-capacity-failure.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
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
    return ((kind === 'capacity') || (kind === 'interrupted')
      || (kind === 'quota')) ? kind : 'outage';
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
