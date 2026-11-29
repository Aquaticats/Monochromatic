/**
 Resolves the server type a create makes its machine from.
 
 Server-type slugs are deprecated over time (cx22 -> cx23, ...), so rather
 than hardcode a default, pick the cheapest non-deprecated type offered in the
 target locations at call time. Any architecture is eligible; callers that
 boot from an architecture-specific image (a clone snapshot) constrain it.
 
 When a create asks for a number of virtual CPUs or an amount of memory, a
 different walk runs over the same records: a type is a candidate only when it is
 not deprecated, offered in one of the requested locations, sold with shared
 virtual CPUs, and has at least the asked cores and memory; the smallest candidate
 wins. A refused request names what was asked, the largest type the locations
 had, and the option that names a type outright.
 
 Every field this file reads is one Hetzner documents on its server type object.
 No call to Hetzner's API is made by the tests of this file; they replace the
 HTTP layer with stand-ins.
 
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  describeFloors,
  describeSizeRequest,
  floorsInEffect,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import { listServerTypes, } from './api-resources.ts';
import {
  isCurrent,
  refusalFor,
  typesThatFit,
} from './server-type-fit.ts';
import {
  hourlyPriceOfType,
  NOT_OFFERED,
  priceCurrency,
} from './server-type-price.ts';
import type { HetznerServerType, } from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Names

/**
 Observational server candidate paired with cheapest offered price.
 */
type PricedServerCandidate = {
  readonly name: string;
  readonly price: number;
};

//endregion Names

//region Resolution

/**
 Resolves the cheapest non-deprecated server type offered in the given
 locations, optionally constrained to one CPU architecture, and answers with the
 record so a caller can say what it holds.
 
 @param architecture - required CPU architecture (e.g. `arm`), or any when omitted
 
 @param locations - location codes the type must be offered in
 
 @param request - floors the type must meet, or omitted to price every type
 
 @param types - server types to choose from, read from Hetzner when omitted
 
 @returns the cheapest matching server type
 
 @throws Error when no non-deprecated type matches in the given locations
 
 @example
 ```ts
 const type = await cheapestType({ locations: ['fsn1', 'nbg1', 'hel1'] });
 type.name; // 'cx23'
 ```
 */
export async function cheapestType(
  {
    architecture,
    locations,
    request,
    types,
  }: {
    readonly architecture?: string;
    readonly locations: readonly string[];
    readonly request?: SizeRequest;
    readonly types?: readonly HetznerServerType[];
  },
): Promise<HetznerServerType> {
  /**
   Types to choose from, read from Hetzner only when the caller did not hand a list.
   */
  const all = types ?? (await listServerTypes());
  /**
   Non-deprecated, architecture-matching types that meet the floors, paired with
   their cheapest in-location price, keeping only those offered in a requested
   location.
   */
  const priced = all
    .filter(function current(type,) {
      return isCurrent(type,);
    },)
    .filter(function archMatches(type,) {
      return (architecture === undefined) || (type.architecture === architecture);
    },)
    .filter(function meetsFloors(type,) {
      return ((request?.vcpus === undefined) || (type.cores >= request.vcpus))
        && ((request?.memoryGiB === undefined) || (type.memory >= request.memoryGiB));
    },)
    .map(function withPrice(type,): PricedServerCandidate {
      return {
        name: type.name,
        price: hourlyPriceOfType({
          locations,
          type,
        },),
      };
    },)
    .filter(function offered(candidate,) {
      return candidate.price < NOT_OFFERED;
    },);
  /**
   Head and tail of the candidate list; head seeds the cheapest-wins reduce.
   */
  const [first, ...others] = priced;
  if (first === undefined) {
    throw new Error(
      `no non-deprecated Hetzner server type${
        architecture === undefined ? '' : ` (${architecture})`
      } offered in: ${locations.join(', ',)}${
        (request === undefined) ? '' : ` that also meets ${
          describeSizeRequest({ request, },)
        }`
      }`,
    );
  }
  /**
   The cheapest candidate's name, which is the one this walk keeps.
   */
  const cheapest = others.reduce(
    function pickCheaper(
      best,
      candidate,
    ) {
      return (candidate.price < best.price) ? candidate : best;
    },
    first,
  );
  /**
   The record of that type, so a caller can say what it holds.
   */
  const record = all.find(function named(type,) {
    return type.name === cheapest.name;
  },);
  if (record === undefined) {
    throw new Error(
      `the server type ${cheapest.name} was priced but is not in the list it was read from, which this build does not expect`,
    );
  }
  return record;
}

/**
 Resolves the cheapest non-deprecated server type offered in the given
 locations that meets the floors in effect, optionally constrained to one CPU
 architecture.
 
 A clone takes no numbers of its own and picks a type rather than keeping the
 source's, so it reads the default floors here.
 
 @param architecture - required CPU architecture (e.g. `arm`), or any when omitted
 
 @param locations - location codes the type must be offered in
 
 @param request - the floors the type must meet, or omitted to price every type
 
 @returns cheapest matching server type slug
 
 @throws Error when no non-deprecated type matches in the given locations
 
 @example
 ```ts
 await resolveCheapestServerType({ locations: ['fsn1', 'nbg1', 'hel1'], request: { memoryGiB: 8, vcpus: 4 } }); // 'cx33'
 ```
 */
export async function resolveCheapestServerType(
  {
    architecture,
    locations,
    request,
  }: {
    readonly architecture?: string;
    readonly locations: readonly string[];
    readonly request?: SizeRequest;
  },
): Promise<string> {
  return (await cheapestType({
    locations,
    ...((architecture === undefined) ? {} : { architecture, }),
    ...((request === undefined) ? {} : { request, }),
  },)).name;
}

//endregion Resolution

//region Sizes a request may use

/**
 Resolves the smallest server type that meets a size request.
 
 A candidate is a type that is not deprecated, is offered in one of the requested
 locations, is sold with shared virtual CPUs, and has at least the asked cores and
 memory. The smallest such candidate wins, by cores, then memory, then disk, then
 name, which is the first of {@link typesThatFit}.
 
 @param asked - what the caller asked, described back, or built from `request` when omitted
 
 @param locations - location codes the type must be offered in
 
 @param request - the floors in effect, which are the caller's own or the default's
 
 @param overrideOptions - how the calling command can name a type outright, which
 a refusal spells out
 
 @param types - server types to choose from, read from Hetzner when omitted
 
 @returns the chosen server type
 
 @throws {@link NoSizeFitsError} when no type the locations offer meets the request
 
 @example
 ```ts
 const chosen = await resolveServerType({ locations: ['fsn1'], request: { vcpus: 2, memoryGiB: 4 } });
 chosen.name; // 'cx23'
 ```
 */
export async function resolveServerType({
  asked,
  locations,
  overrideOptions,
  request,
  types,
}: {
  readonly asked?: string;
  readonly locations: readonly string[];
  readonly overrideOptions?: string;
  readonly request: SizeRequest;
  readonly types?: readonly HetznerServerType[];
},): Promise<HetznerServerType> {
  /**
   Types to choose from, read from Hetzner only when the caller did not hand a list.
   */
  const all = types ?? (await listServerTypes());
  /**
   The smallest type that meets both floors, in the order a create tries them.
   */
  const [smallest,] = typesThatFit({
    locations,
    request,
    types: all,
  },);
  if (smallest !== undefined) {
    return smallest;
  }
  /**
   The account's currency, which a refused create pays nothing for reading and
   which lets the refusal price the sizes it names.
   */
  const currency = await priceCurrency({ rl: tagged({
    tag: resolveServerType.name,
    l,
  },), },);
  throw refusalFor({
    currency,
    locations,
    request,
    types: all,
    ...((asked === undefined) ? {} : { asked, }),
    ...((overrideOptions === undefined) ? {} : { overrideOptions, }),
  },);
}

//endregion Sizes a request may use

//region Choosing the type a create provisions

/**
 Server type a create provisions, with the record the walk chose when it chose
 one and the floors it read.
 */
export type ChosenServerType = {
  /**
   The floors the walk read: the caller's own, or the default's when the caller
   wrote neither number.
   */
  readonly floors: SizeFloors;
  /**
   The record of the type to provision, when the walk read one from the list, or
   {@link NOT_SIZED} when a person named the type outright.
   */
  readonly record: HetznerServerType | typeof NOT_SIZED;
  /**
   Type slug to provision.
   */
  readonly serverTypeName: string;
};

/**
 Answer for a create that did not run the size walk, so absence travels as a
 distinct value rather than a nullish union.
 */
export const NOT_SIZED: unique symbol = Symbol(
  'tells a caller the plan was named outright, so no floor walk ran',
);

/**
 Chooses the server type a create provisions, from the two ways a caller may have
 sized the machine: a type named outright, or the smallest type that meets the
 floors in effect, which are the default's when the caller wrote neither number.
 
 @param explicitType - the type named by `--server-type` or its environment variable, `''` for none
 
 @param locations - location codes the type must be offered in
 
 @param overrideOptions - how the calling command can name a type outright, which
 a refusal spells out
 
 @param request - the floors the caller wrote, possibly neither
 
 @returns the slug to provision, the record when the size walk chose one, and the floors it read
 
 @throws {@link NoSizeFitsError} when no type the locations offer meets the floors
 
 @example
 ```ts
 const chosen = await chooseServerTypeName({ explicitType: '', locations: ['fsn1'], request: { vcpus: 2 } });
 ```
 */
export async function chooseServerTypeName({
  explicitType,
  locations,
  overrideOptions,
  request,
}: {
  readonly explicitType: string;
  readonly locations: readonly string[];
  readonly overrideOptions?: string;
  readonly request: SizeRequest;
},): Promise<ChosenServerType> {
  /**
   The floors in effect: the caller's own, or the two the default sets because the
   caller wrote neither number.
   */
  const floors = floorsInEffect({
    named: explicitType !== '',
    request,
  },);
  if (explicitType !== '') {
    return {
      floors,
      record: NOT_SIZED,
      serverTypeName: explicitType,
    };
  }
  /**
   Smallest type that meets the floors and is offered in a requested location.
   */
  const sized = await resolveServerType({
    asked: describeFloors(floors,),
    locations,
    request: floors.request,
    ...((overrideOptions === undefined) ? {} : { overrideOptions, }),
  },);
  return {
    floors,
    record: sized,
    serverTypeName: sized.name,
  };
}

//endregion Choosing the type a create provisions
