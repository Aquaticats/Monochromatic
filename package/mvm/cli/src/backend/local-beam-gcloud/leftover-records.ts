/**
 Telling a leftover provider record from the record of a machine another caller made just now.

 @module
 */

import {
  isProviderName,
  NO_PROVIDER_RECORD,
  type ProviderRecord,
} from '../provider-records.ts';
import type {
  ProviderListing,
  VirtualContext,
} from './chain-types.ts';
import {
  asSeen,
  mayStandUnread,
} from './chain-listings.ts';

//region Leftover records

/**
 Removes the records of machines no provider lists any more.

 A listing of every provider takes seconds, and a create can end while it runs. That machine has a record and is
 missing from the listing, so a record is a leftover only when it stood before the listing began and is still the same.

 @param before - records read before the listing began

 @param ctx - virtual context

 @param listings - complete listings of every provider

 @example
 ```ts
 const before = await ctx.records.list();
 await removeRecordsWithoutAMachine({ before, ctx, listings: await listAllProviders(ctx.providers) });
 ```
 */
export async function removeRecordsWithoutAMachine({
  before,
  ctx,
  listings,
}: {
  readonly before: readonly ProviderRecord[];
  readonly ctx: VirtualContext;
  readonly listings: readonly ProviderListing[];
},): Promise<void> {
  await Promise.all(before.map(async function reconcile(record,) {
    if ((record.state === 'creating') && (await ctx.records
      .ownerIsAlive(record,)))
      return;
    /**
     Whether any provider still lists the record's machine.
     */
    const seen = asSeen(listings,);
    /**
     Whether a row shows the record's machine.
     */
    const listed = seen.some(function holds(listing,) {
      return listing.machines
        .some(function same(vm,) {
          return vm.name === record.name;
        },);
    },);
    /**
     Provider the record names, when the chain reaches it.
     */
    const recordProvider = record.provider;
    if (!isProviderName(recordProvider,))
      return;
    if (listed || mayStandUnread({
      listings,
      provider: recordProvider,
      ...(record.zone === undefined ? {} : { place: record.zone, }),
    },))
      return;
    /**
     The record as it stands now, which a create that ended meanwhile has rewritten.
     */
    const now = await ctx.records
      .read(record.name,);
    if ((now === NO_PROVIDER_RECORD)
      || (now.attempt !== record.attempt)
      || (now.state !== record.state))
      return;
    await ctx.records
      .remove(record.name,);
  },),);
}

//endregion Leftover records
