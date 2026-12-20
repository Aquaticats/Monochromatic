/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import type { ProviderName, } from '../provider-records.ts';
import type {
  Backend,
  BackendKind,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  listAllProviders,
  listingFailuresSentence,
  localOnlyReason,
  markReady,
  matchesOfName,
  newRecord,
  providerLabel,
  routeFollowUp,
  validateNameAcrossChain,
  withGcloudPlacement,
  type ProviderListing,
  type VirtualContext,
} from './chain.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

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
   Whether this request could only run locally.
   */
  const localOnly = await localOnlyReason({
    ...((args.image === undefined) ? {} : { image: args.image, }),
    isLocalCustomTemplate: ctx.isLocalCustomTemplate,
  },);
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
    if (!probe.atOrAboveThreshold)
      return await ctx.providers
        .libvirt
        .sizes(args,);
  }
  return await ctx.providers
    .beam
    .sizes(args,);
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
    .update();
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
