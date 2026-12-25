/**
 The order in which offers of several companies are tried, and which are never
 worth their price.

 This file names no company: a provider hands in its offers, each with a kind, a
 size, a price and the company that makes it, and gets back the order.

 A job that a container can run prefers a container, because a container takes
 less of anyone's computer than a whole machine. That preference ends where the
 container costs more than the same company's machine of the same size:

 - where the company counts containers and machines against one limit, a dearer
 container is left out, because it has room only when the cheaper machine has
 it too;
 - elsewhere a dearer container waits behind every cheaper machine, because it
 can have room when no machine has.

 Owner, 2026-12-25: "Beam containers that are more expensive than equiv full VMs
 are never eligible" and "Still prefer containers generally. The idea is avoid
 wasting anyone's compute or money."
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
   Every offer worth trying: `preferredContainers` first, then the others.
   */
  readonly offers: readonly TOffer[];
  /**
   The containers that cost no more than the machine they replace.
   */
  readonly preferredContainers: readonly TOffer[];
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

//region The machine a container is measured against

/**
 Returned when no priced machine is offered that could take a container's place.
 */
const NO_MACHINE_TO_COMPARE: unique symbol = Symbol('NO_MACHINE_TO_COMPARE: no priced virtual machine is as large as this container',);

/**
 Builds the lookup of the cheapest machine that could take a container's place:
 the same company's, or any company's when that company offers none.

 Containers of one size share an answer, so many regions of one size cost one
 pass over the machines.

 @param offers - every offer, containers and machines

 @returns the lookup

 @example
 ```ts
 const machineInstead = cheapestMachineInstead(offers);
 ```
 */
function cheapestMachineInstead<const TOffer extends OfferWithAPrice,>(
  offers: readonly TOffer[],
): (container: TOffer,) => TOffer | typeof NO_MACHINE_TO_COMPARE {
  /**
   Priced machines, cheapest first.
   */
  const machines = cheapestFirst(offers.filter(function isPricedMachine(offer,) {
    return (offer.kind === 'virtual-machine') && (offer.priceUsdPerHour !== undefined);
  },),);
  /**
   Answers already found, by company and size.
   */
  const known = new Map<string, TOffer | typeof NO_MACHINE_TO_COMPARE>();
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
     Machines at least as large as the container, cheapest first.
     */
    const largeEnough = machines.filter(function fits(machine,) {
      return (machine.vcpus >= container.vcpus) && (machine.memoryGiB >= container.memoryGiB);
    },);
    /**
     Cheapest of them that the same company makes, when it makes one.
     */
    const ofTheCompany = largeEnough.find(function sameCompany(machine,) {
      return machine.company === container.company;
    },);
    /**
     The company's own machine, else the cheapest of any, else none.
     */
    const found = ofTheCompany
      ?? largeEnough[0]
      ?? NO_MACHINE_TO_COMPARE;
    known.set(
      key,
      found,
    );
    return found;
  };
}

//endregion The machine a container is measured against

//region Order

/**
 Orders offers: containers that cost no more than the machine they replace,
 cheapest first; then every other priced offer, cheapest first and a container
 before a machine of the same price; then offers without a price. Offers that
 tie keep the order they were handed in.

 @param offers - every offer of the job, in the order that breaks a tie

 @param pricedOnly - machines that cannot run this job, for instance because they
 cannot boot its image, and still show what their company asks for a machine of
 the size; they are never tried

 @returns the offers to try in order, and the containers left out

 @example
 ```ts
 const { offers: inOrder, } = offersWorthTheirPrice({ offers: [container, machine] });
 ```
 */
export function offersWorthTheirPrice<const TOffer extends OfferWithAPrice,>({
  offers,
  pricedOnly = [],
}: {
  readonly offers: readonly TOffer[];
  readonly pricedOnly?: readonly TOffer[];
},): OffersInOrder<TOffer> {
  /**
   Lookup of the machine whose price a container is measured against.
   */
  const machinePricedInsteadOf = cheapestMachineInstead([
    ...offers,
    ...pricedOnly,
  ],);
  /**
   Lookup of the machine that could really take a container's place.
   */
  const machineInsteadOf = cheapestMachineInstead(offers,);
  /**
   Containers that cost no more than the machine they replace.
   */
  const preferred: TOffer[] = [];
  /**
   Every other offer worth trying.
   */
  const others: TOffer[] = [];
  /**
   Containers never tried.
   */
  const leftOut: OfferLeftOut<TOffer>[] = [];
  for (const offer of offers) {
    if ((offer.kind === 'virtual-machine') || (offer.priceUsdPerHour === undefined)) {
      others.push(offer,);
      continue;
    }
    /**
     Machine this container is measured against.
     */
    const measure = machinePricedInsteadOf(offer,);
    if ((measure === NO_MACHINE_TO_COMPARE) || (offer.priceUsdPerHour <= (measure.priceUsdPerHour ?? 0))) {
      preferred.push(offer,);
      continue;
    }
    /**
     Machine that could take the job in its place.
     */
    const machine = machineInsteadOf(offer,);
    if (offer.oneLimitForContainersAndMachines
      && (machine !== NO_MACHINE_TO_COMPARE)
      && (machine.company === offer.company)
      && ((machine.priceUsdPerHour ?? 0) < offer.priceUsdPerHour)) {
      leftOut.push({
        cheaperMachine: machine,
        offer,
      },);
      continue;
    }
    others.push(offer,);
  }
  /**
   Preferred containers, cheapest first.
   */
  const preferredContainers = cheapestFirst(preferred,);
  return {
    leftOut,
    offers: [
      ...preferredContainers,
      ...cheapestFirst(others,),
    ],
    preferredContainers,
  };
}

//endregion Order
