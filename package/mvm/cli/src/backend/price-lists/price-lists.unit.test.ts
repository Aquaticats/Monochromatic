/**
 Controls for the provider price lists: Beam's published tier prices, Google
 Cloud's Cloud Billing Catalog rows, their dated copies, stale and unreadable
 fallbacks, and the named clauses every line uses.

 Every provider read here is a stand-in supplied by the case; no network call or
 real provider is reached. The fixture rows are copied from the captures recorded
 in `fixture.price-lists.ts`.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  beamPriceUsd,
  fetchGcloudSkuPage,
  gcloudMachineHourUsd,
  gcloudPriceEntriesFromSkus,
  gcloudPriceListClause,
  gcloudPriceListInfoOf,
  gcloudPriceRowOf,
  isBeamTierRatesMap,
  isGcloudPriceEntries,
  NO_PRICE_ROW,
  parseBeamPricingMarkdown,
  readBeamPriceList,
  readGcloudPriceList,
  type GcloudPriceListRead,
} from '../../../dist/final/node/index.mjs';
import {
  FIXTURE_BEAM_RATES,
  fixtureBeamPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from './fixture.price-lists.ts';

//region Helpers

/**
 Beam's CPU pricing tiers table excerpt from `https://www.beam.cloud/pricing.md`
 read on 2026-12-19, copied from that page's Markdown.
 */
const BEAM_PRICING_MARKDOWN = [
  '## CPU pricing tiers',
  '',
  '| Tier | vCPU-hour | GiB-hour | 4 vCPU / 8 GiB per hour | Behavior |',
  '',
  '| spot | $0.0063 | $0.00135 | $0.036 | Preemptible; restart stopped VMs manually |',
  '| shared | $0.011 | $0.0055 | $0.088 | Shared vCPUs, not preemptible |',
  '| performance | $0.05 | $0.01 | $0.28 | One vCPU per hardware thread |',
].join('\n',);

/**
 One Compute Engine SKU record shaped as the Cloud Billing Catalog API answered
 on 2026-12-19T21:43-05:00, keeping the fields the parser reads.
 */
function sku({
  amountNanos,
  baseUnit,
  conversionFactor,
  description,
  family = 'Compute',
  group,
  regions,
  usageUnit,
  usageType,
}: {
  readonly amountNanos: number;
  readonly baseUnit: string;
  readonly conversionFactor: number;
  readonly description: string;
  readonly family?: string;
  readonly group: 'CPU' | 'N1Standard' | 'RAM';
  readonly regions: readonly string[];
  readonly usageUnit: string;
  readonly usageType: string;
}) {
  return {
    category: {
      resourceFamily: family,
      resourceGroup: group,
      serviceDisplayName: 'Compute Engine',
      usageType,
    },
    description,
    pricingInfo: [{
      effectiveTime: '2026-12-01T08:00:00Z',
      pricingExpression: {
        baseUnit,
        baseUnitConversionFactor: conversionFactor,
        tieredRates: [{
          startUsageAmount: 0,
          unitPrice: {
            currencyCode: 'USD',
            nanos: amountNanos,
            units: '0',
          },
        }],
        usageUnit,
      },
    }],
    serviceRegions: [...regions,],
  };
}

/**
 The captured Compute Engine rates for N4 in Montreal, made from four SKU records.
 */
const N4_MONTREAL_SKUS = [
  sku({
    amountNanos: 6_040_000,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'Spot Preemptible N4 Instance Core running in Montreal',
    group: 'CPU',
    regions: ['northamerica-northeast1',],
    usageUnit: 'h',
    usageType: 'Preemptible',
  },),
  sku({
    amountNanos: 685_000,
    baseUnit: 'By.s',
    conversionFactor: 3_865_470_566_400,
    description: 'Spot Preemptible N4 Instance Ram running in Montreal',
    group: 'RAM',
    regions: ['northamerica-northeast1',],
    usageUnit: 'GiBy.h',
    usageType: 'Preemptible',
  },),
  sku({
    amountNanos: 34_343_310,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'N4 Instance Core running in Montreal',
    group: 'CPU',
    regions: ['northamerica-northeast1',],
    usageUnit: 'h',
    usageType: 'OnDemand',
  },),
  sku({
    amountNanos: 3_897_894,
    baseUnit: 'By.s',
    conversionFactor: 3_865_470_566_400,
    description: 'N4 Instance Ram running in Montreal',
    group: 'RAM',
    regions: ['northamerica-northeast1',],
    usageUnit: 'GiBy.h',
    usageType: 'OnDemand',
  },),
  sku({
    amountNanos: 123_000_000,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'N4 Sole Tenancy Instance Core running in Montreal',
    group: 'CPU',
    regions: ['northamerica-northeast1',],
    usageUnit: 'h',
    usageType: 'OnDemand',
  },),
];

/**
 The four rows Google's catalog held for N1 in its American regions on 2026-12-25, and one of a product that is
 not rented by the hour here.
 */
const N1_AMERICAS_SKUS = [
  sku({
    amountNanos: 16_940_000,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'Spot Preemptible N1 Predefined Instance Core running in Americas',
    group: 'N1Standard',
    regions: ['us-central1', 'us-east1', 'us-west1',],
    usageUnit: 'h',
    usageType: 'Preemptible',
  },),
  sku({
    amountNanos: 2_269_000,
    baseUnit: 'By.s',
    conversionFactor: 3_865_470_566_400,
    description: 'Spot Preemptible N1 Predefined Instance Ram running in Americas',
    group: 'N1Standard',
    regions: ['us-central1', 'us-east1', 'us-west1',],
    usageUnit: 'GiBy.h',
    usageType: 'Preemptible',
  },),
  sku({
    amountNanos: 31_611_000,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'N1 Predefined Instance Core running in Americas',
    group: 'N1Standard',
    regions: ['us-central1', 'us-east1', 'us-west1',],
    usageUnit: 'h',
    usageType: 'OnDemand',
  },),
  sku({
    amountNanos: 4_237_000,
    baseUnit: 'By.s',
    conversionFactor: 3_865_470_566_400,
    description: 'N1 Predefined Instance Ram running in Americas',
    group: 'N1Standard',
    regions: ['us-central1', 'us-east1', 'us-west1',],
    usageUnit: 'GiBy.h',
    usageType: 'OnDemand',
  },),
  sku({
    amountNanos: 45_203_730,
    baseUnit: 's',
    conversionFactor: 3_600,
    description: 'DWS Defined Duration N1 Predefined Core running in Santiago',
    group: 'N1Standard',
    regions: ['southamerica-west1',],
    usageUnit: 'h',
    usageType: 'OnDemand',
  },),
];

/**
 Runs one buyer operation and answers what it threw, or empty text.

 @param run - operation to run

 @returns message text of the thrown value, or empty text

 @example
 ```ts
 const said = await thrownBy(() => readBeamPriceList(...));
 ```
 */
async function thrownBy(run: () => unknown,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return String(error,);
  }
  return '';
}

//endregion Helpers

await describe({
  name: 'provider price list parsing and dated copy',
  concurrency: 1,
  children: [
    it({
      name: 'parses Beam\'s published CPU pricing tiers into spot, shared and performance rates',
      fn: async () => {
        /**
         Parsed rates from the table excerpt.
         */
        const rates = parseBeamPricingMarkdown(BEAM_PRICING_MARKDOWN,);
        expect(rates,).toEqual(FIXTURE_BEAM_RATES,);
        expect(beamPriceUsd({
          memoryGiB: 8,
          prices: fixtureBeamPriceListRead(),
          tier: 'spot',
          vcpus: 4,
        },),).toBeCloseTo(0.036,);
        expect(isBeamTierRatesMap(rates,),).toBe(true,);
        expect(isBeamTierRatesMap({ spot: rates.spot, },),).toBe(false,);
        expect(await thrownBy(() => parseBeamPricingMarkdown('| spot | $0.0063 | nope | $0.036 | x |',),),).toContain('no numeric per-hour prices',);
        expect(await thrownBy(() => parseBeamPricingMarkdown('| spot | $0.0063 | $0.00135 | $0.036 | x |',),),).toContain('holds no shared tier row',);
      },
    },),
    it({
      name: 'gives N1, the only family with a card and nested virtualization, its price under the names Google uses for it',
      fn: async () => {
        /**
         Rates of N1 in every region its rows name.
         */
        const entries = gcloudPriceEntriesFromSkus(N1_AMERICAS_SKUS,);
        /**
         Price list answer built around those entries.
         */
        const prices: GcloudPriceListRead = {
          entries,
          readOn: FIXTURE_PRICE_READ_ON,
          status: 'current',
        };
        for (const [usage, usd,] of [['Preemptible', (4 * 0.01694) + (15 * 0.002269),], ['OnDemand', (4 * 0.031611) + (15 * 0.004237),],] as const) {
          expect(gcloudMachineHourUsd({
            machineType: 'n1-standard-4',
            memoryGiB: 15,
            prices,
            region: 'us-east1',
            usage,
            vcpus: 4,
          },),).toBeCloseTo(usd,);
        }
        expect(typeof gcloudMachineHourUsd({
          machineType: 'n1-standard-4',
          memoryGiB: 15,
          prices,
          region: 'southamerica-west1',
          usage: 'OnDemand',
          vcpus: 4,
        },),).not.toBe('number',);
      },
    },),
    it({
      name: 'normalizes Compute Engine SKU records to hourly rates and ignores other products',
      fn: async () => {
        /**
         Normalized rates from the captured SKU records.
         */
        const entries = gcloudPriceEntriesFromSkus(N4_MONTREAL_SKUS,);
        expect(isGcloudPriceEntries(entries,),).toBe(true,);
        /**
         Price list answer built around those entries.
         */
        const prices: GcloudPriceListRead = {
          entries,
          readOn: FIXTURE_PRICE_READ_ON,
          status: 'current',
        };
        expect(gcloudMachineHourUsd({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'northamerica-northeast1',
          usage: 'Preemptible',
          vcpus: 4,
        },),).toBeCloseTo(0.02964,);
        expect(gcloudMachineHourUsd({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'northamerica-northeast1',
          usage: 'OnDemand',
          vcpus: 4,
        },),).toBeCloseTo(0.168556392,);
        expect(entries,).toHaveLength(4,);
        /**
         The price row built for the same machine type and region.
         */
        const row = gcloudPriceRowOf({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'northamerica-northeast1',
          vcpus: 4,
        },);
        expect(row,).not.toBe(NO_PRICE_ROW,);
        if ((typeof row) === 'symbol')
          throw new Error('expected a price row',);
        expect(row.spotUsdPerHour,).toBeCloseTo(0.02964,);
        expect(row.standardUsdPerHour,).toBeCloseTo(0.168556392,);
        expect(row.readOn,).toBe(FIXTURE_PRICE_READ_ON,);
        expect(row.priceStatus,).toBe('current',);
        expect(gcloudPriceRowOf({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'us-central1',
          vcpus: 4,
        },),).toBe(NO_PRICE_ROW,);
      },
    },),
    it({
      name: 'keeps a stale dated copy with its old read date and names the refresh failure',
      fn: async () => {
        await using dir = await scratchDirectory('mvm-price-stale-',);
        /**
         Fresh dated copies saved now, then aged by a clock a day later.
         */
        await readBeamPriceList({
          dir: dir.path,
          fetchText: async function text() {
            return BEAM_PRICING_MARKDOWN;
          },
          now: new Date('2026-12-18T12:00:00-05:00',),
        },);
        /**
         Read a day later with a failing refresh.
         */
        const stale = await readBeamPriceList({
          dir: dir.path,
          fetchText: async function text() {
            throw new Error('network down');
          },
          now: new Date('2026-12-20T12:00:00-05:00',),
        },);
        expect(stale.status,).toBe('stale',);
        expect(stale.readOn,).toBe('2026-12-18',);
        expect(stale.entries,).toEqual(FIXTURE_BEAM_RATES,);
        expect(stale.reason,).toContain('network down',);
      },
    },),
    it({
      name: 'names the missing Cloud Billing OAuth scope and the unpriced machine when Google refuses the price list',
      fn: async ctx => {
        ctx.sinon.stub(globalThis, 'fetch',)
          .resolves(new Response(
            JSON.stringify({
              error: {
                code: 403,
                details: [{ reason: 'ACCESS_TOKEN_SCOPE_INSUFFICIENT', },],
                message: 'Request had insufficient authentication scopes.',
                status: 'PERMISSION_DENIED',
              },
            },),
            { status: 403, },
          ),);
        /**
         Stand-in for Google's insufficient-scope refusal, built from the Google API
         error shape and its reason code; no real capture is claimed.
         */
        const said = await thrownBy(() => fetchGcloudSkuPage({
          pageToken: '',
          token: 'stand-in token',
        },),);
        expect(said,).toContain(
          'the account is missing the OAuth scope https://www.googleapis.com/auth/cloud-billing.readonly',
        );
        expect(said,).toContain('the machine runs without a price',);
        expect(said,).toContain('Request had insufficient authentication scopes.',);
      },
    },),
    it({
      name: 'keeps Google\'s refusal words and names the scope when the price list is refused for another reason',
      fn: async ctx => {
        ctx.sinon.stub(globalThis, 'fetch',)
          .resolves(new Response(
            JSON.stringify({
              error: {
                code: 403,
                message: 'Cloud Billing API has not been used in project before or it is disabled.',
                status: 'PERMISSION_DENIED',
              },
            },),
            { status: 403, },
          ),);
        /**
         Stand-in for a disabled Cloud Billing API refusal, built from the Google API
         error shape; no real capture is claimed.
         */
        const said = await thrownBy(() => fetchGcloudSkuPage({
          pageToken: '',
          token: 'stand-in token',
        },),);
        expect(said,).toContain(
          'Cloud Billing API has not been used in project before or it is disabled.',
        );
        expect(said,).toContain('https://www.googleapis.com/auth/cloud-billing.readonly',);
        expect(said,).toContain('the machine runs without a price',);
      },
    },),
    it({
      name: 'names an unavailable price list when neither a dated copy nor a refresh answers',
      fn: async () => {
        await using dir = await scratchDirectory('mvm-price-missing-',);
        /**
         Google Cloud read against an empty folder with a failing catalog fetch.
         */
        const unavailable = await readGcloudPriceList({
          dir: dir.path,
          fetchEntries: async function entries() {
            throw new Error('catalog refused');
          },
          now: new Date('2026-12-19T12:00:00-05:00',),
        },);
        expect(unavailable.status,).toBe('unavailable',);
        expect(unavailable.entries,).toBeUndefined();
        expect(unavailable.reason,).toContain('catalog refused',);
        expect(unavailable.reason,).toContain('none kept yet',);
        expect(unavailable.reason,).not.toContain('ENOENT',);
        expect(unavailable.reason,).not.toContain(dir.path,);
      },
    },),
    it({
      name: 'refreshes a dated copy on a successful read and reuses it while it is fresh',
      fn: async () => {
        await using dir = await scratchDirectory('mvm-price-refresh-',);
        /**
         Whether the fetch ran.
         */
        const state = { calls: 0, };
        /**
         First read fills the dated copy.
         */
        const first = await readBeamPriceList({
          dir: dir.path,
          fetchText: async function text() {
            state.calls += 1;
            return BEAM_PRICING_MARKDOWN;
          },
          now: new Date('2026-12-19T12:00:00-05:00',),
        },);
        expect(first.status,).toBe('current',);
        expect(first.source,).toBe('live',);
        expect(first.readOn,).toBe('2026-12-19',);
        /**
         Parsed copy written to disk.
         */
        const saved = JSON.parse(await readFile(join(dir.path, 'beam.json',), 'utf8',),) as {
          readonly entries: unknown;
          readonly readOn: string;
        };
        expect(saved.readOn,).toBe('2026-12-19',);
        expect(saved.entries,).toEqual(FIXTURE_BEAM_RATES,);
        /**
         Second read the same day uses the fresh copy without fetching.
         */
        const second = await readBeamPriceList({
          dir: dir.path,
          fetchText: async function text() {
            state.calls += 1;
            return BEAM_PRICING_MARKDOWN;
          },
          now: new Date('2026-12-19T21:00:00-05:00',),
        },);
        expect(second.status,).toBe('current',);
        expect(second.source,).toBe('dated-copy',);
        expect(state.calls,).toBe(1,);
      },
    },),
    it({
      name: 'names the price list clause and its stale or unavailable fallback',
      fn: async () => {
        expect(gcloudPriceListClause({
          readOn: '2026-12-19',
          status: 'current',
        },),).toBe('Google Cloud price list read on 2026-12-19',);
        expect(gcloudPriceListClause({
          readOn: '2026-12-18',
          reason: 'refresh failed: offline',
          status: 'stale',
        },),).toContain('stale Google Cloud price list dated 2026-12-18',);
        expect(gcloudPriceListClause({
          reason: 'catalog refused',
          status: 'unavailable',
        },),).toContain('catalog refused',);
        expect(gcloudPriceListInfoOf(fixtureGcloudPriceListRead(),).readOn,).toBe(FIXTURE_PRICE_READ_ON,);
      },
    },),
  ],
},);

//region Scratch folder

/**
 A disposable folder under the test scratch root, removed when its scope ends.

 @param prefix - folder name prefix

 @returns folder path and async disposable

 @example
 ```ts
 await using dir = await scratchDirectory('mvm-price-');
 ```
 */
async function scratchDirectory(prefix: string,): Promise<AsyncDisposable & { readonly path: string; }> {
  /**
   Folder path created for this case.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    prefix,
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { force: true, recursive: true, },
      );
    },
  };
}

//endregion Scratch folder
