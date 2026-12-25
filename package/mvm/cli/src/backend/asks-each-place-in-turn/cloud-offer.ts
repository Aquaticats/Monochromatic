/**
 What one offer of a rented container or machine holds, and the plan that orders
 them.

 @module
 */

import type {
  OfferLeftOut,
  OfferWithAPrice,
} from '../offers-worth-their-price.ts';
import type { PriceListStatus, } from '../price-lists/price-list-types.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Types

/**
 One cloud provider offer in the price order the virtual provider tries.

 @example
 ```ts
 const offer: CloudOffer = { args: { name: 'dev-01' }, description: 'Beam spot tier in region global', kind: 'virtual-machine', priceReadOn: '2026-12-19', priceStatus: 'current', priceUsdPerHour: 0.036, provider: 'beam', region: 'global', company: 'Beam', memoryGiB: 8, oneLimitForContainersAndMachines: true, vcpus: 4 };
 ```
 */
export type CloudOffer = OfferWithAPrice & {
  /**
   Provider that would make the machine.
   */
  readonly provider: 'aws' | 'beam' | 'beam-container' | 'gcloud' | 'gcloud-run';
  /**
   Region the machine would stand in.
   */
  readonly region: string;
  /**
   Short words naming the machine and offer.
   */
  readonly description: string;
  /**
   Calendar day the price was read, absent when it was unreadable.
   */
  readonly priceReadOn?: string;
  /**
   Whether the price came from a current list, stale copy, or no list.
   */
  readonly priceStatus: PriceListStatus;
  /**
   Why a stale or unavailable price list fell back.
   */
  readonly priceReason?: string;
  /**
   Exact create arguments this offer passes to its provider.
   */
  readonly args: VirtualCreateRequest;
};

/**
 The ordered cloud offers and the named fallback notes that go with them.
 */
export type CloudOfferPlan = {
  readonly offers: readonly CloudOffer[];
  /**
   The containers among them that cost no more than the machine they replace,
   which are tried before everything else.
   */
  readonly preferredContainers: readonly CloudOffer[];
  /**
   Containers never tried, because the same company's machine costs less.
   */
  readonly leftOut: readonly OfferLeftOut<CloudOffer>[];
  readonly notes: readonly string[];
};

//endregion Types
