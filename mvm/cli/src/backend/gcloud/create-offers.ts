/**
 Listing Google Cloud's priced machine offers for the virtual provider, without
 creating anything.

 Each offer names one zone, machine type and provisioning model, its hourly rate
 from Google Cloud's own price list, and the price list's read date or named
 fallback.

 @module
 */

import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import {
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import type { Backend, } from '../types.ts';
import {
  gcloudModelOfRental,
  type RentalKind,
} from '../rental-kind.ts';
import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  GCLOUD_MACHINE_TYPE_ENV,
  gcloudMachineTypeOverride,
} from './config.ts';
import {
  chooseGcloudCreatePlan,
  type GcloudCreateOption,
  type GcloudCreatePlan,
  type GcloudProvisioningModel,
} from './create-size.ts';
import type { GcloudMachineType, } from './types.ts';
import { resolveGcloudProjectAndZones, } from './zones.ts';
import { gcloudTypesByZone, } from './create-attempt-builders.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';

//region Types

/**
 One priced Google Cloud offer the virtual provider may try.

 @example
 ```ts
 const offer: GcloudPricedOffer = { custom: false, machineType: 'n4-highcpu-4', memoryGiB: 8, model: 'SPOT', priceReadOn: '2026-12-19', priceStatus: 'current', priceUsdPerHour: 0.02964, region: 'northamerica-northeast1', vcpus: 4, zone: 'northamerica-northeast1-a' };
 ```
 */
export type GcloudPricedOffer = {
  /**
   Zone the machine stands in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
  /**
   Machine type name, predefined or the custom type's displayed name.
   */
  readonly machineType: string;
  /**
   Provisioning model the offer asks Google Cloud for.
   */
  readonly model: GcloudProvisioningModel;
  /**
   Whether the machine type is a custom E2 type made at the floors.
   */
  readonly custom: boolean;
  /**
   Virtual CPUs the machine has.
   */
  readonly vcpus: number;
  /**
   Memory the machine has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Hourly rate the price list gives this offer, absent when unpriced.
   */
  readonly priceUsdPerHour?: number;
  /**
   Calendar day the price list was read, when one was read.
   */
  readonly priceReadOn?: string;
  /**
   Whether the price list was current, stale or unavailable.
   */
  readonly priceStatus: 'current' | 'stale' | 'unavailable';
  /**
   Why a stale or unavailable list fell back, when it did.
   */
  readonly priceReason?: string;
  /**
   Machine types the offer's zone answered when the offers were read, handed to
   the create so it does not ask again; absent from an offer built by hand.
   */
  readonly zoneTypes?: readonly GcloudMachineType[];
};

//endregion Types

//region Building offers

/**
 Converts one priced plan option into a virtual provider offer.

 @param option - priced create option

 @returns the offer

 @example
 ```ts
 const offer = offerOfOption({ option });
 ```
 */
function offerOfOption({ option, }: { readonly option: GcloudCreateOption; },): GcloudPricedOffer {
  /**
   Zone and machine type attempt of this option.
   */
  const { attempt, } = option;
  return {
    custom: attempt.custom !== undefined,
    machineType: attempt.machineType,
    memoryGiB: attempt.memoryGiB,
    model: option.model,
    ...((option.priceUsdPerHour === undefined) ? {} : { priceUsdPerHour: option.priceUsdPerHour, }),
    ...((attempt.priceList
      .readOn
      === undefined) ? {} : { priceReadOn: attempt.priceList
        .readOn, }),
    ...((attempt.priceList
      .reason
      === undefined) ? {} : { priceReason: attempt.priceList
        .reason, }),
    priceStatus: attempt.priceList
      .status,
    region: attempt.region,
    vcpus: attempt.vcpus,
    zone: attempt.zone,
  };
}

/**
 Turns one Google Cloud create plan into its priced offers.

 @param plan - ordered create plan built from the price list

 @returns one offer per ordered option

 @example
 ```ts
 const offers = gcloudPricedOffersFromPlan({ plan });
 ```
 */
export function gcloudPricedOffersFromPlan({
  plan,
  types,
}: {
  readonly plan: GcloudCreatePlan;
  readonly types?: readonly GcloudMachineType[];
},): readonly GcloudPricedOffer[] {
  /**
   The types grouped by zone, each group shared by that zone's offers.
   */
  const byZone = gcloudTypesByZone(types ?? [],);
  return plan.options
    .map(function oneOffer(option,) {
      /**
       The offer this option makes.
       */
      const offer = offerOfOption({ option, },);
      /**
       Types of the offer's zone, when the caller supplied any.
       */
      const zoneTypes = byZone.get(offer.zone,);
      return (zoneTypes === undefined) ? offer : {
        ...offer,
        zoneTypes,
      };
    },);
}

/**
 Reads Google Cloud's zones, machine types and price list and answers every
 priced offer the request may try, without creating anything.

 @param args - create request from the virtual provider

 @param prices - Google Cloud price list read at the choice

 @param types - offered machine types for tests, read from gcloud when omitted

 @returns ordered offers, cheapest first with unpriced offers in fallback order

 @throws Error on an invalid name, a named type beside floors, or a zone or type listing failure

 @example
 ```ts
 const offers = await listGcloudPricedOffers({ args: { name: 'dev-01' }, prices });
 ```
 */
export async function listGcloudPricedOffers({
  args,
  prices,
  types,
}: {
  readonly args: Parameters<Backend['create']>[0];
  readonly prices: GcloudPriceListRead;
  readonly types?: readonly GcloudMachineType[];
},): Promise<readonly GcloudPricedOffer[]> {
  /**
   Floors this create wrote, empty when it wrote neither number.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(args.memoryGiB,),
    vcpus: vcpusArgument(args.vcpus,),
  },);
  /**
   Machine type a person named outright, or empty text when the list chooses.
   */
  const named = gcloudMachineTypeOverride(args.serverType,);
  /**
   How a caller names a machine type outright, for a refusal.
   */
  const overrideOptions = overrideWords({
    environmentVariable: GCLOUD_MACHINE_TYPE_ENV,
    ...((args.overrideFlag === undefined) ? {} : { flag: args.overrideFlag, }),
  },);
  refuseSizeAndOverride({
    override: named,
    overrideOptions,
    request,
  },);
  /**
   Project the reads run in and the ordered zones the offers may stand in.
   */
  const {
    project,
    zones,
  } = await resolveGcloudProjectAndZones((args.location === undefined) ? {} : { location: args.location, },);
  /**
   Machine types of those zones, only the named one when the caller named one.
   */
  const offered = types ?? (await gcloudMachineTypes({
    wanted: (named === '') ? [] : [{ name: named, },],
    project,
    zones,
  },));
  /**
   Provisioning model asked for: a pinned one, else the one the rental kind asks for.
   */
  const model = args.provisioningModel ?? (args.rental === undefined ? undefined : gcloudModelOfRental(args.rental,));
  /**
   Ordered plan of priced options.
   */
  const plan = await chooseGcloudCreatePlan({
    architecture: imageArchitectureOf(args.image,),
    named,
    ...((args.needs === undefined) ? {} : { needs: args.needs, }),
    ...((model === undefined) ? {} : { model, }),
    overrideOptions,
    prices,
    project,
    request,
    types: offered,
    zones,
  },);
  return gcloudPricedOffersFromPlan({
    plan,
    types: offered,
  },);
}

//endregion Building offers
