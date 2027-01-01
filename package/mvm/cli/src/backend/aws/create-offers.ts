/**
 The offers one create may take, read from Amazon as `sizes` reads them and
 ordered as it lists them, and the fleet requests they are asked for in.

 @module
 */

import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  byHourlyPrice,
  meetsFloors,
} from '../offer-order.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  describeFloors,
  diskGiBArgument,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
} from '../size-request.ts';
import { AWS_INSTANCE_TYPE_ENV, } from './config.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { typeOffersKvm, } from './instance-type-kinds.ts';
import {
  AwsCreateFailureError,
  type AwsRefusalKind,
} from './refusal-kinds.ts';
import {
  offerNames,
  offersWithinLimits,
  type AwsMarket,
  type AwsOffer,
  type AwsRegionRead,
} from './sizes-candidates.ts';
import { limitsClause, } from './sizes-lines.ts';
import {
  readEveryRegion,
  readRequestableTypes,
  regionsToSearch,
} from './sizes-region-reads.ts';

/**
 Most instance types one fleet request names, the cheapest of its turn. Amazon
 picks among them by what it has, so a few suffice, and a short request keeps
 each refusal readable.
 */
export const TYPES_PER_REQUEST = 10;

/**
 Hourly price an offer is ordered by, a missing one last.

 @param offer - offer

 @returns its price, or `NO_PRICE_RATE`
 */
function hourlyPrice(offer: AwsOffer,): number | typeof NO_PRICE_RATE {
  return offer.usdPerHour ?? NO_PRICE_RATE;
}

//region Reading

/**
 What a create's offers were read from and what came of it.
 */
export type AwsCreateOffers = {
  /**
   Offers that meet the floors and the limits, cheapest first.
   */
  readonly offers: readonly AwsOffer[];
  readonly reads: readonly AwsRegionRead[];
};

/**
 Reads every offer a create may take.

 @param image - image the machine boots, which decides the processor

 @param location - regions to search, or omitted for every enabled one

 @param lostPlace - zone or region of the machine last taken away, to try last

 @param memoryGiB - least memory, or omitted

 @param overrideFlag - option the calling command parses to name a type, or omitted

 @param serverType - instance type named outright, or omitted

 @param vcpus - fewest virtual CPUs, or omitted

 @returns the offers, cheapest first, and what the regions answered

 @throws {@link AwsCreateFailureError} when no offer meets the floors within the
 account's limits

 @throws {@link AwsCallError} when no region answered

 @example
 ```ts
 const { offers } = await readAwsCreateOffers({ location: 'us-east-1', vcpus: 4 });
 ```
 */
export async function readAwsCreateOffers({
  awsMarket,
  diskGiB,
  image,
  location,
  lostPlace,
  memoryGiB,
  needs,
  overrideFlag,
  serverType,
  vcpus,
}: {
  readonly awsMarket?: AwsMarket;
  readonly diskGiB?: number;
  readonly image?: string;
  readonly location?: string;
  readonly lostPlace?: string;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly vcpus?: number;
},): Promise<AwsCreateOffers> {
  /**
   Floors the caller wrote.
   */
  const request = sizeRequest({
    diskGiB: diskGiBArgument(diskGiB,),
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Instance type a person named, or empty text.
   */
  const named = (serverType ?? process.env[AWS_INSTANCE_TYPE_ENV]
    ?? '')
    .trim();
  refuseSizeAndOverride({
    override: named,
    overrideOptions: overrideWords({
      environmentVariable: AWS_INSTANCE_TYPE_ENV,
      ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
    },),
    request,
  },);
  /**
   Floors in effect; a named type has none.
   */
  const floors = floorsInEffect({
    named: named !== '',
    request,
  },);
  /**
   Moment of this read.
   */
  const now = new Date();
  /**
   Regions searched.
   */
  const regions = await regionsToSearch(location,);
  /**
   What the regions answered, and a line for each Amazon refused.
   */
  const {
    reads,
    leftOut,
  } = await readEveryRegion({
    now,
    regions,
    requestable: readRequestableTypes({
      architecture: imageArchitectureOf(image,),
      named,
      now,
    },),
  },);
  /**
   Offers that meet the floors, cheapest first.
   */
  const offers = reads.flatMap(function offersOf(read,) {
    return offersWithinLimits(read,);
  },)
    .filter(function meets(offer,) {
      return meetsFloors({
        request: floors.request,
        type: offer,
      },);
    },)
    .filter(function ofTheMarket(offer,) {
      return (awsMarket === undefined) || (offer.market === awsMarket);
    },)
    .toSorted(byHourlyPrice<AwsOffer>({
      namesOf: offerNames,
      priceOf: hourlyPrice,
    },),);
  /**
   Offers that can have `/dev/kvm`, when the job needs it.
   */
  const kvm = needs?.includes('kvm',) === true;
  /**
   Offers the job may take, which also have `/dev/kvm` when it needs KVM.
   */
  const fitting = kvm
    ? offers.filter(function offersKvm(offer,) {
      return typeOffersKvm(offer.name,);
    },)
    : offers;
  /**
   Fitting offers with the lost place's offers moved behind the others.
   */
  const fittingWithLostLast = offersWithLostPlaceLast({
    ...(lostPlace === undefined ? {} : { lostPlace, }),
    offers: fitting,
  },);
  if (fittingWithLostLast.length === 0) {
    throw new AwsCreateFailureError({
      kind: 'quota',
      message: `nothing at AWS can be made with ${
        (named === '') ? describeFloors(floors,) : `the instance type "${named}"`
      }${(kvm) ? ' and KVM' : ''}: ${limitsClause(reads,)}; \`mvm --backend aws sizes\` lists what fits${
        (kvm)
          ? '; nested virtualization is supported only on c8i, m8i and r8i types and their flex variants, which `--server-type` names, or use --backend gcloud, --backend libvirt or --backend auto'
          : ''
      }${
        leftOut.map(function clause(line,) {
          return `; ${line}`;
        },)
          .join('',)
      }`,
    },);
  }
  return {
    offers: fittingWithLostLast,
    reads,
  };
}

/**
 Moves the offers in a lost machine's zone or region behind every other offer,
 so the next start asks another place first.

 @param lostPlace - zone or region of the machine taken away, when known

 @param offers - offers in their order

 @returns offers with those of the lost place last

 @example
 ```ts
 const ordered = offersWithLostPlaceLast({ lostPlace: 'us-east-1a', offers });
 ```
 */
export function offersWithLostPlaceLast({
  lostPlace,
  offers,
}: {
  readonly lostPlace?: string;
  readonly offers: readonly AwsOffer[];
},): readonly AwsOffer[] {
  if ((lostPlace === undefined) || (lostPlace === ''))
    return offers;
  /**
   Place of the machine taken away.
   */
  const place = lostPlace;
  /**
   Offers outside the lost zone or region.
   */
  const elsewhere: AwsOffer[] = [];
  /**
   Offers at the lost zone or in its region.
   */
  const here: AwsOffer[] = [];
  for (const offer of offers) {
    /**
     Region and zone this offer asks in.
     */
    const {
      region,
      zone,
    } = offer;
    if ((region === place) || (zone === place)
      || (place.startsWith(region,) && (place.length === (region.length + 1)))) {
      here.push(offer,);
    }
    else {
      elsewhere.push(offer,);
    }
  }
  return [
    ...elsewhere,
    ...here,
  ];
}

//endregion Reading

//region Turns

/**
 One fleet request: instance types of one region rented one way.
 */
export type FleetTurn = {
  readonly region: string;
  readonly market: AwsMarket;
  /**
   The offers asked for, cheapest first.
   */
  readonly offers: readonly AwsOffer[];
};

/**
 Words naming the region and market of an offer.

 @param offer - offer

 @returns the words
 */
function placeOf(offer: AwsOffer,): string {
  return `${offer.region} ${offer.market}`;
}

/**
 The next fleet request over the offers still open: the cheapest offer's region
 and market, with its other types that cost no more than the cheapest offer of
 any other region or market. So the requests go up in price as the listing does,
 and Amazon still chooses among several types at once.

 @param offers - offers not yet asked for, cheapest first

 @returns the request

 @throws Error when no offer is left

 @example
 ```ts
 const turn = nextFleetTurn(offers);
 ```
 */
export function nextFleetTurn(offers: readonly AwsOffer[],): FleetTurn {
  /**
   The cheapest offer left.
   */
  const [head,] = offers;
  if (head === undefined)
    throw new Error('no offer is left to ask a fleet for',);
  /**
   Where the request goes.
   */
  const place = placeOf(head,);
  /**
   The cheapest offer of any other region or market.
   */
  const other = offers.find(function elsewhere(offer,) {
    return placeOf(offer,) !== place;
  },);
  /**
   Price no type of this request is above.
   */
  const ceiling = other?.usdPerHour ?? Number.POSITIVE_INFINITY;
  return {
    market: head.market,
    offers: offers.filter(function ofThisTurn(offer,) {
      return (placeOf(offer,) === place)
        && ((offer === head) || ((offer.usdPerHour ?? Number.POSITIVE_INFINITY) <= ceiling));
    },)
      .slice(
      0,
      TYPES_PER_REQUEST,
      ),
    region: head.region,
  };
}

//endregion Turns

/**
 The offers still open after one request got no machine: a full pool takes its
 types off, a limit takes every type of that size or more off that market of that
 region, and an outage the whole region.

 @param kinds - what the refusals say

 @param open - offers open before

 @param turn - the request

 @returns offers open after

 @example
 ```ts
 offersAfterRefusal({ kinds: ['outage'], open: offers, turn });
 ```
 */
export function offersAfterRefusal({
  kinds,
  open,
  turn,
}: {
  readonly kinds: readonly AwsRefusalKind[];
  readonly open: readonly AwsOffer[];
  readonly turn: FleetTurn;
},): readonly AwsOffer[] {
  if (kinds.includes('outage',)) {
    return open.filter(function elsewhere(offer,) {
      return offer.region !== turn.region;
    },);
  }
  /**
   Fewest processors the request asked for.
   */
  const smallest = Math.min(...turn.offers
    .map(function vcpusOf(offer,) {
      return offer.vcpus;
    },),);
  /**
   Whether the refusals name a limit and nothing full.
   */
  const limit = kinds.includes('quota',) && (!kinds.includes('capacity',));
  return open.filter(function stillOpen(offer,) {
    return (!turn.offers
      .includes(offer,))
      && (!(limit && (offer.region === turn.region)
        && (offer.market === turn.market)
        && (offer.vcpus >= smallest)));
  },);
}

/**
 Removes the launch templates a create made. One that will not go costs nothing
 and `leftovers` lists it.

 @param templates - template id of each region
 */
