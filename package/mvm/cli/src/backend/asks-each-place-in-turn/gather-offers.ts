/**
 Reading every price list and catalogue one job's offers come from, and handing
 the offers to {@link planCloudOffers}.

 A job that a container can run is asked about in two steps, because Google
 Cloud's catalogue takes long to read: first the containers that cost no more
 than the machine they replace, and only when none of them has room, everything
 else.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { AwsChainOffer, } from '../aws/chain-offers.ts';
import { machineKindForNeeds, } from '../machine-kind.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  planCloudOffers,
  type CloudOffer,
  type CloudOfferPlan,
  type VirtualCreateRequest,
} from './create-offers.ts';
import type { ImageExclusions, } from './image-exclusions.ts';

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
 Reads every offer one job may run on, in the order they are worth trying.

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
  return planCloudOffers({
    args,
    awsOffers,
    beamPrices,
    cloudRunOffers,
    cloudRunPrices,
    exclusions,
    gcloudOffers,
    gcloudPrices,
  },);
}

//endregion All offers

//region Offers in turn

/**
 Yields one job's offers in the order they are worth trying, reading Google
 Cloud's catalogue only when no container that is worth its price had room.

 @param args - the job's request, with its needs

 @param ctx - virtual context

 @param exclusions - places that cannot make the request's image

 @param listingFailed - told of a provider whose offers could not be listed

 @param note - takes each fallback note of the price lists, once

 @returns the offers, read as the caller asks for them

 @yields each offer, the next only when the caller asks on

 @example
 ```ts
 for await (const offer of cloudOffersInTurn({ args, ctx, exclusions, listingFailed, note })) { … }
 ```
 */
export async function* cloudOffersInTurn({
  args,
  ctx,
  exclusions,
  listingFailed,
  note,
}: OfferAsk & {
  readonly listingFailed: ListingFailed;
  readonly note: (text: string,) => void;
},): AsyncGenerator<CloudOffer> {
  /**
   Containers tried in the first step, by their description.
   */
  const tried = new Set<string>();
  /**
   Notes already told.
   */
  const told = new Set<string>();
  /**
   Tells each note of a plan that was not told before.

   @param plan - plan whose notes are told
   */
  function tellNotes(plan: CloudOfferPlan,): void {
    for (const text of plan.notes) {
      if (!told.has(text,)) {
        told.add(text,);
        note(text,);
      }
    }
  }
  if (machineKindForNeeds(args.needs ?? [],) === 'container') {
    /**
     Beam's offers alone, whose price list is one small page.
     */
    const first = planCloudOffers({
      args,
      beamPrices: await ctx.readBeamPriceList(),
      cloudRunOffers: [],
      cloudRunPrices: { status: 'current', },
      exclusions,
      gcloudOffers: [],
      gcloudPrices: { status: 'current', },
    },);
    if (first.preferredContainers
      .length
      > 0)
      tellNotes(first,);
    for (const offer of first.preferredContainers) {
      tried.add(offer.description,);
      yield offer;
    }
  }
  /**
   Every offer.
   */
  const plan = await gatherCloudOffers({
    args,
    ctx,
    exclusions,
    listingFailed,
  },);
  tellNotes(plan,);
  for (const offer of plan.offers) {
    if (!tried.has(offer.description,))
      yield offer;
  }
}

//endregion Offers in turn
