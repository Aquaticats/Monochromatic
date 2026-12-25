/**
 Reading what each region answers to one size listing: which regions are
 searched, what the account may run in each, and which types each names a price
 for.

 @module
 */

import { AwsCallError, } from './failure.ts';
import type { AwsInstanceType, } from './records.ts';
import {
  readInstanceTypes,
  readLimits,
  readOnDemandPrices,
  readRegions,
  readSpotPrices,
  type AwsLimits,
} from './reads.ts';
import {
  requestableTypes,
  type AwsRegionRead,
} from './sizes-candidates.ts';

//region Reading

/**
 The regions a listing searches: those the caller named, else every region
 enabled for the account.

 @param location - region names separated by commas or spaces, or omitted

 @returns the region names

 @throws Error when a named region is not enabled for the account

 @example
 ```ts
 const regions = await regionsToSearch('us-east-1');
 ```
 */
export async function regionsToSearch(location?: string,): Promise<readonly string[]> {
  /**
   Regions enabled for the account.
   */
  const enabled = await readRegions();
  /**
   Words the caller wrote.
   */
  const named = (location ?? '').replaceAll(
    ',',
    ' ',
  )
    .split(' ',)
    .filter(function notEmpty(word,) {
      return word !== '';
    },);
  if (named.length === 0)
    return enabled;
  for (const region of named) {
    if (!enabled.includes(region,)) {
      throw new Error(
        `no AWS region enabled for this account is named "${region}"; the enabled ones are ${enabled.join(', ',)}`,
      );
    }
  }
  // A region written twice is one region, listed once.
  return Array.from(new Set(named,),);
}

/**
 Whether the limits leave the account nothing to rent.

 @param spot - vCPUs that may run as spot

 @param onDemand - vCPUs that may run on demand

 @returns whether both are zero

 @example
 ```ts
 allowsNothing({ onDemand: 0, spot: 0 }); // true
 ```
 */
export function allowsNothing({
  onDemand,
  spot,
}: AwsLimits,): boolean {
  return (spot <= 0) && (onDemand <= 0);
}

/**
 Reads one region: its limits first, so that a region where the account may use
 nothing is asked nothing more, and so that spot prices are asked only for the
 types the spot limit allows.

 @param now - moment of this listing

 @param region - region asked

 @param requestable - types a request may get, read once for every region

 @returns what the region answered
 */
async function readRegion({
  now,
  region,
  requestable,
}: {
  readonly now: Date;
  readonly region: string;
  readonly requestable: Promise<readonly AwsInstanceType[]>;
},): Promise<AwsRegionRead> {
  /**
   What the account may run here.
   */
  const limits = await readLimits(region,);
  if (allowsNothing(limits,)) {
    return {
      limits,
      region,
      spotPrices: new Map(),
      types: [],
    };
  }
  /**
   Types a request may get.
   */
  const types = await requestable;
  /**
   Those of them that may run as spot here.
   */
  const spotAskable = types.filter(function withinSpotLimit(type,) {
    return type.usageClasses
      .includes('spot',)
      && (type.vcpus <= limits.spot);
  },)
    .map(function nameOf(type,) {
      return type.name;
    },);
  /**
   What they cost here.
   */
  const [
    spotPrices,
    onDemandPrices,
  ] = await Promise.all([
    (spotAskable.length > 0)
      ? readSpotPrices({
        instanceTypes: spotAskable,
        now,
        region,
      },)
      : new Map<string, never>(),
    (limits.onDemand > 0)
      ? readOnDemandPrices({
        now,
        region,
      },)
      : undefined,
  ],);
  /**
   Names of the types this region is known to offer: those it names a price for.
   */
  const offered = new Set([
    ...spotPrices.keys(),
    ...(onDemandPrices?.entries ?? []).map(function nameOf(price,) {
      return price.instanceType;
    },),
  ],);
  return {
    limits,
    ...((onDemandPrices === undefined) ? {} : { onDemandPrices, }),
    region,
    spotPrices,
    types: types.filter(function isOffered(type,) {
      return offered.has(type.name,);
    },),
  };
}

/**
 Reads every region at once. A region Amazon refuses is named and left out; a
 sign-in that is missing or ended stops the listing.

 @param now - moment of this listing

 @param regions - regions asked

 @param requestable - types a request may get

 @returns what answered, and a line for each region left out

 @throws the first refusal when no region answered, and any failure that is not
 one call's

 @example
 ```ts
 const { reads, leftOut } = await readEveryRegion({ now: new Date(), regions, requestable });
 ```
 */
export async function readEveryRegion({
  now,
  regions,
  requestable,
}: {
  readonly now: Date;
  readonly regions: readonly string[];
  readonly requestable: Promise<readonly AwsInstanceType[]>;
},): Promise<{
  readonly reads: readonly AwsRegionRead[];
  readonly leftOut: readonly string[];
}> {
  /**
   How each region's reading ended.
   */
  const settled = await Promise.allSettled(regions.map(function oneRegion(region,) {
    return readRegion({
      now,
      region,
      requestable,
    },);
  },),);
  /**
   Regions that answered.
   */
  const reads: AwsRegionRead[] = [];
  /**
   One line for each region Amazon refused.
   */
  const leftOut: string[] = [];
  /**
   The first refusal, thrown when nothing answered.
   */
  const refusals: AwsCallError[] = [];
  for (const [
    index,
    outcome,
  ] of settled.entries()) {
    if (outcome.status === 'fulfilled') {
      reads.push(outcome.value,);
      continue;
    }
    /**
     Why this region's reading failed.
     */
    const reason: unknown = outcome.reason;
    if (!(reason instanceof AwsCallError))
      throw reason;
    refusals.push(reason,);
    leftOut.push(`left out ${regions[index] ?? 'a region'}: ${reason.message}`,);
  }
  /**
   The first refusal, when there was one.
   */
  const [first,] = refusals;
  if ((reads.length === 0) && (first !== undefined))
    throw first;
  return {
    leftOut,
    reads,
  };
}

/**
 The types a request may get, from the instance types there are.

 @param architecture - the image's processor

 @param named - instance type named outright, or empty text

 @param now - moment of this listing

 @returns the types

 @example
 ```ts
 const types = await readRequestableTypes({ architecture: 'X86_64', named: '', now: new Date() });
 ```
 */
export async function readRequestableTypes({
  architecture,
  named,
  now,
}: {
  readonly architecture: 'ARM64' | 'X86_64';
  readonly named: string;
  readonly now: Date;
},): Promise<readonly AwsInstanceType[]> {
  return requestableTypes({
    architecture,
    named,
    types: await readInstanceTypes(now,),
  },);
}

//endregion Reading
