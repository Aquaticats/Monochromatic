/**
 Collecting every offer that fits a job and handing them to the rule that orders
 them by what they are worth (`offers-worth-their-price.ts`), naming the fallback
 when a provider's price list is stale or unreadable.

 A job that declares no need is offered containers and whole machines: a
 container that costs no more than the same company's machine is tried first, and
 a machine takes the job before a dearer container does. A job that declares a
 need only a virtual machine meets is offered virtual machines alone, and only
 those of the providers whose machines meet that need.

 This workstation is not one of these cloud offers: it is tried first while the
 `LXO` probe admits it and costs nothing by the hour. Unpriced offers follow
 every priced one, in the order they are handed in.

 @module
 */

import type { AwsChainOffer, } from '../aws/chain-offers.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import {
  gcloudRunPricedOffers,
  type CloudRunPricedOffer,
} from '../gcloud-run/offers.ts';
import { machineKindForNeeds, } from '../machine-kind.ts';
import { offersWorthTheirPrice, } from '../offers-worth-their-price.ts';
import type { BeamPriceListRead, } from '../price-lists/beam-price-list.ts';
import type { CloudRunPriceListRead, } from '../price-lists/cloudrun-price-list.ts';
import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import type { PriceListStatus, } from '../price-lists/price-list-types.ts';
import { PROVIDER_NAMES, } from '../provider-record-types.ts';
import { providersWithoutTheNeed, } from '../which-providers-meet-a-need.ts';
import { beamContainerLocationNotes, } from './beam-container-exclusion-notes.ts';
import type {
  CloudOffer,
  CloudOfferPlan,
} from './cloud-offer.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import {
  awsMachineOffers,
  beamContainerOffers,
  beamMachineOffers,
  cloudRunJobOffers,
  floorsOf,
  gcloudMachineOffers,
} from './offers-of-each-provider.ts';

//region Notes

/**
 Builds the named fallback note for one provider's price list, or empty text when
 it is current.

 @param provider - provider name a person reads

 @param prices - price list answer

 @returns fallback note, or empty text

 @example
 ```ts
 priceListFallbackNote({ prices, provider: 'Beam' });
 ```
 */
function priceListFallbackNote({
  prices,
  provider,
}: {
  readonly prices: {
    readonly status: PriceListStatus;
    readonly readOn?: string;
    readonly reason?: string;
  };
  readonly provider: string;
},): string {
  if (prices.status === 'stale') {
    return `mvm: using the stale ${provider} price list read on ${prices.readOn ?? 'an unrecorded date'} (${prices.reason ?? 'refresh failed'})`;
  }
  if (prices.status === 'unavailable') {
    return `mvm: ${provider} price list could not be read (${prices.reason ?? 'unknown reason'}); its machines fall back to unpriced provider order after priced machines`;
  }
  return '';
}

//endregion Notes

//region Plan

/**
 Collects every offer this job may run on, orders them by what they are worth,
 and names the fallback notes of the price lists they were read from.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @param gcloudOffers - Google Cloud virtual-machine offers built from its price list

 @param gcloudPrices - Google Cloud Compute Engine price list answer

 @param cloudRunPrices - Cloud Run price list answer

 @param cloudRunOffers - Cloud Run offers, built from the price list when omitted

 @param exclusions - places that cannot make the request's image: Beam and the container places are offered
 nothing, and the caller lists no Google Cloud offer for one

 @returns ordered offers, the containers left out, and fallback notes

 @example
 ```ts
 const plan = planCloudOffers({ args, beamPrices, cloudRunPrices, exclusions, gcloudOffers, gcloudPrices });
 ```
 */
export function planCloudOffers({
  args,
  awsOffers = [],
  beamPrices,
  cloudRunOffers,
  cloudRunPrices = {
    reason: 'Cloud Run price list was not read',
    status: 'unavailable',
  },
  exclusions: imageExclusions,
  gcloudOffers,
  gcloudPrices,
}: {
  readonly args: VirtualCreateRequest;
  readonly awsOffers?: readonly AwsChainOffer[];
  readonly beamPrices: BeamPriceListRead;
  readonly cloudRunOffers?: readonly CloudRunPricedOffer[];
  readonly cloudRunPrices?: CloudRunPriceListRead;
  readonly exclusions: ImageExclusions;
  readonly gcloudOffers: readonly GcloudPricedOffer[];
  readonly gcloudPrices: GcloudPriceListRead;
},): CloudOfferPlan {
  /**
   Whether a container can run this job.
   */
  const aContainerWillDo = machineKindForNeeds(args.needs ?? [],) === 'container';
  /**
   Places that cannot make the image or cannot meet a declared need, with why.
   */
  const exclusions: ImageExclusions = new Map([
    ...imageExclusions,
    ...providersWithoutTheNeed({
      needs: args.needs ?? [],
      providers: PROVIDER_NAMES,
    },),
  ],);
  /**
   Whether the caller named a place; Beam places everything itself.
   */
  const placeNamed = (args.location ?? '') !== '';
  /**
   Whether the caller named a machine type; Beam has none.
   */
  const typeNamed = (args.serverType ?? '') !== '';
  /**
   Beam's machines of the size, which show what the size costs there also when
   they cannot run this job.
   */
  const beamMachines = beamMachineOffers({
    args,
    beamPrices,
  },);
  /**
   Whether Beam's machines can run it.
   */
  const beamMachinesWillDo = (!placeNamed)
    && (!typeNamed)
    && (!exclusions.has('beam',));
  /**
   Containers and machines of every provider, containers first where prices tie
   or are unknown, and Beam before Google Cloud.
   */
  const collected: readonly CloudOffer[] = [
    ...((aContainerWillDo
      && (!placeNamed)
      && (!exclusions.has('beam-container',)))
      ? beamContainerOffers({
        args,
        beamPrices,
      },)
      : []),
    ...(beamMachinesWillDo ? beamMachines : []),
    ...awsMachineOffers({
      args,
      offers: awsOffers,
    },),
    ...gcloudMachineOffers({
      args,
      offers: gcloudOffers,
    },),
    ...((aContainerWillDo && (!exclusions.has('gcloud-run',)))
      ? cloudRunJobOffers({
        args,
        offers: cloudRunOffers ?? gcloudRunPricedOffers({
          args: {
            name: args.name,
            ...((args.location === undefined) ? {} : { location: args.location, }),
            ...floorsOf(args,),
          },
          prices: cloudRunPrices,
        },),
      },)
      : []),
  ];
  return {
    notes: [
      priceListFallbackNote({
        prices: beamPrices,
        provider: 'Beam',
      },),
      priceListFallbackNote({
        prices: gcloudPrices,
        provider: 'Google Cloud',
      },),
      ...(aContainerWillDo
        ? [
          priceListFallbackNote({
            prices: cloudRunPrices,
            provider: 'Cloud Run',
          },),
          exclusions.get('beam-container',) ?? '',
          exclusions.get('gcloud-run',) ?? '',
          ...beamContainerLocationNotes(args,),
        ]
        : []),
      exclusions.get('beam',) ?? '',
      exclusions.get('aws',) ?? '',
      exclusions.get('gcloud',) ?? '',
    ].filter(function nonEmpty(note,) {
      return note !== '';
    },),
    ...offersWorthTheirPrice({
      offers: collected,
      pricedOnly: beamMachinesWillDo ? [] : beamMachines,
    },),
  };
}

//endregion Plan

export type {
  CloudOffer,
  CloudOfferPlan,
} from './cloud-offer.ts';
export type { VirtualCreateRequest, } from './create-attempt.ts';
