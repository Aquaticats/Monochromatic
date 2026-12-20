/**
 The line and the owner notification written when local, Beam and Google Cloud
 all refuse a create for capacity.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { BeamCreateFailureKind, } from '../beam/failure.ts';
import type { GcloudCreateFailureKind, } from '../gcloud/failure.ts';
import type { ContainerRouteFailureKind, } from '../route-failure.ts';
import { newRecord, } from './chain-records.ts';
import type { VirtualContext, } from './chain-types.ts';
import { allProvidersFullBody, } from './notify-owner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Whether every cloud machine offer refused for want of room and this workstation
 had none either.

 @param localCapacityRefusal - whether the local step had no room

 @param beamKinds - failure kinds of every Beam offer tried

 @param gcloudKinds - failure kinds of every Google Cloud offer tried

 @returns whether both providers had offers, every one refused for capacity or full quota, and local was full

 @example
 ```ts
 allProvidersFull({ beamKinds: ['capacity'], gcloudKinds: ['capacity'], localCapacityRefusal: true });
 ```
 */
export function allProvidersFull({
  beamKinds,
  gcloudKinds,
  localCapacityRefusal,
}: {
  readonly beamKinds: readonly (BeamCreateFailureKind | GcloudCreateFailureKind | ContainerRouteFailureKind)[];
  readonly gcloudKinds: readonly (BeamCreateFailureKind | GcloudCreateFailureKind | ContainerRouteFailureKind)[];
  readonly localCapacityRefusal: boolean;
},): boolean {
  if ((!localCapacityRefusal) || (beamKinds.length === 0)
    || (gcloudKinds.length === 0))
    return false;
  for (const kind of beamKinds) {
    if ((kind !== 'capacity') && (kind !== 'account-quota')
      && (kind !== 'quota'))
      return false;
  }
  for (const kind of gcloudKinds) {
    if ((kind !== 'capacity') && (kind !== 'quota'))
      return false;
  }
  return true;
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
