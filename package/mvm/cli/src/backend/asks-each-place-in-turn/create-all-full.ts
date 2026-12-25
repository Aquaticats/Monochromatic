/**
 The line and the owner notification written when local, Beam and Google Cloud
 all refuse a create for capacity.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { AwsCreateFailureKind, } from '../aws/refusal-kinds.ts';
import type { BeamCreateFailureKind, } from '../beam/failure.ts';
import type { GcloudCreateFailureKind, } from '../gcloud/failure.ts';
import type { ContainerRouteFailureKind, } from '../route-failure.ts';
import { newRecord, } from './chain-records.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  allProvidersFullBody,
  type OwnerNotificationOutcome,
} from './notify-owner.ts';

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
  awsKinds = [],
  beamKinds,
  gcloudKinds,
  localCapacityRefusal,
}: {
  readonly awsKinds?: readonly AwsCreateFailureKind[];
  readonly beamKinds: readonly (BeamCreateFailureKind | GcloudCreateFailureKind | ContainerRouteFailureKind)[];
  readonly gcloudKinds: readonly (BeamCreateFailureKind | GcloudCreateFailureKind | ContainerRouteFailureKind)[];
  readonly localCapacityRefusal: boolean;
},): boolean {
  if ((!localCapacityRefusal) || (beamKinds.length === 0)
    || (gcloudKinds.length === 0))
    return false;
  for (const kind of awsKinds) {
    if ((kind !== 'capacity') && (kind !== 'quota'))
      return false;
  }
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
 Says for the provider record whether the owner was told, and why not.

 @param failure - why the notification did not go out, empty text when it did

 @param sent - whether the notification server has it

 @returns one sentence

 @example
 ```ts
 ownerToldSentence({ sent: false, failure: 'no notification service' });
 ```
 */
function ownerToldSentence({
  failure,
  sent,
}: OwnerNotificationOutcome,): string {
  return sent ? 'The owner was told by a desktop notification.' : `The owner was not told: ${failure}`;
}

/**
 Tells the owner, writes the refusal record, with whether the owner was told,
 and answers the refusal line.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param refusals - one sentence per provider's refusal

 @returns the refusal line written for the owner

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
    note: `${noteLine} ${ownerToldSentence(notice,)}`,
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
