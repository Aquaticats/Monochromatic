/**
 Reading every price list and catalogue one job's offers come from, and handing
 the offers to {@link planCloudOffers}.

 Every provider is read before the first offer is tried, because the cheapest one
 is known only when all have answered.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { AwsChainOffer, } from '../aws/chain-offers.ts';
import { machineKindForNeeds, } from '../machine-kind.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  planCloudOffers,
  type CloudOfferPlan,
  type VirtualCreateRequest,
} from './create-offers.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import { moveNaughtySpotOffersBehind, } from './naughty-spot-offers.ts';

//region Types

/**
 What gathering offers is given.
 */
type OfferAsk = {
  /**
   The job's request, with its needs.
   */
  readonly args: VirtualCreateRequest;
  /**
   The virtual provider's context, which reads the lists.
   */
  readonly ctx: VirtualContext;
  /**
   Places that cannot make the request's image.
   */
  readonly exclusions: ImageExclusions;
};

/**
 Told of a provider whose offers could not be listed, with why; the other
 providers' offers stand.
 */
type ListingFailed = (failure: {
  readonly provider: 'aws' | 'gcloud' | 'gcloud-run';
  readonly reason: string;
},) => void;

//endregion Types

//region All offers

/**
 Reads every offer one job may run on, cheapest first.

 @param args - the job's request, with its needs

 @param ctx - virtual context

 @param exclusions - places that cannot make the request's image

 @param listingFailed - told of a provider whose offers could not be listed

 @returns the ordered offers, those left out, and the price lists' fallback notes

 @example
 ```ts
 const plan = await gatherCloudOffers({ args: { name: 'dev-01' }, ctx, exclusions: new Map(), listingFailed });
 ```
 */
export async function gatherCloudOffers({
  args,
  ctx,
  exclusions,
  listingFailed,
}: OfferAsk & { readonly listingFailed: ListingFailed; },): Promise<CloudOfferPlan> {
  /**
   Whether a container can run this job, so Cloud Run is asked about too.
   */
  const aContainerWillDo = machineKindForNeeds(args.needs ?? [],) === 'container';
  /**
   Lists one provider's offers, or none with word of why.

   @param list - reads the offers

   @param provider - provider they are of

   @returns the offers
   */
  async function offersOrNone<const TOffer,>({
    list,
    provider,
  }: {
    readonly list: () => Promise<readonly TOffer[]>;
    readonly provider: 'aws' | 'gcloud' | 'gcloud-run';
  },): Promise<readonly TOffer[]> {
    if (exclusions.has(provider,))
      return [];
    try {
      return await list();
    }
    catch (error: unknown) {
      listingFailed({
        provider,
        reason: caughtValueText(error,),
      },);
      return [];
    }
  }
  /**
   Price lists, read at this choice.
   */
  const [
    beamPrices,
    gcloudPrices,
    cloudRunPrices,
  ] = await Promise.all([
    ctx.readBeamPriceList(),
    ctx.readGcloudPriceList(),
    aContainerWillDo
      ? ctx.readCloudRunPriceList()
      : {
        reason: 'this job needs a virtual machine and uses no Cloud Run offer',
        status: 'unavailable' as const,
      },
  ],);
  /**
   Google Cloud's machines and jobs.
   */
  const [
    gcloudOffers,
    cloudRunOffers,
    awsOffers,
  ] = await Promise.all([
    offersOrNone({
      list: async function machines() {
        return await ctx.listGcloudOffers({
          args,
          prices: gcloudPrices,
        },);
      },
      provider: 'gcloud',
    },),
    aContainerWillDo
      ? offersOrNone({
        list: async function jobs() {
          return await ctx.listCloudRunOffers({
            args,
            prices: cloudRunPrices,
          },);
        },
        provider: 'gcloud-run',
      },)
      : [],
    ((exclusions.has('aws',))
      || (ctx.listAwsOffers === undefined))
      ? []
      : offersOrNone({
        list: async function amazonMachines(): Promise<readonly AwsChainOffer[]> {
          /**
           The offers with the price each was read at.
           */
          const answer = await ctx.listAwsOffers?.({
            args: {
              ...args,
              needs: args.needs ?? [],
            },
          },);
          return answer?.offers ?? [];
        },
        provider: 'aws',
      },),
  ],);
  /**
   Every fitting offer, in the price order before the spot-machine log is read.
   */
  const plan = planCloudOffers({
    args,
    awsOffers,
    beamPrices,
    cloudRunOffers,
    cloudRunPrices,
    exclusions,
    gcloudOffers,
    gcloudPrices,
  },);
  /**
   Naughty spot providers read once for this call.
   */
  const verdicts = await ctx.spotProviderVerdicts();
  /**
   Offers with a naughty provider's spot offers moved behind the other spot offers.
   */
  const ordered = moveNaughtySpotOffersBehind({
    offers: plan.offers,
    verdicts,
  },);
  if (ordered.notice !== '') {
    process.stderr
      .write(`${ordered.notice}\n`,);
  }
  return {
    ...plan,
    offers: ordered.offers,
  };
}

//endregion All offers
