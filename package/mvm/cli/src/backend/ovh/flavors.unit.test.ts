/**
 Unit tests for flavor selection: the smallest flavor in stock of a family mvm may
 pick without being told a size wins, a flavor that is out of stock is never
 chosen, a region whose only in-stock sizes are families the sized walk leaves
 out refuses rather than taking one, an explicit `--server-type` or
 `MVM_OVH_FLAVOR` wins by identifier or by name even when it names such a family,
 and a region with nothing in stock says so with the error a create walks past.

 Flavor bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.flavor.Flavor`), never a recording, so nothing in this file claims what
 OVHcloud really offers in a region.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  flavorsThatFit,
  hourlyPriceFor,
  NoFlavorInStockError,
  NO_PRICE,
  NoSizeFitsError,
  orderFlavors,
  resolveFlavor,
  resolveFlavorsThatFit,
  selectFlavor,
  type OvhFlavor,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  flavorAnswer,
  installEnv,
  installStandIn,
  jsonAnswer,
  matching,
  throwMessage,
  withEnv,
} from './fixture.ovh-api-stand-in.ts';

//region Fixtures

/**
 Flavors of one region: two of the `b3` family, one out of stock that is smaller
 still, the smallest Windows one, and a size whose `arm` family no rule keeps.
 */
const FLAVORS = [
  flavorAnswer({
    id: 'b3-16',
    ram: 16,
    vcpus: 4,
  },),
  flavorAnswer({
    id: 'b3-8',
    ram: 8,
    vcpus: 2,
  },),
  flavorAnswer({
    available: false,
    id: 'out-of-stock',
    ram: 1,
    vcpus: 1,
  },),
  flavorAnswer({
    id: 'windows-small',
    osType: 'windows',
    ram: 4,
    vcpus: 1,
  },),
  flavorAnswer({
    id: 'arm-small',
    ram: 2,
    vcpus: 1,
  },),
] as const satisfies readonly OvhFlavor[];

/**
 A region whose only size in stock is the GPU family `t1`, the family the catalog
 files under `ovh.raid-nvme.t1` and `flavor-families.ts` leaves out. Its numbers
 are the ones the live `BHS5` list of 2026-11-28 gave `t1-45`, and the body is a
 stand-in written from the schema like every other here.
 */
const GPU_ONLY_REGION = [
  flavorAnswer({ disk: 25, id: 't1-45', ram: 45, vcpus: 8 }),
] as const satisfies readonly OvhFlavor[];

/**
 A region with a GPU size in stock beside the smallest kept size it has: the GPU
 size is smaller in virtual CPUs, so it is the one a walk with no family rule
 takes first.
 */
const GPU_BESIDE_A_KEPT_SIZE = [
  flavorAnswer({ disk: 25, id: 't1-45', ram: 45, vcpus: 8 }),
  flavorAnswer({ disk: 50, id: 'b3-64', ram: 64, vcpus: 32 }),
] as const satisfies readonly OvhFlavor[];

//endregion Fixtures

//region Size fixtures

/**
 Virtual CPUs the size cases ask for.
 */
const ASKED_VCPUS = 2;

/**
 Memory the size cases ask for, in gibibytes.
 */
const ASKED_MEMORY_GIB = 4;

/**
 A catalogue shaped like the real BHS5 one on 2026-11-28: the smallest sizes the
 general-purpose families offered, one flex twin beside a plain size, and the
 GPU, storage shaped and bare metal families the region also listed.
 */
const REAL_SHAPED = [
  flavorAnswer({ disk: 25, id: 'd2-2', ram: 2, vcpus: 1 }),
  flavorAnswer({ disk: 50, id: 'c3-4', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 50, id: 'c3-4-flex', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 50, id: 'b2-7', ram: 7, vcpus: 2 }),
  flavorAnswer({ disk: 50, id: 'b2-7-flex', ram: 7, vcpus: 2 }),
  flavorAnswer({ disk: 50, id: 'b3-8', ram: 8, vcpus: 2 }),
  flavorAnswer({ disk: 25, id: 't1-45', ram: 45, vcpus: 8 }),
  flavorAnswer({ disk: 25, id: 'i1-45', ram: 45, vcpus: 8 }),
  flavorAnswer({ disk: 50, id: 'bm-l1', osType: 'baremetal-linux', ram: 96, vcpus: 16 }),
] as const satisfies readonly OvhFlavor[];

//endregion Size fixtures

//region Price fixtures

/**
 The whole hourly prices the price read builds from the live catalogue of
 2026-11-28, in Canadian dollars per hour: an instance row, the public IPv4
 address line every machine carries, and the size's own GB of local storage at
 the rate its family names. The two that make the order matter are `b2-7` at
 0.11782 and `d2-8` at 0.06392, which has more vCPUs and more memory for less
 money.
 */
const PRICES = new Map([
  ['b2-7.consumption', 0.11782,],
  ['c3-4.consumption', 0.089185,],
  ['d2-2.consumption', 0.02102,],
  ['d2-4.consumption', 0.03732,],
  ['d2-8.consumption', 0.06392,],
],);

/**
 Sizes priced by the live catalogue, named the way the region names them.
 */
const PRICED = [
  flavorAnswer({
    disk: 25,
    hourlyPlanCode: 'd2-2.consumption',
    id: 'd2-2',
    ram: 2,
    vcpus: 1,
  },),
  flavorAnswer({
    disk: 50,
    hourlyPlanCode: 'd2-4.consumption',
    id: 'd2-4',
    ram: 4,
    vcpus: 2,
  },),
  flavorAnswer({
    disk: 50,
    hourlyPlanCode: 'c3-4.consumption',
    id: 'c3-4',
    ram: 4,
    vcpus: 2,
  },),
  flavorAnswer({
    disk: 50,
    hourlyPlanCode: 'b2-7.consumption',
    id: 'b2-7',
    ram: 7,
    vcpus: 2,
  },),
  flavorAnswer({
    disk: 50,
    hourlyPlanCode: 'd2-8.consumption',
    id: 'd2-8',
    ram: 8,
    vcpus: 4,
  },),
  flavorAnswer({
    disk: 50,
    id: 'c3-4-flex',
    ram: 4,
    vcpus: 2,
  },),
] as const satisfies readonly OvhFlavor[];

/**
 The live prices, as a create hands them to the walk.
 */
const PRICED_CHOICE = {
  currency: 'CAD',
  kind: 'priced',
  prices: PRICES,
} as const;

//endregion Price fixtures

await describe({
  name: 'ovh flavors',
  concurrency: 1,
  children: [
    //region Ordering

    it({
      name: 'orderFlavors sorts by virtual CPUs, then memory, then identifier',
      fn: async () => {
        expect(
          orderFlavors({ flavors: FLAVORS, },)
            .map(function flavorId(flavor,) {
              return flavor.id;
            },),
        ).toEqual(['out-of-stock', 'arm-small', 'windows-small', 'b3-8', 'b3-16',],);
      },
    },),

    //endregion Ordering

    //region Selection

    it({
      name: 'selectFlavor picks the smallest flavor in stock of a kept family and never an unavailable one',
      fn: async () => {
        const chosen = selectFlavor({
          flavors: FLAVORS,
          override: '',
          region: 'bhs5',
        },);
        expect(chosen.id,).toBe('b3-8',);
      },
    },),
    it({
      name: 'selectFlavor takes the smallest kept size rather than a smaller Windows one',
      fn: async () => {
        const chosen = selectFlavor({
          flavors: [
            flavorAnswer({
              id: 'windows-tiny',
              osType: 'windows',
              ram: 1,
              vcpus: 1,
            },),
            flavorAnswer({
              id: 'b3-8',
              ram: 8,
              vcpus: 2,
            },),
          ],
          override: '',
          region: 'bhs5',
        },);
        expect(chosen.id,).toBe('b3-8',);
      },
    },),
    it({
      name: 'selectFlavor refuses rather than picking a size that targets another operating system',
      fn: async () => {
        const error = await errorFrom({
          run: async function choose() {
            selectFlavor({
              flavors: [flavorAnswer({
                id: 'windows-only',
                osType: 'windows',
              },),],
              override: '',
              region: 'bhs5',
            },);
          },
        },);
        expect(error,).toBeInstanceOf(NoSizeFitsError,);
        expect((error as Error).message,).toContain('windows-only',);
      },
    },),
    it({
      name: 'refuses a region whose only size in stock that boots Linux is a family the sized walk leaves out',
      fn: async () => {
        const error = await errorFrom({
          run: async function choose() {
            selectFlavor({
              flavors: GPU_ONLY_REGION,
              override: '',
              region: 'bhs5',
            },);
          },
        },);
        expect(error,).toBeInstanceOf(NoSizeFitsError,);
        expect((error as Error).message,).toContain('t1-45',);
        expect((error as Error).message,).toContain('bhs5',);
        expect((error as Error).message,).toContain(
          '1 size in stock was left out as a family mvm does not pick without being told',
        );
        expect((error as Error).message,).toContain('--server-type',);
      },
    },),
    it({
      name: 'takes the smallest kept size, never a GPU size in stock that is smaller still',
      fn: async () => {
        const chosen = selectFlavor({
          flavors: GPU_BESIDE_A_KEPT_SIZE,
          override: '',
          region: 'bhs5',
        },);
        expect(chosen.id,).toBe('b3-64',);
      },
    },),
    it({
      name: 'takes a GPU size a person names outright, on the command line and in the environment',
      fn: async () => {
        expect(
          selectFlavor({
            flavors: GPU_ONLY_REGION,
            override: 't1-45',
            region: 'bhs5',
          },).id,
        ).toBe('t1-45',);
        await using _env = await installEnv();
        using _set = withEnv({
          name: 'MVM_OVH_FLAVOR',
          value: 't1-45',
        },);
        using standIn = installStandIn(() => jsonAnswer(GPU_ONLY_REGION),);
        const chosen = await resolveFlavor({ region: 'bhs5', },);
        expect(chosen.id,).toBe('t1-45',);
        expect(standIn.calls.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'selectFlavor takes an override by identifier and by name',
      fn: async () => {
        expect(
          selectFlavor({
            flavors: FLAVORS,
            override: 'b3-16',
            region: 'bhs5',
          },).id,
        ).toBe('b3-16',);
        expect(
          selectFlavor({
            flavors: FLAVORS,
            override: 'b3-8',
            region: 'bhs5',
          },).id,
        ).toBe('b3-8',);
      },
    },),
    it({
      name: 'selectFlavor names what is in stock when the override names nothing in stock there',
      fn: async () => {
        const message = throwMessage({
          run: () => selectFlavor({
            flavors: FLAVORS,
            override: 'out-of-stock',
            region: 'bhs5',
          },),
        },);
        expect(message,).toContain('out-of-stock',);
        expect(message,).toContain('bhs5',);
        expect(message,).toContain('b3-8',);
      },
    },),
    it({
      name: 'selectFlavor raises the error a create walks past when the region has nothing in stock',
      fn: async () => {
        const error = await errorFrom({
          run: async function choose() {
            selectFlavor({
              flavors: [flavorAnswer({ available: false, },),],
              override: '',
              region: 'bhs5',
            },);
          },
        },);
        expect(error,).toBeInstanceOf(NoFlavorInStockError,);
      },
    },),

    //endregion Selection

    //region Reading

    it({
      name: 'resolveFlavor reads the region own flavors and honours the override from the environment',
      fn: async () => {
        await using _env = await installEnv();
        using _set = withEnv({
          name: 'MVM_OVH_FLAVOR',
          value: 'b3-16',
        },);
        using standIn = installStandIn(() => jsonAnswer(FLAVORS,),);
        const chosen = await resolveFlavor({ region: 'bhs5', },);
        expect(chosen.id,).toBe('b3-16',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'GET',
            path: `${cloudPath('/flavor',)}?region=bhs5`,
          },).length,
        ).toBe(1,);
      },
    },),

    it({
      name: 'resolveFlavor refuses the GPU-only region rather than handing a create that size',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(GPU_ONLY_REGION),);
        const error = await errorFrom({
          run: async function read() {
            await resolveFlavor({ region: 'bhs5', },);
          },
        },);
        expect(error,).toBeInstanceOf(NoSizeFitsError,);
        expect((error as Error).message,).toContain('t1-45',);
        expect(standIn.calls.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'names only the way the calling command can name a size',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(GPU_ONLY_REGION),);
        const error = await errorFrom({
          run: async function read() {
            await resolveFlavor({
              overrideOptions: 'MVM_OVH_FLAVOR',
              region: 'bhs5',
            },);
          },
        },);
        expect((error as Error).message,).toContain('name a size outright with MVM_OVH_FLAVOR',);
        expect((error as Error).message,).not.toContain('--server-type',);
        expect(standIn.calls.length,).toBeGreaterThan(0,);
      },
    },),

    //endregion Reading

    //region Ordering by disk and by the flex twin

    it({
      name: 'orderFlavors breaks a tie on virtual CPUs and memory with the smaller disk',
      fn: async () => {
        expect(
          orderFlavors({
            flavors: [
              flavorAnswer({ disk: 100, id: 'b3-8-big-disk', ram: 8, vcpus: 2 }),
              flavorAnswer({ disk: 50, id: 'b3-8', ram: 8, vcpus: 2 }),
            ],
          })
            .map(function flavorId(flavor) {
              return flavor.id;
            }),
        ).toEqual(['b3-8', 'b3-8-big-disk']);
      },
    }),
    it({
      name: 'orderFlavors prefers the plain size over its flex twin, which has the same numbers',
      fn: async () => {
        expect(
          orderFlavors({
            flavors: [
              flavorAnswer({ disk: 50, id: 'c3-4-flex', ram: 4, vcpus: 2 }),
              flavorAnswer({ disk: 50, id: 'c3-4', ram: 4, vcpus: 2 }),
            ],
          })
            .map(function flavorId(flavor) {
              return flavor.id;
            }),
        ).toEqual(['c3-4', 'c3-4-flex']);
      },
    }),

    //endregion Ordering by disk and by the flex twin

    //region Sizes a request may use

    it({
      name: 'resolveFlavorsThatFit keeps only the general-purpose families and the floors the request set',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(REAL_SHAPED));
        const fit = await resolveFlavorsThatFit({
          priceChoice: { kind: 'unpriced', },
          region: 'bhs5',
          request: { memoryGiB: ASKED_MEMORY_GIB, vcpus: ASKED_VCPUS },
        });
        expect(
          fit.flavors.map(function flavorId(flavor) {
            return flavor.id;
          }),
        ).toEqual(['c3-4', 'c3-4-flex', 'b2-7', 'b2-7-flex', 'b3-8']);
        expect(fit.leftOut).toBe(3);
        expect(
          matching({
            calls: standIn.calls,
            method: 'GET',
            path: `${cloudPath('/flavor')}?region=bhs5`,
          }).length,
        ).toBe(1);
      },
    }),
    it({
      name: 'resolveFlavorsThatFit takes the smallest size that fits, not the largest in stock',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(REAL_SHAPED));
        const fit = await resolveFlavorsThatFit({
          priceChoice: { kind: 'unpriced', },
          region: 'bhs5',
          request: { vcpus: ASKED_VCPUS },
        });
        expect(fit.flavors[0]?.id).toBe('c3-4');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'refuses and says so when the only size that fits is a GPU machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          () => jsonAnswer([flavorAnswer({ disk: 25, id: 't1-45', ram: 45, vcpus: 8 })]),
        );
        const error = await errorFrom({
          run: async function choose() {
            await resolveFlavorsThatFit({
              priceChoice: { kind: 'unpriced', },
              region: 'bhs5',
              request: { vcpus: 1 },
            });
          },
        });
        expect(error).toBeInstanceOf(NoSizeFitsError);
        expect((error as Error).message).toContain(
          '1 size in stock was left out as a family mvm does not pick without being told',
        );
        expect((error as Error).message).toContain('--server-type');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'names the largest size it could have used when the floors are above every size in stock',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(REAL_SHAPED));
        const error = await errorFrom({
          run: async function choose() {
            await resolveFlavorsThatFit({
              priceChoice: { kind: 'unpriced', },
              region: 'bhs5',
              request: { memoryGiB: 512, vcpus: 128 },
            });
          },
        });
        expect(error).toBeInstanceOf(NoSizeFitsError);
        expect((error as Error).message).toContain('at least 128 vCPUs');
        expect((error as Error).message).toContain('at least 512 GiB of memory');
        expect((error as Error).message).toContain('b3-8');
        expect((error as Error).message).toContain('bhs5');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'refuses a flavor named outright beside a floor, without reading the catalogue',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(REAL_SHAPED));
        const error = await errorFrom({
          run: async function choose() {
            await resolveFlavorsThatFit({
              override: 'b3-8',
              priceChoice: { kind: 'unpriced', },
              region: 'bhs5',
              request: { vcpus: ASKED_VCPUS },
            });
          },
        });
        expect((error as Error).message).toContain('b3-8');
        expect((error as Error).message).toContain('--server-type');
        expect(standIn.calls.length).toBe(0);
      },
    }),

    //endregion Sizes a request may use

    //region The order among the sizes that fit

    it({
      name: 'takes the cheapest size that fits, not the smallest numbers, when the prices were read',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: PRICED,
          priceChoice: PRICED_CHOICE,
          request: { memoryGiB: 6, vcpus: 2 },
        });
        // b2-7 (2 vCPUs, 7 GiB) fits and costs 0.11782 for its whole hour;
        // d2-8 (4 vCPUs, 8 GiB) fits and costs 0.06392, so the larger machine
        // is the one taken.
        expect(fit.flavors[0]?.id).toBe('d2-8');
        expect(fit.order).toBe('price');
        /**
         The winner itself, whose price the report below is about.
         */
        const [winner,] = fit.flavors;
        if (winner === undefined) {
          throw new Error('expected one size that fits',);
        }
        expect(hourlyPriceFor({ flavor: winner, priceChoice: PRICED_CHOICE }))
          .toBeCloseTo(0.06392);
      },
    }),
    it({
      name: 'never takes a size the catalogue publishes no hourly price for',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: PRICED,
          priceChoice: PRICED_CHOICE,
          request: { vcpus: 2 },
        });
        expect(
          fit.flavors.map(function flavorId(flavor) {
            return flavor.id;
          }),
        ).not.toContain('c3-4-flex');
      },
    }),
    it({
      name: 'orders by the numbers alone and says so when no price could be read',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: PRICED,
          priceChoice: { kind: 'unpriced' },
          request: { memoryGiB: 6, vcpus: 2 },
        });
        expect(fit.order).toBe('size-numbers');
        expect(fit.flavors[0]?.id).toBe('b2-7');
        /**
         The fallback's own winner, which carries no price to report.
         */
        const [winner,] = fit.flavors;
        if (winner === undefined) {
          throw new Error('expected one size that fits',);
        }
        expect(hourlyPriceFor({ flavor: winner, priceChoice: { kind: 'unpriced' } }))
          .toBe(NO_PRICE);
      },
    }),
    it({
      name: 'answers NO_PRICE for a size whose body carries no plan code',
      fn: async () => {
        expect(
          hourlyPriceFor({
            flavor: flavorAnswer({ id: 'unpriced-size' }),
            priceChoice: PRICED_CHOICE,
          }),
        ).toBe(NO_PRICE);
      },
    }),
    it({
      name: 'refuses with the price named when only unpriced sizes meet the floors',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          () => jsonAnswer([flavorAnswer({ disk: 50, id: 'b3-8', ram: 8, vcpus: 2 })]),
        );
        const error = await errorFrom({
          run: async function choose() {
            await resolveFlavorsThatFit({
              priceChoice: PRICED_CHOICE,
              region: 'bhs5',
              request: { vcpus: 2 },
            });
          },
        });
        expect((error as Error).message).toContain('no size in region bhs5');
        expect((error as Error).message).toContain('no price in the CAD catalogue');
        expect((error as Error).message).toContain('--server-type');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),

    //endregion The order among the sizes that fit
  ],
},);
