/**
 Which server types a size request may use, and the refusal that names the ones
 nearest an ask when none does.

 A candidate is a type that is not deprecated, is offered in one of the requested
 locations, is sold with shared virtual CPUs, and has at least the asked cores and
 memory. This is the one rule a create and a listing both read, so the size a
 create takes is the first candidate and no listing can mark another.

 @module
 */

import {
  describeSizeRequest,
  NEAREST_SIZES_NAMED,
  NoSizeFitsError,
  overrideWords,
  SERVER_TYPE_FLAG,
  type NearestSize,
  type SizeRequest,
} from '../size-request.ts';
import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import { SERVER_TYPE_ENV, } from './config.ts';
import type { HetznerServerType, } from './types.ts';
import {
  describeServerType,
  describeTypeHour,
  orderServerTypes,
} from './server-type-words.ts';

//region Names

/**
 How a caller names a server type outright, on the command line and in the
 environment.
 */
export const HETZNER_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: SERVER_TYPE_ENV,
  flag: SERVER_TYPE_FLAG,
},);

/**
 How a person names the size a clone makes, which is the environment variable
 alone: a clone takes no server type on the command line.
 */
export const HETZNER_CLONE_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: SERVER_TYPE_ENV,
},);

/**
 The `cpu_type` a general-purpose plan carries: virtual CPUs shared with other
 machines. A plan sold with dedicated cores is a different product, so mvm never
 picks one without being told its name.
 */
const SHARED_CPU_TYPE = 'shared';

/**
 One region of prices: the types that are current and offered in the requested
 locations, and those of them sold with shared virtual CPUs.
 
 @example
 ```ts
 const usable: UsableTypes = { current, shared };
 ```
 */
type UsableTypes = {
  /**
   Current types the requested locations offer, before the CPU kind is consulted.
   */
  readonly current: readonly HetznerServerType[];
  /**
   Of those, the ones sold with shared virtual CPUs.
   */
  readonly shared: readonly HetznerServerType[];
};

//endregion Names

//region What the location and CPU-kind rules allow

/**
 Whether a server type is current (not deprecated). Hetzner sends `null` for
 current types and an object for deprecated ones.
 
 @param type - server type to inspect
 
 @returns whether the type is not deprecated
 
@example
 ```ts
 isCurrent({ name: 'cx23', architecture: 'x86', deprecation: null, prices: [] }); // true
 ```
 */
export function isCurrent(type: HetznerServerType,): boolean {
  /**
   Deprecation marker, typed `unknown` so the null/undefined check is legal.
   */
  const dep = type.deprecation;
  return (dep === undefined) || (dep === null);
}

/**
 Whether a server type is offered in at least one of the requested locations.
 
 @param locations - location codes to consider
 
 @param type - server type whose prices are scanned
 
 @returns whether any requested location appears among its prices
 
@example
 ```ts
 offeredIn({ locations: ['fsn1'], type }); // true
 ```
 */
function offeredIn({
  locations,
  type,
}: {
  readonly locations: readonly string[];
  readonly type: HetznerServerType;
},): boolean {
  return type.prices
    .some(function pricedIn(price,) {
      return locations.includes(price.location,);
    },);
}

/**
 Splits a server type list by the location and CPU-kind rules, so the choice, the
 listing and the refusal all read them from one place.
 
 @param locations - location codes the type must be offered in
 
 @param types - server types to split
 
 @returns the current offered types, and the shared-CPU ones among them
 
@example
 ```ts
 usableTypes({ locations: ['fsn1'], types }); // { current: [...], shared: [...] }
 ```
 */
function usableTypes({
  locations,
  types,
}: {
  readonly locations: readonly string[];
  readonly types: readonly HetznerServerType[];
},): UsableTypes {
  /**
   Current types the requested locations offer, before the CPU kind is consulted.
   */
  const current = types.filter(function usable(type,) {
    return isCurrent(type,) && offeredIn({
      locations,
      type,
    },);
  },);
  return {
    current,
    shared: current.filter(function sharedCpu(type,) {
      return type.cpu_type === SHARED_CPU_TYPE;
    },),
  };
}

//endregion What the location and CPU-kind rules allow

//region The sizes that fit and the refusal when none does

/**
 One type's distance from the ask, so the nearest can be ordered without losing
 which type each distance belongs to.
 */
type SizedDistance = {
  /**
   How far the type stands off the ask in cores.
   */
  readonly coresOff: number;
  /**
   How far it stands off in memory.
   */
  readonly memoryOff: number;
  /**
   Which way its numbers stand off the ask, in the words a refusal reads out.
   */
  readonly offBy: string;
  /**
   The type itself.
   */
  readonly type: HetznerServerType;
};

/**
 Reads one sized type's distance from the ask in cores.

 @param distance - sized type to read

 @returns how far its cores stand from the ask
 */
function distanceCoresOff(distance: SizedDistance,): number {
  return distance.coresOff;
}

/**
 Reads one sized type's distance from the ask in memory.

 @param distance - sized type to read

 @returns how far its memory stands from the ask
 */
function distanceMemoryOff(distance: SizedDistance,): number {
  return distance.memoryOff;
}

/**
 The server types that meet a size request, in the order a create tries them,
 which is the smallest first.
 
 A candidate is a type that is not deprecated, is offered in one of the requested
 locations, is sold with shared virtual CPUs, and has at least the asked cores and
 memory. The smallest such candidate comes first, by cores, then memory, then
 disk, then name.

 This is the one rule a create and a listing both read, so the size a create takes
 is the first of these and no listing can mark another.
 
 @param locations - location codes the type must be offered in
 
 @param request - the floors the caller set
 
 @param types - server types to choose from, already read from Hetzner
 
 @returns the fitting types, smallest first; empty when none fits
 
@example
 ```ts
 typesThatFit({ locations: ['fsn1'], request: { vcpus: 2 }, types });
 ```
 */
export function typesThatFit({
  locations,
  request,
  types,
}: {
  readonly locations: readonly string[];
  readonly request: SizeRequest;
  readonly types: readonly HetznerServerType[];
},): readonly HetznerServerType[] {
  /**
   The types the location and CPU-kind rules allow.
   */
  const { shared, } = usableTypes({
    locations,
    types,
  },);
  return orderServerTypes({
    types: shared.filter(function meetsFloors(type,) {
      return ((request.vcpus === undefined) || (type.cores >= request.vcpus))
        && ((request.memoryGiB === undefined) || (type.memory >= request.memoryGiB));
    },),
  },);
}

/**
 Builds the refusal for a location list with no type mvm may use for what was
 asked, naming the largest type the locations could have offered and the types
 closest to the ask with which way each is off.
 
 @param asked - what the caller asked, described back, which is the caller's own
 floors or the default's, or built from `request` when omitted
 
 @param currency - currency the account's prices are quoted in, `''` when unread
 
 @param current - current types the requested locations offer, before the CPU-kind rule
 
 @param locations - location codes the search ran in
 
 @param request - the floors the caller set
 
 @param shared - the shared-CPU types among `current`
 
 @param overrideOptions - how the calling command can name a type outright, which
 the refusal spells out
 
 @returns the refusal to throw
 
@example
 ```ts
 throw noTypeFits({ currency, current, locations: ['fsn1'], request, shared });
 ```
 */
function noTypeFits({
  asked,
  currency,
  current,
  locations,
  overrideOptions,
  request,
  shared,
}: {
  readonly asked?: string;
  readonly currency: string;
  readonly current: readonly HetznerServerType[];
  readonly locations: readonly string[];
  readonly overrideOptions: string;
  readonly request: SizeRequest;
  readonly shared: readonly HetznerServerType[];
},): NoSizeFitsError {
  /**
   Largest type the locations could have offered, which a refusal names.
   */
  const largest = orderServerTypes({ types: shared, },)
    .at(-1,);
  /**
   Where each shared type stands in the size order, which breaks a tie on how
   close two of them are.
   */
  const rankOf = new Map<string, number>(orderServerTypes({ types: shared, },)
    .map(function rank(
      type,
      index,
    ) {
      return [
        type.name,
        index,
      ] as const;
    },),);
  /**
   The types closest to the ask, virtual CPUs first and then memory, each in
   either direction.
   */
  const nearest = shared
    .map(function withDistance(type,): SizedDistance {
      return {
        type,
        offBy: describeOffBy({
          request,
          type,
        },),
        /**
         How far the type stands off the ask in cores.
         */
        coresOff: Math.abs(type.cores - (request.vcpus ?? type.cores)),
        /**
         How far it stands off in memory.
         */
        memoryOff: Math.abs(type.memory - (request.memoryGiB ?? type.memory)),
      };
    },)
    .toSorted(compareBy<SizedDistance>({
      keys: [
        {
          select: distanceCoresOff,
        },
        {
          select: distanceMemoryOff,
        },
        {
          select: function rankOfType(distance: SizedDistance,): number {
            return rankOf.get(distance.type
              .name,) ?? 0;
          },
        },
      ],
      label: 'nearestFirst',
    },),)
    .slice(
    0,
    NEAREST_SIZES_NAMED,
    )
    .map(function asNearest(entry,): NearestSize {
      return {
        described: describeServerType(entry.type,),
        offBy: entry.offBy,
        price: describeTypeHour({
          currency,
          locations,
          type: entry.type,
        },),
      };
    },);
  return new NoSizeFitsError({
    asked: asked ?? describeSizeRequest({ request, },),
    largest: (largest === undefined) ? '' : describeServerType(largest,),
    leftOut: current.length - shared.length,
    nearest,
    overrideOptions,
    place: `in ${locations.join(', ',)} on Hetzner`,
  },);
}

/**
 The refusal for a list of server types with none mvm may use for what was asked,
 built from the same rules the choice reads.
 
 @param asked - what the caller asked, described back, which is the caller's own
 floors or the default's, or built from `request` when omitted
 
 @param currency - currency the account's prices are quoted in, `''` when unread
 
 @param locations - location codes the search ran in
 
 @param overrideOptions - how the calling command can name a type outright, which
 the refusal spells out; a command that parses no such option names only the
 environment variable
 
 @param request - the floors the caller set
 
 @param types - every server type the account offers
 
 @returns the refusal to throw
 
@example
 ```ts
 throw refusalFor({ currency: 'EUR', locations: ['fsn1'], request, types });
 ```
 */
export function refusalFor({
  asked,
  currency,
  locations,
  overrideOptions = HETZNER_OVERRIDE_OPTIONS,
  request,
  types,
}: {
  readonly asked?: string;
  readonly currency: string;
  readonly locations: readonly string[];
  readonly overrideOptions?: string;
  readonly request: SizeRequest;
  readonly types: readonly HetznerServerType[];
},): NoSizeFitsError {
  /**
   The types the location and CPU-kind rules allow, of which none met the floors.
   */
  const {
    current,
    shared,
  } = usableTypes({
    locations,
    types,
  },);
  return noTypeFits({
    currency,
    current,
    locations,
    overrideOptions,
    request,
    shared,
    ...((asked === undefined) ? {} : { asked, }),
  },);
}

/**
 Which way one type's numbers stand off the ask, in the words a refusal reads
 out, one clause per number the caller asked for.
 
 @param request - the floors the caller set
 
 @param type - the type being compared
 
 @returns the clauses joined with `and`, or `''` when nothing was asked
 
@example
 ```ts
 describeOffBy({ request: { vcpus: 8 }, type }); // '4 fewer cores than asked'
 ```
 */
function describeOffBy({
  request,
  type,
}: {
  readonly request: SizeRequest;
  readonly type: HetznerServerType;
},): string {
  /**
   One clause per number asked, in the order a person reads them.
   */
  const clauses: string[] = [];
  if (request.vcpus !== undefined) {
    /**
     How many cores the type carries above the ask, negative below it.
     */
    const over = type.cores - request.vcpus;
    clauses.push((over === 0)
      ? `exactly the ${String(request.vcpus,)} cores asked`
      : `${String(Math.abs(over,),)} ${(over > 0) ? 'more' : 'fewer'} cores than asked`);
  }
  if (request.memoryGiB !== undefined) {
    /**
     How much memory the type carries above the ask, negative below it.
     */
    const over = type.memory - request.memoryGiB;
    clauses.push((over === 0)
      ? `exactly the ${String(request.memoryGiB,)} GB of memory asked`
      : `${String(Math.abs(over,),)} GB ${(over > 0) ? 'more' : 'less'} memory than asked`);
  }
  return clauses.join(' and ',);
}

//endregion The sizes that fit and the refusal when none does
