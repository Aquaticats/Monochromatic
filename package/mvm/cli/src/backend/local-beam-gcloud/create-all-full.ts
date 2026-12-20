/**
 The line and the owner notification written when local, Beam and Google Cloud
 all refuse a create for capacity.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { BeamCreateFailureKind, } from '../beam/failure.ts';
import type { GcloudCreateFailureKind, } from '../gcloud/failure.ts';
import { newRecord, } from './chain-records.ts';
import type { VirtualContext, } from './chain-types.ts';
import { allProvidersFullBody, } from './notify-owner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Whether every provider that the create could try refused for want of room.

 @param localCapacityRefusal - whether the local step had no room

 @param beamKind - kind of Beam failure

 @param gcloudKind - kind of Google Cloud failure

 @returns whether all three refused for capacity or full quota

 @example
 ```ts
 allProvidersFull({ beamKind: 'capacity', gcloudKind: 'capacity', localCapacityRefusal: true });
 ```
 */
export function allProvidersFull({
  beamKind,
  gcloudKind,
  localCapacityRefusal,
}: {
  readonly beamKind: BeamCreateFailureKind;
  readonly gcloudKind: GcloudCreateFailureKind;
  readonly localCapacityRefusal: boolean;
},): boolean {
  return localCapacityRefusal
    && ((beamKind === 'capacity') || (beamKind === 'account-quota'))
    && ((gcloudKind === 'capacity') || (gcloudKind === 'quota'));
}

/**
 Tells the owner, writes the refusal record and answers the line it wrote.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param refusals - one sentence per provider's refusal

 @returns the line written for the owner

 @example
 ```ts
 const line = await tellOwnerAllFull({ ctx, name: 'dev-01', refusals });
 ```
 */
export async function tellOwnerAllFull({
  ctx,
  name,
  refusals,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly refusals: readonly string[];
},): Promise<string> {
  /**
   Logger scoped to this refusal.
   */
  const rl = tagged({
    tag: tellOwnerAllFull.name,
    l,
  },);
  /**
   The line written into the record and printed.
   */
  const noteLine = allProvidersFullBody({
    name,
    refusals,
  },);
  /**
   What the desktop notification attempt came to.
   */
  const notice = await ctx.notifyOwner({
    name,
    refusals,
  },);
  /**
   Refusal record kept so a person can read the line.
   */
  const refused = await newRecord({
    ctx,
    name,
    note: noteLine,
    provider: 'gcloud',
    state: 'refused',
  },);
  await ctx.records
    .writeReplacing(refused,);
  rl.info(noteLine,);
  if (!notice.sent) {
    rl.warn(`desktop notification did not go out: ${notice.failure}`,);
  }
  return noteLine;
}
