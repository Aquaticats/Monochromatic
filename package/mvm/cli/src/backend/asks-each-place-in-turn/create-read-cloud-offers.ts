/**
 Reading what each cloud provider offers for one create: its price list, its
 offers, and the plan that orders the fitting ones by hourly price.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import type {
  MachineKind,
  VirtualMachineNeed,
} from '../machine-kind.ts';
import type { CloudRunPriceListRead, } from '../price-lists/cloudrun-price-list.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import { planCloudOffers, } from './create-offers.ts';
import type { ImageExclusions, } from './image-exclusions.ts';

//region Cloud offers

/**
 Reads each provider's price list and offers for one create and orders every
 fitting offer by hourly price. A listing that fails leaves its provider without
 offers and is noted.

 @param args - create request as the caller made it

 @param ctx - virtual context

 @param exclusions - places that cannot make the request's image

 @param kind - kind of machine the job runs on

 @param needs - validated needs

 @param notAboutRoom - refusals that are not about room, appended to when a listing fails

 @param refusals - sentences naming each provider's refusal, appended to likewise

 @returns the offers in the order to try them, with the notes about price lists

 @example
 ```ts
 const plan = await readCloudOffers({ args, ctx, exclusions, kind, needs, notAboutRoom, refusals });
 ```
 */
export async function readCloudOffers({
  args,
  ctx,
  exclusions,
  kind,
  needs,
  notAboutRoom,
  refusals,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly kind: MachineKind;
  readonly needs: readonly VirtualMachineNeed[];
  readonly notAboutRoom: string[];
  readonly refusals: string[];
},): Promise<ReturnType<typeof planCloudOffers>> {
  /**
   Beam's published tier prices read at this choice.
   */
  const beamPrices = await ctx.readBeamPriceList();
  /**
   Google Cloud's Compute Engine prices read at this choice, for virtual machines only.
   */
  const gcloudPrices = (kind === 'virtual-machine')
    ? await ctx.readGcloudPriceList()
    : {
      reason: 'a container job uses no Compute Engine offer',
      status: 'unavailable' as const,
    };
  /**
   Cloud Run's job prices read at this choice, for containers only.
   */
  const cloudRunPrices: CloudRunPriceListRead = (kind === 'container')
    ? await ctx.readCloudRunPriceList()
    : {
      reason: 'a virtual machine job uses no Cloud Run offer',
      status: 'unavailable' as const,
    };
  /**
   Google Cloud offers built from its catalogue and price list.
   */
  const gcloudOffers: readonly GcloudPricedOffer[] = ((kind === 'container') || exclusions.has('gcloud',))
    ? []
    : await (async function offersOrFailure(): Promise<readonly GcloudPricedOffer[]> {
      try {
        return await ctx.listGcloudOffers({
          args,
          prices: gcloudPrices,
        },);
      }
      catch (error: unknown) {
        /**
         What the listing refused with.
         */
        const failure = `Google Cloud offer listing failed: ${caughtValueText(error,)}`;
        refusals.push(failure,);
        notAboutRoom.push(failure,);
        return [];
      }
    })();
  /**
   Cloud Run offers built from its price list.
   */
  const cloudRunOffers: readonly CloudRunPricedOffer[] = ((kind === 'container') && (!exclusions.has('gcloud-run',)))
    ? await (async function runOffersOrFailure(): Promise<readonly CloudRunPricedOffer[]> {
      try {
        return await ctx.listCloudRunOffers({
          args: {
            ...args,
            needs,
          },
          prices: cloudRunPrices,
        },);
      }
      catch (error: unknown) {
        /**
         What the listing refused with.
         */
        const failure = `Cloud Run offer listing failed: ${caughtValueText(error,)}`;
        refusals.push(failure,);
        notAboutRoom.push(failure,);
        return [];
      }
    })()
    : [];
  return planCloudOffers({
    args: {
      ...args,
      needs,
    },
    beamPrices,
    cloudRunOffers,
    cloudRunPrices,
    exclusions,
    gcloudOffers,
    gcloudPrices,
  },);
}

//endregion Cloud offers
