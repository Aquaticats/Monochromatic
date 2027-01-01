/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { ephemeralRun, } from '../ephemeral-run.ts';
import {
  AUTO_BACKEND_KIND,
  type Backend,
  type BackendKind,
  type RunOutcome,
  type SizesAnswer,
  type SizesRequest,
} from '../types.ts';
import {
  localOnlyReason,
  type VirtualContext,
} from './chain.ts';
import { describeAskOrder, } from './creation-order.ts';
import { offerPriceLine, } from './create-offer-lines.ts';
import { gatherCloudOffers, } from './gather-offers.ts';
import { imageExclusions, } from './image-exclusions.ts';
import { PROVIDER_NAMES, } from '../provider-record-types.ts';
import { providersWithoutDiskSize, } from '../disk-size-providers.ts';
import { admitThisWorkstation, } from './run-commit-local-admission.ts';
import { LISTED_SIZES, } from '../sizes-listing.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type VirtualMachineNeed,
} from '../machine-kind.ts';
import { noRentedPlaceIsLeftReason, } from '../rental-kind.ts';

//region Sizes, update and run

/**
 Lists the cloud offers one request may take, first the one a create asks first.

 @param args - the floors and image a create takes

 @param ctx - virtual context

 @param needs - validated needs of the request

 @param what - line that says what is listed

 @returns the listing's lines

 @example
 ```ts
 const answer = await cloudSizes({ args: {}, ctx, needs: [], what: 'offers:' });
 ```
 */
async function cloudSizes({
  args,
  ctx,
  needs,
  what,
}: {
  readonly args: SizesRequest;
  readonly ctx: VirtualContext;
  readonly needs: readonly VirtualMachineNeed[];
  readonly what: string;
},): Promise<SizesAnswer> {
  /**
   Providers whose offers could not be listed, with why.
   */
  const failures: string[] = [];
  /**
   Every offer in the order a create asks them.
   */
  const plan = await gatherCloudOffers({
    args: {
      ...args,
      name: 'sizes',
      needs,
    },
    ctx,
    exclusions: imageExclusions({
      image: args.image ?? '',
      kind: machineKindForNeeds(needs,),
      providers: ctx.providers,
    },),
    listingFailed: function noteFailure({
      provider,
      reason,
    },) {
      failures.push(`the offers of ${provider} could not be listed: ${reason}`,);
    },
  },);
  /**
   How many offers stay unprinted.
   */
  const unprinted = plan.offers
    .length
    - LISTED_SIZES;
  return {
    lines: [
      what,
      ...plan.notes,
      ...failures,
      ...plan.offers
        .slice(
        0,
        LISTED_SIZES,
        )
        .map(function oneOffer(offer,) {
          return offerPriceLine(offer,);
        },),
      ...((unprinted > 0) ? [`and ${String(unprinted,)} more, none of them asked before these`,] : []),
      ...plan.leftOut
        .map(function whyLeftOut({
          cheaperMachine,
          offer,
        },) {
          return `never taken: ${offer.description}, because ${cheaperMachine.description} costs less`;
        },),
    ],
  };
}

/**
 Answers what a create would take: the local guest when local admits it, or
 Beam's size words otherwise.

 @param ctx - virtual context

 @param args - sizes request

 @returns the listing's lines

 @example
 ```ts
 const answer = await sizesOverChain({ args: {}, ctx });
 ```
 */
export async function sizesOverChain({
  args,
  ctx,
}: {
  readonly args: SizesRequest;
  readonly ctx: VirtualContext;
},): Promise<SizesAnswer> {
  /**
   Validated needs of this request.
   */
  const needs = validateVirtualMachineNeeds(args.needs ?? [],);
  /**
   Whether this request could only run locally.
   */
  const localOnly = await localOnlyReason({
    ...((args.image === undefined) ? {} : { image: args.image, }),
    isLocalCustomTemplate: ctx.isLocalCustomTemplate,
  },);
  /**
   Machine kind this request asks for.
   */
  const kind = (localOnly === '') ? machineKindForNeeds(needs,) : 'virtual-machine';
  if (localOnly !== '') {
    if (args.rental !== undefined)
      throw new Error(noRentedPlaceIsLeftReason(args.rental,),);
    return await ctx.providers
      .libvirt
      .sizes(args,);
  }
  if (args.rental !== undefined) {
    return await cloudSizes({
      args,
      ctx,
      needs,
      what: `${describeAskOrder({
        kind,
        standing: 'not-rented',
      },)}:`,
    },);
  }
  /**
   Places that cannot make the image the request names.
   */
  const exclusions = new Map([
    ...imageExclusions({
      image: args.image ?? '',
      kind,
      providers: ctx.providers,
    },),
    ...providersWithoutDiskSize({
      ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
      providers: PROVIDER_NAMES,
    },),
  ],);
  /**
   Where this workstation stands, read as a create reads it.
   */
  const admission = await admitThisWorkstation({
    ctx,
    exclusions,
    ...((args.image === undefined) ? {} : { image: args.image, }),
    kind,
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  if (admission.order === 'first') {
    return await ((kind === 'container')
      ? ctx.providers
        .podman
        .sizes(args,)
      : ctx.providers
        .libvirt
        .sizes(args,));
  }
  return await cloudSizes({
    args,
    ctx,
    needs,
    what: `${describeAskOrder({
      kind,
      standing: admission.order,
    },)}:`,
  },);
}

/**
 Refreshes the cloud provider's catalogue and credential check through Google
 Cloud's update, the provider that holds the shared rate table.

 @param ctx - virtual context

 @example
 ```ts
 await updateOverChain({ ctx });
 ```
 */
export async function updateOverChain({ ctx, }: { readonly ctx: VirtualContext; },): Promise<void> {
  await ctx.providers
    .gcloud
    .update({},);
}

/**
 Creates an ephemeral virtual machine, runs a command in it, and destroys it
 through the chain, so the teardown sweeps every provider.

 @param args - run arguments

 @param backend - the virtual backend whose operations the run uses

 @returns the guest command's answer and whether the machine is confirmed gone

 @example
 ```ts
 const outcome = await runOverChain({ args: { words: ['uname'] }, backend, ctx });
 ```
 */
export function runOverChain({
  args,
  backend,
  ctx,
}: {
  readonly args: Parameters<Backend['run']>[0];
  readonly backend: Backend;
  readonly ctx: VirtualContext;
},): Promise<RunOutcome> {
  if (ctx.providers
    .beam
    === undefined) {
    throw new Error('the virtual provider is not ready yet',);
  }
  /**
   Kind the virtual provider registers as, named in the may-still-stand sentence.
   */
  const kind: BackendKind = AUTO_BACKEND_KIND;
  return ephemeralRun({
    ...args,
    ops: {
      clone: backend.clone,
      create: backend.create,
      destroy: backend.destroy,
      exec: backend.exec,
      kind,
    },
  },);
}

//endregion Sizes, update and run
