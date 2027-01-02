/**
 Controls for Google Cloud's price-ordered create plans and offers: regions are
 ordered by the rate Google Cloud's own price list gives, spot comes before
 standard where spot is cheaper, a pinned model narrows the options, and stale or
 unavailable prices reach every offer with their named fallback.

 Every machine type and price list here is a stand-in supplied by the case; no
 gcloud command or provider is reached.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chooseGcloudCreatePlan,
  GCLOUD_NAT_PAIR_HOURLY_USD,
  gcloudPricedOffersFromPlan,
  gcloudOptionsOfAttempts,
  orderGcloudOptionsByStandingNatPairs,
  type GcloudCreateAttempt,
  type GcloudMachineType,
} from '../../../dist/final/node/index.mjs';
import {
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';

/**
 A stand-in project record the plan reads.
 */
const PROJECT = {
  id: 'stand-in-project',
  projectArgs: [],
  shortForm: 'st...',
} as const;

/**
 The two offered machine types, the dearer central Iowa region listed first.
 */
const TYPES: readonly GcloudMachineType[] = [
  {
    accelerators: [],
    memoryGiB: 8,
    name: 'n4-highcpu-4',
    region: 'us-central1',
    vcpus: 4,
    zone: 'us-central1-a',
  },
  {
    accelerators: [],
    memoryGiB: 8,
    name: 'n4-highcpu-4',
    region: 'northamerica-northeast1',
    vcpus: 4,
    zone: 'northamerica-northeast1-a',
  },
];

await describe({
  name: 'Google Cloud price-ordered offers',
  concurrency: 1,
  children: [
    it({
      name: 'orders regions by their price list rate instead of the zone listing and puts a cheaper spot before a dearer standard',
      fn: async () => {
        /**
         The ordered plan for the two zones.
         */
        const plan = await chooseGcloudCreatePlan({
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead(),
          project: PROJECT,
          request: {},
          types: TYPES,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        expect(plan.options,).toHaveLength(4,);
        expect(plan.options[0]?.attempt.region,).toBe('northamerica-northeast1',);
        expect(plan.options[0]?.model,).toBe('SPOT',);
        expect(plan.options[0]?.priceUsdPerHour,).toBeCloseTo(0.02964,);
        expect(plan.options[1]?.attempt.region,).toBe('us-central1',);
        expect(plan.options[1]?.model,).toBe('SPOT',);
        expect(plan.options[1]?.priceUsdPerHour,).toBeCloseTo(0.091592,);
        expect(plan.options[2]?.model,).toBe('STANDARD',);
        expect(plan.options[2]?.priceUsdPerHour,).toBeLessThan(
          plan.options[3]?.priceUsdPerHour ?? Number.POSITIVE_INFINITY,
        );
        /**
         Offers built from that plan.
         */
        const offers = gcloudPricedOffersFromPlan({ plan, },);
        expect(offers[0]?.zone,).toBe('northamerica-northeast1-a',);
        expect(offers[0]?.priceReadOn,).toBe(FIXTURE_PRICE_READ_ON,);
        expect(offers[0]?.priceStatus,).toBe('current',);
      },
    },),
    it({
      name: 'puts a region whose NAT pair stands first when its price is within the pair hourly cost and not when it costs more',
      fn: async () => {
        /**
         The close-priced offers: C3 in Iowa costs 0.057272 USD per hour and E2
         in Montreal 0.05756 USD per hour, less than the measured pair cost apart.
         */
        const closeTypes: readonly GcloudMachineType[] = [
          {
            accelerators: [],
            memoryGiB: 8,
            name: 'c3-highcpu-4',
            region: 'us-central1',
            vcpus: 4,
            zone: 'us-central1-a',
          },
          {
            accelerators: [],
            memoryGiB: 16,
            name: 'e2-standard-4',
            region: 'northamerica-northeast1',
            vcpus: 4,
            zone: 'northamerica-northeast1-a',
          },
        ];
        const closePlan = await chooseGcloudCreatePlan({
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead(),
          project: PROJECT,
          request: {},
          types: closeTypes,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        expect(closePlan.options[0]?.attempt.machineType,).toBe('c3-highcpu-4',);
        expect(GCLOUD_NAT_PAIR_HOURLY_USD,).toBeCloseTo(0.0064,);
        const closeWithPair = orderGcloudOptionsByStandingNatPairs({
          options: closePlan.options,
          standingPairRegions: new Set(['northamerica-northeast1',]),
        },);
        expect(closeWithPair[0]?.attempt.machineType,).toBe('e2-standard-4',);
        expect(closeWithPair[0]?.attempt.region,).toBe('northamerica-northeast1',);
        /**
         The far-priced offers: N4 in Montreal costs 0.02964 USD per hour, more
         than the pair cost below C3 in Iowa at 0.057272 USD per hour.
         */
        const farTypes: readonly GcloudMachineType[] = [
          {
            accelerators: [],
            memoryGiB: 8,
            name: 'n4-highcpu-4',
            region: 'northamerica-northeast1',
            vcpus: 4,
            zone: 'northamerica-northeast1-a',
          },
          {
            accelerators: [],
            memoryGiB: 8,
            name: 'c3-highcpu-4',
            region: 'us-central1',
            vcpus: 4,
            zone: 'us-central1-a',
          },
        ];
        const farPlan = await chooseGcloudCreatePlan({
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead(),
          project: PROJECT,
          request: {},
          types: farTypes,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        const farWithPair = orderGcloudOptionsByStandingNatPairs({
          options: farPlan.options,
          standingPairRegions: new Set(['us-central1',]),
        },);
        expect(farWithPair[0]?.attempt.machineType,).toBe('n4-highcpu-4',);
        expect(orderGcloudOptionsByStandingNatPairs({ options: farPlan.options, }),).toBe(farPlan.options,);
      },
    },),
    it({
      name: 'leaves an ARM64 machine type out of a plan for the default amd64 image and takes it for an arm64 image',
      fn: async () => {
        const mixedTypes: readonly GcloudMachineType[] = [
          {
            architecture: 'ARM64',
            accelerators: [],
            memoryGiB: 8,
            name: 'n4-highcpu-4',
            region: 'us-central1',
            vcpus: 4,
            zone: 'us-central1-a',
          },
          {
            accelerators: [],
            memoryGiB: 8,
            name: 'n4-highcpu-4',
            region: 'northamerica-northeast1',
            vcpus: 4,
            zone: 'northamerica-northeast1-a',
          },
        ];
        const amd64Plan = await chooseGcloudCreatePlan({
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead(),
          project: PROJECT,
          request: {},
          types: mixedTypes,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        expect(amd64Plan.options.every(function amd64Only(option,) {
          return option.attempt.zone === 'northamerica-northeast1-a';
        },),).toBe(true,);
        const armPlan = await chooseGcloudCreatePlan({
          architecture: 'ARM64',
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead(),
          project: PROJECT,
          request: {},
          types: mixedTypes,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        expect(armPlan.options.every(function armOnly(option,) {
          return option.attempt.zone === 'us-central1-a';
        },),).toBe(true,);
      },
    },),
    it({
      name: 'pins standard only when the virtual provider asks for standard and carries a stale list date and reason',
      fn: async () => {
        /**
         The plan pinned to standard against a stale dated price copy.
         */
        const plan = await chooseGcloudCreatePlan({
          model: 'STANDARD',
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices: fixtureGcloudPriceListRead({
            readOn: '2026-12-18',
            reason: 'refresh failed: offline',
            status: 'stale',
          },),
          project: PROJECT,
          request: {},
          types: TYPES,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        expect(plan.options,).toHaveLength(2,);
        expect(plan.options.every(function standardOnly(option,) {
          return option.model === 'STANDARD';
        },),).toBe(true,);
        /**
         Offers built from the stale plan.
         */
        const offers = gcloudPricedOffersFromPlan({ plan, },);
        expect(offers[0]?.priceStatus,).toBe('stale',);
        expect(offers[0]?.priceReadOn,).toBe('2026-12-18',);
        expect(offers[0]?.priceReason,).toBe('refresh failed: offline',);
      },
    },),
    it({
      name: 'leaves every offer unpriced in size and zone fallback order when the price list is unavailable',
      fn: async () => {
        /**
         Unreadable price list stand-in.
         */
        const prices = {
          reason: 'catalog refused',
          status: 'unavailable',
        } as const;
        /**
         Attempts in size and zone order, as the floor walk supplies them.
         */
        const attempts: readonly GcloudCreateAttempt[] = TYPES.map(function oneAttempt(type,) {
          return {
            bootDiskType: 'hyperdisk-balanced',
            machineType: type.name,
            memoryGiB: type.memoryGiB,
            priceList: {
              reason: 'catalog refused',
              status: 'unavailable',
            },
            region: type.region,
            vcpus: type.vcpus,
            zone: type.zone,
          };
        },);
        /**
         Options expanded from those attempts without any price.
         */
        const options = gcloudOptionsOfAttempts({ attempts, },);
        expect(options,).toHaveLength(4,);
        expect(options.every(function unpriced(option,) {
          return option.priceUsdPerHour === undefined;
        },),).toBe(true,);
        expect(options[0]?.attempt.zone,).toBe('us-central1-a',);
        expect(options[0]?.model,).toBe('SPOT',);
        expect(options[1]?.model,).toBe('STANDARD',);
        expect(options[1]?.attempt.zone,).toBe('us-central1-a',);
        /**
         The plan's offers keep the unavailable status and reason.
         */
        const plan = await chooseGcloudCreatePlan({
          named: '',
          overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE',
          prices,
          project: PROJECT,
          request: {},
          types: TYPES,
          zones: ['us-central1-a', 'northamerica-northeast1-a',],
        },);
        const offers = gcloudPricedOffersFromPlan({ plan, },);
        expect(offers[0]?.priceStatus,).toBe('unavailable',);
        expect(offers[0]?.priceReason,).toBe('catalog refused',);
        expect(offers[0]?.priceUsdPerHour,).toBeUndefined();
      },
    },),
  ],
},);
