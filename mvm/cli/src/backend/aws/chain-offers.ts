/**
 The AWS offers the virtual provider prices and orders: the instance types
 Amazon may make for one request, each with the spot or on-demand price the
 size listing reads and the limit Amazon reported.

 Amazon keeps no template between runs, so every offer line says what a later
 run pays: the machine is made fresh each time and prepared from scratch.

 @module
 */

import {
  localDateString,
  type PriceListStatus,
} from '../price-lists/price-list-types.ts';
import type { VirtualCreateRequest, } from '../asks-each-place-in-turn/create-attempt.ts';
import { readAwsCreateOffers, } from './create-offers.ts';
import { AWS_OWN_PROFILE, } from './config.ts';
import type { AwsOffer, } from './sizes-candidates.ts';

//region Types

/**
 One AWS offer as the virtual provider orders it: the offer and the day its
 price was read, with the on-demand price list's status where that list gave it.
 */
export type AwsChainOffer = {
  readonly offer: AwsOffer;
  readonly priceStatus: PriceListStatus;
  readonly priceReadOn?: string;
  readonly priceReason?: string;
};

/**
 What the AWS listing answered for the virtual provider.
 */
export type AwsChainOffers = {
  readonly offers: readonly AwsChainOffer[];
};

//endregion Types

//region Listing

/**
 Lists the AWS offers one virtual-provider request may take, cheapest first.

 @param args - virtual create request

 @returns the offers with their price read dates

 @throws {@link AwsSignInError} when nobody is signed in to AWS, or the sign-in has ended

 @throws Error when Amazon's limits leave nothing that fits

 @example
 ```ts
 const { offers } = await listAwsChainOffers({ args: { name: 'dev-01', vcpus: 4 } });
 ```
 */
export async function listAwsChainOffers({
  args,
}: {
  readonly args: VirtualCreateRequest;
},): Promise<AwsChainOffers> {
  /**
   The offers Amazon's limits allow and what each region answered.
   */
  const {
    offers,
    reads,
  } = await readAwsCreateOffers({
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.location === undefined) ? {} : { location: args.location, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.needs === undefined) ? {} : { needs: args.needs, }),
    ...((args.serverType === undefined) ? {} : { serverType: args.serverType, }),
    ...((args.rental === undefined) ? {} : { awsMarket: args.rental === 'spot' ? 'spot' as const : 'on-demand' as const, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  /**
   Day this listing read Amazon's spot prices.
   */
  const today = localDateString(new Date(),);
  /**
   Each region's answer by its name.
   */
  const byRegion = new Map(reads.map(function entry(read,) {
    return [
      read.region,
      read,
    ] as const;
  },),);
  return {
    offers: offers.map(function priced(offer,): AwsChainOffer {
      /**
       What the offer's region answered.
       */
      const read = byRegion.get(offer.region,);
      if (offer.market === 'spot') {
        /**
         When this region's spot prices were read, when they were.
         */
        const readAt = read?.spotPricesReadAt;
        return {
          offer,
          priceReadOn: (readAt === undefined)
            ? today
            : localDateString(new Date(readAt,),),
          priceStatus: (read?.spotPricesReason === undefined) ? 'current' : 'stale',
          ...((read?.spotPricesReason === undefined) ? {} : { priceReason: read.spotPricesReason, }),
        };
      }
      /**
       The region's on-demand price list answer, when it was read.
       */
      const listed = read?.onDemandPrices;
      return {
        offer,
        priceReadOn: listed?.readOn ?? today,
        priceStatus: listed?.status ?? 'current',
        ...((listed?.reason === undefined) ? {} : { priceReason: listed.reason, }),
      };
    },),
  };
}

/**
 What every AWS offer line says about a later run: Amazon keeps no template
 between runs, so the next run prepares a fresh machine from scratch.

 @returns the sentence

 @example
 ```ts
 awsKeepsNoTemplateNote(); // 'Amazon keeps no template between runs, so each later run pays the setup again on a fresh machine (sign-in: aws sso login --profile mvm)'
 ```
 */
export function awsKeepsNoTemplateNote(): string {
  return `Amazon keeps no template between runs, so each later run pays the setup again on a fresh machine (sign-in: aws sso login --profile ${AWS_OWN_PROFILE})`;
}

//endregion Listing
