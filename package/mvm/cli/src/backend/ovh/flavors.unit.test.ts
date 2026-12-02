/**
 Unit tests for flavor selection: the smallest flavor in stock of a family mvm may
 pick without being told a size wins, a flavor that is out of stock is never
 chosen, a region whose only in-stock sizes are families the sized walk leaves
 out refuses rather than taking one, an explicit `--server-type` or
 `MVM_OVH_FLAVOR` wins by identifier or by name even when it names such a family,
 and a region with nothing in stock says so with the error a create walks past.

 Every size mvm picks itself is made as OVHcloud's flexible instance, so the
 tests below also hold the twin rule of 2026-11-28: the size taken is the flexible
 twin OVHcloud lists for it, a size with no twin is made as it is, a size a person
 names outright is made exactly as named, and a twin the region has run out of is
 never replaced by its plain size.

 Flavor bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.flavor.Flavor`) and from the project's own flavor list of 2026-11-28,
 never a recording, so nothing in this file claims what OVHcloud really offers in
 a region. The plan codes and row prices of the catalogue stand-in are the live
 CA answer's own numbers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  describeFlavor,
  describeTwinClause,
  flavorsThatFit,
  hourlyPriceFor,
  NoFlavorInStockError,
  NO_PRICE,
  NoSizeFitsError,
  orderFlavors,
  planHourOf,
  priceIndexOf,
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
 One instance plan of the live CA catalogue of 2026-11-28, carrying only the
 fields the price read uses: its own hourly row, the family naming the addon that
 bills its storage, and the disks its technical blob states.
 
 @param diskGb - GB the plan's own body states
 
 @param planCode - the plan's own hourly code
 
 @param rowPrice - its row, in the catalogue's units of 1/100000000 of a currency unit
 
 @param storagePlanCode - the addon its `local-storage` family names
 */
function planAddon({
  diskGb,
  planCode,
  rowPrice,
  storagePlanCode,
}: {
  readonly diskGb: number;
  readonly planCode: string;
  readonly rowPrice: number;
  readonly storagePlanCode: string;
},) {
  return {
    addonFamilies: [{ addons: [storagePlanCode,], name: 'local-storage', },],
    blobs: { technical: { storage: { disks: [{ capacity: diskGb, number: 1, },], }, }, },
    planCode,
    pricings: [{ interval: 1, intervalUnit: 'hour', price: rowPrice, type: 'consumption', },],
    product: 'publiccloud-instance',
  };
}

/**
 The three side lines of that answer: the public IPv4 address, the Gen 3 storage
 line at 23330 per GB-hour, and the zero-priced line the earlier ranges name.
 */
const SIDE_LINES = [
  {
    blobs: { commercial: { price: { interval: 'PT1H', }, }, },
    planCode: 'publicip.ip.hour.consumption',
    pricings: [{ interval: 0, intervalUnit: 'none', price: 432_000, type: 'consumption', },],
    product: 'publiccloud-publicip-ip',
  },
  {
    planCode: 'instance.local-storage-gen3-gb.hour.consumption',
    pricings: [{ interval: 1, intervalUnit: 'hour', price: 23_330, type: 'consumption', },],
    product: 'publiccloud-local-storage-gen3-gb',
  },
  {
    planCode: 'instance.local-storage-free-gb.hour.consumption',
    pricings: [{ interval: 1, intervalUnit: 'hour', price: 0, type: 'consumption', },],
    product: 'publiccloud-local-storage-free-gb',
  },
] as const;

/**
 The catalogue of the sizes below, priced by the live CA answer's own rows.
 
 What makes the order matter is `b2-7` at 0.11782 against `d2-8` at 0.06392,
 which has more vCPUs and more memory for less money; and `b3-16` at 0.191353
 against its twin's 0.179685, which is the same row and address with 50 GB of
 storage in place of 100.
 */
const LIVE_CATALOG = {
  addons: [
    ...SIDE_LINES,
    planAddon({
      diskGb: 25,
      planCode: 'd2-2.consumption',
      rowPrice: 1_670_000,
      storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'd2-4.consumption',
      rowPrice: 3_300_000,
      storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'd2-8.consumption',
      rowPrice: 5_960_000,
      storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'c3-4.consumption',
      rowPrice: 7_320_000,
      storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 100,
      planCode: 'c3-8.consumption',
      rowPrice: 14_610_000,
      storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'b3-8.consumption',
      rowPrice: 8_200_000,
      storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 100,
      planCode: 'b3-16.consumption',
      rowPrice: 16_370_000,
      storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'r3-16.consumption',
      rowPrice: 10_610_000,
      storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
    },),
    planAddon({
      diskGb: 50,
      planCode: 'b2-7.consumption',
      rowPrice: 11_350_000,
      storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
    },),
  ],
  locale: { currencyCode: 'CAD', },
} as const;

/**
 Sizes shaped like the project's own BHS5 list of 2026-11-28: every `b3`, `c3`
 and `r3` size beside its flexible twin, each twin carrying its plain size's
 hourly plan code and 50 GB of disk, and the GPU and storage shaped families the
 walk leaves out.
 */
const TWINS = [
  flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-4.consumption', id: 'c3-4', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-4.consumption', id: 'c3-4-flex', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 100, hourlyPlanCode: 'c3-8.consumption', id: 'c3-8', ram: 8, vcpus: 4 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-8.consumption', id: 'c3-8-flex', ram: 8, vcpus: 4 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b3-8.consumption', id: 'b3-8', ram: 8, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b3-8.consumption', id: 'b3-8-flex', ram: 8, vcpus: 2 }),
  flavorAnswer({ disk: 100, hourlyPlanCode: 'b3-16.consumption', id: 'b3-16', ram: 16, vcpus: 4 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b3-16.consumption', id: 'b3-16-flex', ram: 16, vcpus: 4 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'r3-16.consumption', id: 'r3-16', ram: 16, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'r3-16.consumption', id: 'r3-16-flex', ram: 16, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b2-7.consumption', id: 'b2-7', ram: 7, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b2-7.consumption', id: 'b2-7-flex', ram: 7, vcpus: 2 }),
  flavorAnswer({ disk: 400, id: 't1-45', ram: 45, vcpus: 8 }),
  flavorAnswer({ disk: 400, id: 'i1-45', ram: 45, vcpus: 8 }),
] as const satisfies readonly OvhFlavor[];

/**
 The same list with the `d2` sizes the live region also holds, none of which has
 a twin.
 */
const TWINS_WITH_D2 = [
  flavorAnswer({ disk: 25, hourlyPlanCode: 'd2-2.consumption', id: 'd2-2', ram: 2, vcpus: 1 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'd2-4.consumption', id: 'd2-4', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'd2-8.consumption', id: 'd2-8', ram: 8, vcpus: 4 }),
  ...TWINS,
] as const satisfies readonly OvhFlavor[];

/**
 The live prices, as a create hands them to the walk.
 */
const PRICED_CHOICE = {
  currency: 'CAD',
  kind: 'priced',
  prices: priceIndexOf({ catalog: LIVE_CATALOG, },)
    .prices,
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
      name: 'selectFlavor raises the error a create walks past when the region does not have the named size in stock',
      fn: async () => {
        const error = await errorFrom({
          run: async function choose() {
            selectFlavor({
              flavors: FLAVORS,
              override: 'out-of-stock',
              region: 'bhs5',
            },);
          },
        },);
        /**
         The class is read by its name: the package's index stands at its line limit and exports no further name, and
         the walk that passes this error on is held by the lifecycle controls.
         */
        expect((error as Error).name,).toBe('NamedFlavorNotInStockError',);
        expect(error,).not.toBeInstanceOf(NoFlavorInStockError,);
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
        ).toEqual(['c3-4-flex', 'b2-7-flex', 'b3-8']);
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
        expect(fit.flavors[0]?.id).toBe('c3-4-flex');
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
      name: 'takes the cheapest machine that fits, pricing each flexible twin by the hour it is billed',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: TWINS_WITH_D2,
          priceChoice: PRICED_CHOICE,
          request: { memoryGiB: 16, vcpus: 4 },
        });
        // No d2 size meets 16 GiB, so b3-16 (4 vCPUs, 16 GiB, 100 GB) and its
        // twin are what fits. The twin carries the same plan code and 50 GB, so
        // its hour is the same row and address with half the storage.
        expect(fit.flavors[0]?.id).toBe('b3-16-flex');
        expect(fit.order).toBe('price');
        /**
         The winner itself, whose price the assertion below is about.
         */
        const [winner,] = fit.flavors;
        if (winner === undefined) {
          throw new Error('expected one size that fits',);
        }
        expect(hourlyPriceFor({ flavor: winner, priceChoice: PRICED_CHOICE }))
          .toBeCloseTo(0.179685, 6);
      },
    }),
    it({
      name: 'never takes a size the catalogue publishes no hourly price for, and never its twin either',
      fn: async () => {
        /**
         A size and its twin whose bodies carry no hourly plan code at all.
         */
        const unpriced = [
          flavorAnswer({ disk: 50, id: 'c3-4', ram: 4, vcpus: 2 }),
          flavorAnswer({ disk: 50, id: 'c3-4-flex', ram: 4, vcpus: 2 }),
        ] as const satisfies readonly OvhFlavor[];
        const fit = flavorsThatFit({
          flavors: unpriced,
          priceChoice: PRICED_CHOICE,
          request: { vcpus: 2 },
        });
        expect(
          fit.flavors.map(function flavorId(flavor) {
            return flavor.id;
          }),
        ).toEqual([]);
      },
    }),
    it({
      name: 'orders by the numbers alone and says so when no price could be read',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: TWINS_WITH_D2,
          priceChoice: { kind: 'unpriced' },
          request: { memoryGiB: 6, vcpus: 2 },
        });
        expect(fit.order).toBe('size-numbers');
        // By the numbers the smallest machine above the floors is b2-7's twin:
        // 2 vCPUs, 7 GiB, 50 GB, and no plain size stands beside it.
        expect(fit.flavors[0]?.id).toBe('b2-7-flex');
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

    //region The flexible twin

    it({
      name: 'makes the flexible twin of a size that has one, so a sized ask never takes the plain size beside it',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: TWINS,
          priceChoice: PRICED_CHOICE,
          request: { memoryGiB: 4, vcpus: 2 },
        });
        // c3-4 and c3-4-flex have the same numbers, the same plan code and the
        // same 50 GB, so the twin is the one machine this size becomes.
        expect(fit.flavors[0]?.id).toBe('c3-4-flex');
        expect(
          fit.flavors.map(function flavorId(flavor) {
            return flavor.id;
          }),
        ).not.toContain('c3-4');
      },
    }),
    it({
      name: 'prices a twin by its own 50 GB rather than by the GB its plain size carries',
      fn: async () => {
        /**
         The plain size, whose body states 100 GB.
         */
        const [plain,] = TWINS.filter(function namedB3_16(flavor) {
          return flavor.id === 'b3-16';
        });
        /**
         Its twin, which states 50.
         */
        const [twin,] = TWINS.filter(function namedB3_16Flex(flavor) {
          return flavor.id === 'b3-16-flex';
        });
        if ((plain === undefined) || (twin === undefined)) {
          throw new Error('the fixture must carry b3-16 and its twin',);
        }
        // 0.1637 row + 0.00432 address + 100 GB at 0.0002333 = 0.191353,
        // which the walk prints as 0.19135.
        expect(hourlyPriceFor({ flavor: plain, priceChoice: PRICED_CHOICE }))
          .toBeCloseTo(0.19135, 5);
        // The same row and address with 50 GB = 0.179685.
        expect(hourlyPriceFor({ flavor: twin, priceChoice: PRICED_CHOICE }))
          .toBeCloseTo(0.179685, 6);
      },
    }),
    it({
      name: 'makes a size OVHcloud lists no twin for as it is, so the cheapest d2 size stays a candidate',
      fn: async () => {
        const fit = flavorsThatFit({
          flavors: TWINS_WITH_D2,
          priceChoice: PRICED_CHOICE,
          request: { memoryGiB: 4, vcpus: 2 },
        });
        expect(fit.flavors[0]?.id).toBe('d2-4');
        expect(fit.twinsOutOfStock).toEqual([]);
      },
    }),
    it({
      name: 'takes the flexible twin of the smallest kept size for a create that names no number',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(TWINS),);
        const chosen = await resolveFlavor({ region: 'bhs5', },);
        expect(chosen.id).toBe('c3-4-flex');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'makes the size itself when a create that names no number lands on a size with no twin',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(TWINS_WITH_D2),);
        const chosen = await resolveFlavor({ region: 'bhs5', },);
        expect(chosen.id).toBe('d2-2');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'makes a size a person names outright exactly as named, with the suffix or without it',
      fn: async () => {
        expect(
          selectFlavor({
            flavors: TWINS,
            override: 'c3-4',
            region: 'bhs5',
          },).id,
        ).toBe('c3-4');
        expect(
          selectFlavor({
            flavors: TWINS,
            override: 'c3-4-flex',
            region: 'bhs5',
          },).id,
        ).toBe('c3-4-flex');
      },
    }),
    it({
      name: 'leaves a size whose twin is out of stock out of the walk instead of taking its plain size',
      fn: async () => {
        /**
         One family whose twin is not in stock.
         */
        const twinOutOfStock = [
          flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-4.consumption', id: 'c3-4', ram: 4, vcpus: 2 }),
          flavorAnswer({
            available: false,
            disk: 50,
            hourlyPlanCode: 'c3-4.consumption',
            id: 'c3-4-flex',
            ram: 4,
            vcpus: 2,
          }),
        ] as const satisfies readonly OvhFlavor[];
        const fit = flavorsThatFit({
          flavors: twinOutOfStock,
          priceChoice: PRICED_CHOICE,
          request: { memoryGiB: 4, vcpus: 2 },
        });
        expect(fit.flavors).toEqual([]);
        expect(
          fit.twinsOutOfStock.map(function twinName(flavor) {
            return flavor.name;
          }),
        ).toEqual(['c3-4-flex']);
      },
    }),
    it({
      name: 'refuses, naming the twin out of stock, when the only size that fits has none in stock',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer([
          flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-4.consumption', id: 'c3-4', ram: 4, vcpus: 2 }),
          flavorAnswer({
            available: false,
            disk: 50,
            hourlyPlanCode: 'c3-4.consumption',
            id: 'c3-4-flex',
            ram: 4,
            vcpus: 2,
          }),
        ]),);
        const error = await errorFrom({
          run: async function choose() {
            await resolveFlavorsThatFit({
              priceChoice: PRICED_CHOICE,
              region: 'bhs5',
              request: { memoryGiB: 4, vcpus: 2 },
            });
          },
        });
        expect(error).toBeInstanceOf(NoSizeFitsError);
        expect((error as Error).message).toContain('c3-4-flex');
        expect((error as Error).message).toContain('is out of stock');
        expect((error as Error).message).toContain('c3-4'); // the plain size is what it declined
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'refuses a create that names no number when the smallest kept size twin is out of stock',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer([
          flavorAnswer({ disk: 50, hourlyPlanCode: 'c3-4.consumption', id: 'c3-4', ram: 4, vcpus: 2 }),
          flavorAnswer({
            available: false,
            disk: 50,
            hourlyPlanCode: 'c3-4.consumption',
            id: 'c3-4-flex',
            ram: 4,
            vcpus: 2,
          }),
        ]),);
        const error = await errorFrom({
          run: async function read() {
            await resolveFlavor({ region: 'bhs5', },);
          },
        });
        expect((error as Error).message).toContain('c3-4-flex');
        expect((error as Error).message).toContain('out of stock');
        expect((error as Error).message).toContain('no plain size in place of a twin');
        expect(standIn.calls.length).toBeGreaterThan(0);
      },
    }),
    it({
      name: 'states the memory a size holds, in mebibytes and gibibytes, beside the number OVHcloud lists',
      fn: async () => {
        /**
         A size the live list gives 2 vCPUs, 8 GiB and 50 GB.
         */
        const [size,] = TWINS.filter(function namedB3_8(flavor) {
          return flavor.id === 'b3-8';
        });
        if (size === undefined) {
          throw new Error('the fixture must carry b3-8',);
        }
        expect(describeFlavor(size)).toBe(
          'b3-8 (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)',
        );
      },
    }),
    it({
      name: 'states on the line whether the machine is a twin, has no twin, or was named as typed',
      fn: async () => {
        /**
         A size with a twin.
         */
        const [plain,] = TWINS.filter(function namedC3_4(flavor) {
          return flavor.id === 'c3-4';
        });
        /**
         A size with none.
         */
        const [noTwin,] = TWINS_WITH_D2.filter(function namedD2_4(flavor) {
          return flavor.id === 'd2-4';
        });
        /**
         The twin itself.
         */
        const [twin,] = TWINS.filter(function namedC3_4Flex(flavor) {
          return flavor.id === 'c3-4-flex';
        });
        if ((plain === undefined) || (noTwin === undefined) || (twin === undefined)) {
          throw new Error('the fixtures must carry c3-4, c3-4-flex and d2-4',);
        }
        expect(describeTwinClause({ flavor: twin, named: false }))
          .toBe(', the flexible twin of c3-4');
        expect(describeTwinClause({ flavor: noTwin, named: false }))
          .toBe(', and OVHcloud lists no flexible twin for it, so it is taken as it is');
        expect(describeTwinClause({ flavor: plain, named: true })).toBe('');
      },
    }),
    it({
      name: 'sums a plan hour at the GB its own machine carries',
      fn: async () => {
        /**
         The three lines one hour of b3-16's plan is billed by.
         */
        const hour = PRICED_CHOICE.prices.get('b3-16.consumption',);
        if (hour === undefined) {
          throw new Error('the fixture catalogue must price b3-16',);
        }
        expect(planHourOf({ hour, storageGb: 100 })).toBeCloseTo(0.19135, 5);
        expect(planHourOf({ hour, storageGb: 50 })).toBeCloseTo(0.179685, 6);
      },
    }),

    //endregion The flexible twin
  ],
},);
