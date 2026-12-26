/**
 The order in which offers of several companies are tried, and which are never
 worth their price.

 This file names no company: a provider hands in its offers, each with a kind, a
 size, a price and the company that makes it, and gets back the order.

 The cheapest offer goes first, whichever company makes it and whether it is a
 container or a whole machine. At the same price a container goes before a
 machine, because it takes less of anyone's computer.

 One kind of offer is left out: a container that costs more than a machine of the
 same company that could take its place, where the company counts containers and
 machines against one limit. It has room only when the cheaper machine has it
 too. Elsewhere a dearer container waits in the order of its price, because it
 can have room when no machine has.

 Owner, 2026-12-25: "Beam containers that are more expensive than equiv full VMs
 are never eligible", and, asked whether another company's cheaper machine may
 take a job before a container: "Cheapest first."
 (`doc/decision/a-container-never-costs-more-than-the-machine-it-replaces.md`)

 @module
 */

import type { MachineKind, } from './machine-kind.ts';

//region Types

/**
 What the order needs to know of one offer.

 @example
 ```ts
 const offer: OfferWithAPrice = { company: 'Beam', kind: 'container', memoryGiB: 8, oneLimitForContainersAndMachines: true, priceUsdPerHour: 0.036, vcpus: 4 };
 ```
 */
export type OfferWithAPrice = {
  /**
   Whether the offer makes a container or a whole machine.
   */
  readonly kind: MachineKind;
  /**
   Company that makes it, the same word on its containers and its machines.
   */
  readonly company: string;
  /**
   Whether the company counts its containers and its machines against one limit.
   */
  readonly oneLimitForContainersAndMachines: boolean;
  /**
   Virtual CPUs the offer has.
   */
  readonly vcpus: number;
  /**
   Memory the offer has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Hourly price in USD, absent when no price list could be read.
   */
  readonly priceUsdPerHour?: number;
};

/**
 A container that is never tried, with the cheaper machine that takes its place.
 */
export type OfferLeftOut<TOffer extends OfferWithAPrice,> = {
  readonly offer: TOffer;
  readonly cheaperMachine: TOffer;
};

/**
 Offers in the order they are tried, and those left out.
 */
export type OffersInOrder<TOffer extends OfferWithAPrice,> = {
  /**
   Every offer worth trying, cheapest first.
   */
  readonly offers: readonly TOffer[];
  /**
   The containers never tried.
   */
  readonly leftOut: readonly OfferLeftOut<TOffer>[];
};

//endregion Types

//region Comparing prices

/**
 Compares two offers by price, a priced one before an unpriced one and a
 container before a machine of the same price. A sort with it keeps the order of
 offers that tie.

 @param left - one offer

 @param right - other offer

 @returns negative when `left` is tried first, positive when `right` is, zero on a tie

 @example
 ```ts
 compareByPriceThenContainer({ left, right });
 ```
 */
function compareByPriceThenContainer({
  left,
  right,
}: {
  readonly left: OfferWithAPrice;
  readonly right: OfferWithAPrice;
},): number {
  if ((left.priceUsdPerHour === undefined) || (right.priceUsdPerHour === undefined))
    return Number(left.priceUsdPerHour === undefined,) - Number(right.priceUsdPerHour === undefined,);
  if (left.priceUsdPerHour !== right.priceUsdPerHour)
    return left.priceUsdPerHour - right.priceUsdPerHour;
  return Number(left.kind === 'virtual-machine',) - Number(right.kind === 'virtual-machine',);
}

/**
 Orders offers with {@link compareByPriceThenContainer}.

 @param offers - offers in the order that breaks a tie

 @returns the same offers, the first to try first

 @example
 ```ts
 const inOrder = cheapestFirst(offers);
 ```
 */
function cheapestFirst<const TOffer extends OfferWithAPrice,>(offers: readonly TOffer[],): readonly TOffer[] {
  return offers.toSorted(function byPrice(
    left,
    right,
  ) {
    return compareByPriceThenContainer({
      left,
      right,
    },);
  },);
}

//endregion Comparing prices

//region The machine that takes a container's place

/**
 Returned when the company offers no priced machine that could take a container's
 place.
 */
const NO_MACHINE_IN_ITS_PLACE: unique symbol = Symbol('NO_MACHINE_IN_ITS_PLACE: the company offers no priced virtual machine as large as this container',);

/**
 Builds the lookup of the same company's cheapest machine that is at least as
 large as a container.

 Containers of one company and size share an answer, so many regions of one size
 cost one pass over the machines.

 @param offers - every offer, containers and machines

 @returns the lookup

 @example
 ```ts
 const machineInstead = cheapestMachineOfTheCompany(offers);
 ```
 */
function cheapestMachineOfTheCompany<const TOffer extends OfferWithAPrice,>(
  offers: readonly TOffer[],
): (container: TOffer,) => TOffer | typeof NO_MACHINE_IN_ITS_PLACE {
  /**
   Priced machines, cheapest first.
   */
  const machines = cheapestFirst(offers.filter(function isPricedMachine(offer,) {
    return (offer.kind === 'virtual-machine') && (offer.priceUsdPerHour !== undefined);
  },),);
  /**
   Answers already found, by company and size.
   */
  const known = new Map<string, TOffer | typeof NO_MACHINE_IN_ITS_PLACE>();
  return function machineInsteadOf(container,) {
    /**
     Company and size this answer is kept under.
     */
    const key = `${container.company} ${String(container.vcpus,)} ${String(container.memoryGiB,)}`;
    /**
     Answer found for an earlier container of this company and size.
     */
    const earlier = known.get(key,);
    if (earlier !== undefined)
      return earlier;
    /**
     The company's cheapest machine that is large enough, else none.
     */
    const found = machines.find(function takesItsPlace(machine,) {
      return (machine.company === container.company) && (machine.vcpus >= container.vcpus)
        && (machine.memoryGiB >= container.memoryGiB);
    },) ?? NO_MACHINE_IN_ITS_PLACE;
    known.set(
      key,
      found,
    );
    return found;
  };
}

//endregion The machine that takes a container's place

//region Order

/**
 Orders offers cheapest first, a container before a machine of the same price,
 then those without a price. Offers that tie keep the order they were handed in.
 A container is left out where the same company sells a cheaper machine that could
 take its place under the same limit.

 @param offers - every offer of the job, in the order that breaks a tie

 @returns the offers to try in order, and the containers left out

 @example
 ```ts
 const { offers: inOrder, } = offersWorthTheirPrice({ offers: [container, machine] });
 ```
 */
export function offersWorthTheirPrice<const TOffer extends OfferWithAPrice,>({
  offers,
}: {
  readonly offers: readonly TOffer[];
},): OffersInOrder<TOffer> {
  /**
   Lookup of the machine that could take a container's place.
   */
  const machineInsteadOf = cheapestMachineOfTheCompany(offers,);
  /**
   Offers worth trying, in the order they were handed in.
   */
  const worthTrying: TOffer[] = [];
  /**
   Containers never tried.
   */
  const leftOut: OfferLeftOut<TOffer>[] = [];
  for (const offer of offers) {
    if ((offer.kind === 'virtual-machine') || (offer.priceUsdPerHour === undefined)
      || (!offer.oneLimitForContainersAndMachines)) {
      worthTrying.push(offer,);
      continue;
    }
    /**
     Machine that could take the job in this container's place.
     */
    const cheaperMachine = machineInsteadOf(offer,);
    if ((cheaperMachine === NO_MACHINE_IN_ITS_PLACE)
      || ((cheaperMachine.priceUsdPerHour ?? offer.priceUsdPerHour) >= offer.priceUsdPerHour)) {
      worthTrying.push(offer,);
      continue;
    }
    leftOut.push({
      cheaperMachine,
      offer,
    },);
  }
  return {
    leftOut,
    offers: cheapestFirst(worthTrying,),
  };
}

//endregion Order
