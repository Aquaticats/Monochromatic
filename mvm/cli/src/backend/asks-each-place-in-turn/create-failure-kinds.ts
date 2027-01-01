/**
 Failure kinds of the virtual provider's cloud offers: which refusal moves to
 the next price up, and how a provider names itself in a refusal sentence.

 @module
 */

import type { AwsCreateFailureKind, } from '../aws/refusal-kinds.ts';
import type { BeamCreateFailureKind, } from '../beam/failure.ts';
import type { GcloudCreateFailureKind, } from '../gcloud/failure.ts';
import type { ProviderName, } from '../provider-records.ts';
import type { ContainerRouteFailureKind, } from '../route-failure.ts';

//region Types

/**
 What kind of failure one cloud offer ended with.
 */
export type OfferFailureKind =
  | AwsCreateFailureKind
    | BeamCreateFailureKind
    | GcloudCreateFailureKind
    | ContainerRouteFailureKind;

//endregion Types

//region Answers

/**
 Human provider words for one refusal sentence.

 @param provider - provider word of the offer

 @returns the provider's short name

 @example
 ```ts
 providerWords('beam-container'); // 'Beam'
 ```
 */
export function providerWords(provider: ProviderName,): string {
  if ((provider === 'beam') || (provider === 'beam-container'))
    return 'Beam';
  if (provider === 'aws')
    return 'AWS';
  if (provider === 'podman')
    return 'Podman';
  return 'Google Cloud';
}

/**
 Whether one cloud offer's refusal says the provider had no room for it.

 @param kind - failure kind of one offer

 @returns whether the refusal is a capacity or full-quota refusal

 @example
 ```ts
 isCapacityKind('capacity'); // true
 isCapacityKind('name-taken'); // false
 ```
 */
export function isCapacityKind(kind: OfferFailureKind,): boolean {
  return (kind === 'capacity') || (kind === 'account-quota')
    || (kind === 'quota');
}

/**
 Whether one cloud offer's refusal is about something other than room, such as a
 bad configuration, which the person should hear of.

 @param kind - failure kind of one offer

 @returns whether it is neither a capacity, quota nor shared-size refusal

 @example
 ```ts
 isNotAboutRoom('request'); // true
 isNotAboutRoom('capacity'); // false
 ```
 */
export function isNotAboutRoom(kind: OfferFailureKind,): boolean {
  return (!isCapacityKind(kind,)) && (kind !== 'shared-size');
}

/**
 Whether one cloud offer's refusal may move the create to the next price up.

 @param kind - failure kind of one offer

 @returns whether the next priced offer is tried

 @example
 ```ts
 movesToNextOffer('quota'); // true
 movesToNextOffer('name-taken'); // false
 ```
 */
export function movesToNextOffer(kind: OfferFailureKind,): boolean {
  return isCapacityKind(kind,) || (kind === 'outage')
    || (kind === 'shared-size');
}

//endregion Answers
