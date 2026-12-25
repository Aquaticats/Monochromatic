/**
 Controls for the order offers are tried in: a container is preferred while it
 costs no more than the machine it replaces, and a dearer one is never taken
 before that machine.

 The companies, sizes and prices are invented; no provider is asked anything.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  offersWorthTheirPrice,
  type OfferWithAPrice,
} from '../../dist/final/node/index.mjs';

/**
 An invented offer that a case can recognise.
 */
type NamedOffer = OfferWithAPrice & { readonly name: string; };

/**
 Builds one offer of a company that counts containers and machines together.

 @param offer - what the case cares about

 @returns the whole offer

 @example
 ```ts
 offerOf({ kind: 'container', name: 'box', priceUsdPerHour: 1 });
 ```
 */
function offerOf(offer: Pick<NamedOffer, 'kind' | 'name' | 'priceUsdPerHour'> & {
  readonly company?: string;
  readonly memoryGiB?: number;
  readonly oneLimitForContainersAndMachines?: boolean;
},): NamedOffer {
  return {
    company: 'One Limit',
    memoryGiB: 8,
    oneLimitForContainersAndMachines: true,
    vcpus: 4,
    ...offer,
  };
}

/**
 Names of offers, in their order.

 @param offers - offers to name

 @returns the names

 @example
 ```ts
 namesOf([offerOf({ kind: 'container', name: 'box' })]); // ['box']
 ```
 */
function namesOf(offers: readonly NamedOffer[],): readonly string[] {
  return offers.map(function nameOf({ name, },) {
    return name;
  },);
}

await describe({
  name: offersWorthTheirPrice.name,
  children: [
    it({
      name: 'tries a container before the machine of the same company that costs the same, and before a cheaper machine of another',
      fn: async () => {
        const { offers, preferredContainers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'virtual-machine', name: 'machine', priceUsdPerHour: 2, },),
            offerOf({ company: 'Other', kind: 'virtual-machine', name: 'cheaper elsewhere', priceUsdPerHour: 1, },),
            offerOf({ kind: 'container', name: 'container', priceUsdPerHour: 2, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['container', 'cheaper elsewhere', 'machine',],);
        expect(namesOf(preferredContainers,),).toEqual(['container',],);
      },
    },),
    it({
      name: 'never offers a dearer container of a company with one limit, and names the machine that costs less',
      fn: async () => {
        const { leftOut, offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'container', name: 'dear container', priceUsdPerHour: 3, },),
            offerOf({ kind: 'virtual-machine', name: 'machine', priceUsdPerHour: 2, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['machine',],);
        expect(leftOut.map(function pair({ cheaperMachine, offer, },) {
          return [offer.name, cheaperMachine.name,];
        },),).toEqual([['dear container', 'machine',],],);
      },
    },),
    it({
      name: 'keeps a dearer container of a company with separate limits, behind every cheaper machine',
      fn: async () => {
        const { leftOut, offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ company: 'Two Limits', kind: 'container', name: 'dear container', oneLimitForContainersAndMachines: false, priceUsdPerHour: 3, },),
            offerOf({ company: 'Two Limits', kind: 'virtual-machine', name: 'machine', oneLimitForContainersAndMachines: false, priceUsdPerHour: 2, },),
            offerOf({ company: 'Two Limits', kind: 'virtual-machine', name: 'dearest machine', oneLimitForContainersAndMachines: false, priceUsdPerHour: 4, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['machine', 'dear container', 'dearest machine',],);
        expect(leftOut,).toEqual([],);
      },
    },),
    it({
      name: 'does not measure a container against a machine that is too small to take its place',
      fn: async () => {
        const { leftOut, offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'container', name: 'large container', memoryGiB: 32, priceUsdPerHour: 3, },),
            offerOf({ kind: 'virtual-machine', name: 'small machine', priceUsdPerHour: 1, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['large container', 'small machine',],);
        expect(leftOut,).toEqual([],);
      },
    },),
    it({
      name: 'measures a container of a company without machines against the cheapest machine of any',
      fn: async () => {
        const { offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ company: 'No Machines', kind: 'container', name: 'dear container', priceUsdPerHour: 3, },),
            offerOf({ kind: 'virtual-machine', name: 'machine', priceUsdPerHour: 2, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['machine', 'dear container',],);
      },
    },),
    it({
      name: 'prefers a container over a cheaper machine elsewhere when its own company asks as much for a machine that cannot run the job',
      fn: async () => {
        const own = offerOf({ kind: 'virtual-machine', name: 'cannot boot the image', priceUsdPerHour: 2, },);
        const { leftOut, offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'container', name: 'container', priceUsdPerHour: 2, },),
            offerOf({ kind: 'container', name: 'dear container', priceUsdPerHour: 3, },),
            offerOf({ company: 'Other', kind: 'virtual-machine', name: 'cheaper elsewhere', priceUsdPerHour: 1, },),
          ],
          pricedOnly: [own,],
        },);
        expect(namesOf(offers,),).toEqual(['container', 'cheaper elsewhere', 'dear container',],);
        expect(leftOut,).toEqual([],);
      },
    },),
    it({
      name: 'puts offers without a price last, in the order they were handed in',
      fn: async () => {
        const { offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'container', name: 'unpriced container', },),
            offerOf({ kind: 'virtual-machine', name: 'unpriced machine', },),
            offerOf({ company: 'Other', kind: 'virtual-machine', name: 'priced machine', priceUsdPerHour: 9, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['priced machine', 'unpriced container', 'unpriced machine',],);
      },
    },),
    it({
      name: 'orders machines cheapest first and keeps the given order where two cost the same',
      fn: async () => {
        const { offers, } = offersWorthTheirPrice({
          offers: [
            offerOf({ kind: 'virtual-machine', name: 'second', priceUsdPerHour: 2, },),
            offerOf({ company: 'Other', kind: 'virtual-machine', name: 'also second', priceUsdPerHour: 2, },),
            offerOf({ kind: 'virtual-machine', name: 'first', priceUsdPerHour: 1, },),
          ],
        },);
        expect(namesOf(offers,),).toEqual(['first', 'second', 'also second',],);
      },
    },),
  ],
},);
