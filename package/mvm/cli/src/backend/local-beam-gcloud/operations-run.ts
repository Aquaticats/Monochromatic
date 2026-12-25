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
import { planCloudOffers, } from './create-offers.ts';
import { imageExclusions, } from './image-exclusions.ts';
import { jobAsk, } from './job-ask.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
} from '../machine-kind.ts';

//region Sizes, update and run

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
    /**
     Beam's published tier prices read at this listing's choice.
     */
    const beamPrices = await ctx.readBeamPriceList();
    /**
     Cloud Run's prices read at this listing's choice.
     */
    const cloudRunPrices = await ctx.readCloudRunPriceList();
    /**
     Container offers in hourly price order.
     */
    const plan = planCloudOffers({
      args: {
        name: 'sizes',
        needs,
        ...((args.image === undefined) ? {} : { image: args.image, }),
        ...((args.location === undefined) ? {} : { location: args.location, }),
        ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
        ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
        ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
      },
      beamPrices,
      cloudRunPrices,
      exclusions: imageExclusions({
        image: args.image ?? '',
        providers: ctx.providers,
      },),
      gcloudOffers: [],
      gcloudPrices: {
        reason: 'a container job uses no Compute Engine offer',
        status: 'unavailable',
      },
    },);
    return {
      lines: [
        'the cheapest container offers this workstation, Beam and Google Cloud offer, in hourly price order; this workstation`s Podman is first while the LXO lines admit the job, last when its load passed it over, and costs nothing by the hour:',
        ...plan.notes,
        ...plan.offers
          .map(function oneOffer(offer,) {
            return offerPriceLine(offer,);
          },),
      ],
    };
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
  /**
   Beam's published tier prices read at this listing's choice.
   */
  const beamPrices = await ctx.readBeamPriceList();
  /**
   Google Cloud's Compute Engine prices read at this listing's choice.
   */
  const gcloudPrices = await ctx.readGcloudPriceList();
  /**
   Places that cannot make the image asked about.
   */
  const exclusions = imageExclusions({
    image: args.image ?? '',
    providers: ctx.providers,
  },);
  /**
   Google Cloud offers built from its catalogue and price list.
   */
  const gcloudOffers = exclusions.has('gcloud',) ? [] : await ctx.listGcloudOffers({
    args: {
      name: 'sizes',
      needs,
      ...((args.image === undefined) ? {} : { image: args.image, }),
      ...((args.location === undefined) ? {} : { location: args.location, }),
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
      ...((args.serverType === undefined) ? {} : { serverType: args.serverType, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    },
    prices: gcloudPrices,
  },);
  /**
   Every cloud virtual-machine offer in hourly price order and the named fallback notes.
   */
  const plan = planCloudOffers({
    args: {
      name: 'sizes',
      needs,
      ...((args.image === undefined) ? {} : { image: args.image, }),
      ...((args.location === undefined) ? {} : { location: args.location, }),
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
      ...((args.serverType === undefined) ? {} : { serverType: args.serverType, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    },
    beamPrices,
    cloudRunPrices: {
      reason: 'a virtual machine job uses no Cloud Run offer',
      status: 'unavailable',
    },
    exclusions,
    gcloudOffers,
    gcloudPrices,
  },);
  return {
    lines: [
      'the cheapest available machines this workstation, Beam and Google Cloud offer, in hourly price order; this workstation is first while the LXO lines admit the job, last when its load passed it over, and costs nothing by the hour:',
      ...plan.notes,
      ...plan.offers
        .map(function oneOffer(offer,) {
          return offerPriceLine(offer,);
        },),
    ],
  };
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
