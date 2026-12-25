/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { ephemeralRun, } from '../ephemeral-run.ts';
import type {
  Backend,
  BackendKind,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  localOnlyReason,
  localRefusalReason,
  type VirtualContext,
} from './chain.ts';
import { offerPriceLine, } from './create-offer-lines.ts';
import { gatherCloudOffers, } from './gather-offers.ts';
import { imageExclusions, } from './image-exclusions.ts';
import { jobAsk, } from './job-ask.ts';
import { LISTED_SIZES, } from '../sizes-listing.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type VirtualMachineNeed,
} from '../machine-kind.ts';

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
  if (kind === 'container') {
    /**
     What the local container toolchain check answered.
     */
    const containerToolchain = await ctx.containerToolchain();
    if (containerToolchain.usable) {
      /**
       This machine's readings, which say whether local admits the work.
       */
      const probe = await ctx.probeResources();
      if (localRefusalReason({
        ask: jobAsk({
          kind,
          ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
          ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
        },),
        probe,
      },) === '') {
        return await ctx.providers
          .podman
          .sizes(args,);
      }
    }
    return await cloudSizes({
      args,
      ctx,
      needs,
      what: 'the containers and machines Beam and Google Cloud offer, in the order they are worth trying; this workstation`s Podman is first while the LXO lines admit the job, last when its load passed it over, and costs nothing by the hour:',
    },);
  }
  /**
   What the local toolchain check answered.
   */
  const toolchain = await ctx.toolchain();
  if (localOnly !== '')
    return await ctx.providers
      .libvirt
      .sizes(args,);
  if (toolchain.usable) {
    /**
     This machine's readings, which say whether local admits the work.
     */
    const probe = await ctx.probeResources();
    if (localRefusalReason({
      ask: jobAsk({
        kind,
        ...((args.image === undefined) ? {} : { image: args.image, }),
        ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
        ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
      },),
      probe,
    },) === '') {
      return await ctx.providers
        .libvirt
        .sizes(args,);
    }
  }
  return await cloudSizes({
    args,
    ctx,
    needs,
    what: 'the cheapest available machines this workstation, Beam and Google Cloud offer, in hourly price order; this workstation is first while the LXO lines admit the job, last when its load passed it over, and costs nothing by the hour:',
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
  const kind: BackendKind = 'local-beam-gcloud';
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
