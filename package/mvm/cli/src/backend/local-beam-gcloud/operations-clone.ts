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
import {
  asSeen,
  blockingFailuresSentence,
  mayStandUnread,
} from './chain-listings.ts';
import {
  isProviderName,
  NO_PROVIDER_RECORD,
  type ProviderName,
} from '../provider-records.ts';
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

//region Clone

/**
 Clones a machine on the provider that holds its source, recording the new
 machine on the same provider.

 @param ctx - virtual context

 @param args - clone arguments

 @throws Error when the destination name is held or the source is missing or
 ambiguous

 @example
 ```ts
 await cloneOverChain({ args: { destination: 'dev-02', source: 'dev-01' }, ctx });
 ```
 */
export async function cloneOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<Backend['clone']>[0];
  readonly ctx: VirtualContext;
},): Promise<void> {
  validateNameAcrossChain(args.source,);
  validateNameAcrossChain(args.destination,);
  /**
   State of an existing record for the destination.
   */
  const existing = await ctx.records
    .read(args.destination,);
  if ((existing !== NO_PROVIDER_RECORD) && (existing.state === 'creating')
    && (await ctx.records
      .ownerIsAlive(existing,))) {
    throw new Error(
      `the create of ${VM_PREFIX}${args.destination} is still in progress in process ${String(existing.pid,)}; wait for it before cloning into that name`,
    );
  }
  /**
   Listings of all three providers, checked for a held destination name.
   */
  const listings = await listAllProviders(ctx.providers,);
  /**
   Failures of any listing nothing can be decided from.
   */
  const failures = blockingFailuresSentence(listings,);
  if (failures !== '') {
    throw new Error(
      `could not check whether ${args.destination} is free on local, Beam and Google Cloud: ${failures}`,
    );
  }
  /**
   Matches of the destination name.
   */
  const taken = matchesOfName({
    listings: asSeen(listings,),
    name: args.destination,
  },);
  if (taken.length > 0) {
    throw new Error(
      `${VM_PREFIX}${args.destination} is already held on ${
        taken.map(function label(match,) {
          return providerLabel(match.provider,);
        },)
          .join(', ',)
      }; nothing was cloned. Run \`mvm --backend local-beam-gcloud destroy ${args.destination}\` to end it if it is yours`,
    );
  }
  if (existing !== NO_PROVIDER_RECORD) {
    /**
     Provider the destination record names, when the chain reaches it.
     */
    const existingProvider = existing.provider;
    if ((existing.state !== 'refused') && isProviderName(existingProvider,)
      && mayStandUnread({
        listings,
        provider: existingProvider,
        ...(existing.zone === undefined ? {} : { place: existing.zone, }),
      },)) {
      throw new Error(
        `this computer records ${VM_PREFIX}${args.destination} on ${providerLabel(existingProvider,)}, where the place it may stand in did not answer, so the name may be held; nothing was cloned. ${listingFailuresSentence(listings,)}`,
      );
    }
    await ctx.records
      .remove(args.destination,);
  }
  /**
   Provider and record that hold the source machine.
   */
  const source = await routeFollowUp({
    ctx,
    name: args.source,
    operation: 'clone',
  },);
  /**
   Provider the source record names.
   */
  const { provider: sourceProvider, } = source.record;
  if (!isProviderName(sourceProvider,))
    throw new Error(
      `the provider record of ${VM_PREFIX}${args.source} names ${sourceProvider}, which the local-beam-gcloud provider does not reach; use \`mvm --backend ${sourceProvider} clone\``,
    );
  /**
   Record written before the clone, so a crash during it is recoverable.
   */
  const creating = await newRecord({
    ctx,
    name: args.destination,
    ...((args.forOneCommand === true) ? { owner: 'run' as const, } : {}),
    provider: sourceProvider,
    state: 'creating',
    ...(source.record
      .project
      === undefined ? {} : { project: source.record
        .project, }),
    ...(source.record
      .zone
      === undefined ? {} : { zone: source.record
        .zone, }),
  },);
  await ctx.records
    .writeCreating(creating,);
  try {
    await withGcloudPlacement({
      operation: async function runClone(): Promise<void> {
        await source.provider
          .clone(args,);
      },
      record: source.record,
    },);
  }
  catch (error: unknown) {
    /**
     Cleanup after the failed clone.
     */
    const cleanup = await discardFailedAttempt({
      ctx,
      name: args.destination,
      nameTaken: false,
      ...(source.record
        .zone
        === undefined ? {} : { placedBy: { location: source.record
          .zone, }, }),
      provider: sourceProvider,
    },);
    if (!cleanup.gone) {
      throw new Error(
        `cloning ${args.source} into ${args.destination} on ${providerLabel(sourceProvider,)} failed: ${
          caughtValueText(error,)
        }. ${
          attemptMayStandSentence({
            failure: cleanup.failure,
            name: args.destination,
            provider: sourceProvider,
          },)
        }`,
        { cause: error },
      );
    }
    throw error;
  }
  await markReady({
    ctx,
    creating,
    providerName: (sourceProvider === 'libvirt')
      ? args.destination
      : `${VM_PREFIX}${args.destination}`,
    ...(source.record
      .project
      === undefined ? {} : { project: source.record
        .project, }),
    ...(source.record
      .zone
      === undefined ? {} : { zone: source.record
        .zone, }),
  },);
}

//endregion Clone
