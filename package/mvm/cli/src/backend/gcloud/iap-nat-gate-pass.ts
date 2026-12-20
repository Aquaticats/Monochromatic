/**
 Checking one planned region against the IAP router and NAT gate, and the
 answer a route needing no pair gives every region.
 */

import type {
  GcloudIapNatGate,
  GcloudIapNatRegionAnswer,
} from './iap-nat-gate.ts';

//region Passing the gate

/**
 Answers that a route needing no IAP pair allows every region.

 @returns the allowed answer

 @example
 ```ts
 const answer = await allowAnyRegion();
 ```
 */
export function allowAnyRegion(): Promise<GcloudIapNatRegionAnswer> {
  return Promise.resolve({ ok: true, },);
}

/**
 Checks one region against a gate and records the quota refusal when it blocks.

 @param gate - gate to ask

 @param refusals - refusal strings the caller collects

 @param region - region the next option stands in

 @returns whether the region may hold a machine

 @example
 ```ts
 const allowed = await passesIapNatGate({ gate, refusals: [], region: 'us-east1' });
 ```
 */
export async function passesIapNatGate({
  gate,
  refusals,
  region,
}: {
  readonly gate: GcloudIapNatGate;
  readonly refusals: string[];
  readonly region: string;
},): Promise<boolean> {
  /**
   Answer for this region.
   */
  const network = await gate.ensureRegion(region,);
  if (network.ok)
    return true;
  refusals.push(
    `${region}: left out because the project's Cloud Router quota is full (${String(network.used,)} of ${String(network.limit,)} routers in use; ask Google for a higher quota)`,
  );
  return false;
}

//endregion Passing the gate
