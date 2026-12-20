/**
 Google Cloud Run Jobs prices, read from the Cloud Billing Catalog API's Cloud
 Run SKUs (`152E-C115-5142`) or from a dated copy of the normalized rows, and
 lookup of one job's hourly rate.

 The catalog prices Cloud Run Jobs CPU per vCPU-second and memory per GiB-second
 for each region. A job is billed for the whole lifetime of every instance it
 starts, with a minimum of one minute; the hourly rate this module computes is
 the billable rate while an instance runs.

 @module
 */

import { readDatedPriceList, } from './dated-price-copy.ts';
import {
  gcloudAccessToken,
} from './gcloud-price-list.ts';
import {
  NO_PRICE_RATE,
  PRICE_FETCH_TIMEOUT_MS,
  type PriceListRead,
} from './price-list-types.ts';
import { isRecord, } from '../gcloud/record-fields.ts';

//region Constants

/**
 Cloud Run's service identifier in the Cloud Billing Catalog API.
 */
export const CLOUDRUN_BILLING_SERVICE_ID: string = '152E-C115-5142';

/**
 Base URL of the Cloud Billing Catalog SKU list for Cloud Run.
 */
export const CLOUDRUN_BILLING_CATALOG_URL: string =
  `https://cloudbilling.googleapis.com/v1/services/${CLOUDRUN_BILLING_SERVICE_ID}/skus`;

/**
 File name stem of Cloud Run's dated price copy.
 */
export const CLOUDRUN_PRICE_LIST_NAME: string = 'gcloud-run';

/**
 Rows fetched per Cloud Billing Catalog page, the API's documented page limit.
 */
const BILLING_CATALOG_PAGE_SIZE: string = '5000';

/**
 Seconds in one hour, the unit rates are normalized to.
 */
const SECONDS_PER_HOUR: number = 3_600;

/**
 Bytes in one gibibyte.
 */
const BYTES_IN_GIBIBYTE: number = 1_073_741_824;

/**
 Nano units in one currency unit.
 */
const NANOS_PER_UNIT: number = 1_000_000_000;

/**
 Description prefix marking a Cloud Run Jobs CPU SKU.
 */
const JOBS_CPU_PREFIX: string = 'Jobs CPU in ';

/**
 Description prefix marking a Cloud Run Jobs memory SKU.
 */
const JOBS_MEMORY_PREFIX: string = 'Jobs Memory in ';

/**
 Sentinel returned when a SKU description names neither a Jobs CPU nor a Jobs
 memory row.
 */
const NO_DESCRIBED_SKU: unique symbol = Symbol('returned when a SKU description names no Cloud Run Jobs row',);

//endregion Constants

//region Types

/**
 One normalized Cloud Run Jobs rate: one region, one resource.

 @example
 ```ts
 const rate: CloudRunRateEntry = { region: 'us-central1', resource: 'CPU', usdPerHour: 0.0648 };
 ```
 */
export type CloudRunRateEntry = {
  /**
   Cloud Run region name.
   */
  readonly region: string;
  /**
   Resource the rate prices: one vCPU or one gibibyte of memory.
   */
  readonly resource: 'CPU' | 'RAM';
  /**
   USD per vCPU-hour or per GiB-hour, excluding tax.
   */
  readonly usdPerHour: number;
};

/**
 Normalized Cloud Run Jobs rates read from the catalog or dated copy.
 */
export type CloudRunPriceEntries = readonly CloudRunRateEntry[];

/**
 What Cloud Run's price list reader answers.
 */
export type CloudRunPriceListRead = PriceListRead<CloudRunPriceEntries>;

//endregion Types

//region Parsing

/**
 Reads one catalog Money amount into USD.

 @param value - candidate Money record

 @returns USD amount, or {@link NO_PRICE_RATE} when no finite amount is present

 @example
 ```ts
 moneyUsd({ currencyCode: 'USD', nanos: 18_000, units: '0' }); // 0.000018
 ```
 */
function moneyUsd(value: unknown,): number | typeof NO_PRICE_RATE {
  if (!isRecord(value,))
    return NO_PRICE_RATE;
  if (value.currencyCode !== 'USD')
    return NO_PRICE_RATE;
  /**
   Whole currency units, absent when the catalog carries none.
   */
  const units = (value.units === undefined) ? 0 : Number(value.units,);
  /**
   Nano units, absent when the catalog carries none.
   */
  const nanos = (value.nanos === undefined) ? 0 : Number(value.nanos,);
  if ((!Number.isFinite(units,)) || (!Number.isFinite(nanos,)))
    return NO_PRICE_RATE;
  return units + (nanos / NANOS_PER_UNIT);
}

/**
 Reads the latest pricing expression of one SKU and normalizes its first
 tiered rate to an hourly USD rate for the resource it prices.

 @param sku - catalog SKU record

 @param resource - CPU or RAM

 @returns USD per hour, or {@link NO_PRICE_RATE} when the SKU carries no usable rate

 @example
 ```ts
 const rate = hourlyRateOfSku({ resource: 'CPU', sku });
 ```
 */
function hourlyRateOfSku({
  resource,
  sku,
}: {
  readonly resource: 'CPU' | 'RAM';
  readonly sku: Record<string, unknown>;
},): number | typeof NO_PRICE_RATE {
  if (!Array.isArray(sku.pricingInfo,))
    return NO_PRICE_RATE;
  /**
   Pricing entry with the latest effective time.
   */
  const latest = sku.pricingInfo
    .reduce<unknown>(
    function later(
      best,
      entry,
    ) {
      if (!isRecord(entry,))
        return best;
      if (!isRecord(best,))
        return entry;
      /**
       Effective time of this entry.
       */
      const time = (typeof entry.effectiveTime) === 'string' ? entry.effectiveTime : '';
      /**
       Effective time of the entry kept so far.
       */
      const bestTime = (typeof best.effectiveTime) === 'string' ? best.effectiveTime : '';
      return (time >= bestTime) ? entry : best;
    },
    NO_PRICE_RATE,
    );
  if ((!isRecord(latest,)) || (!isRecord(latest.pricingExpression,)))
    return NO_PRICE_RATE;
  /**
   Pricing expression of that entry.
   */
  const expression = latest.pricingExpression;
  if (!Array.isArray(expression.tieredRates,))
    return NO_PRICE_RATE;
  /**
   First tiered rate, whose start usage amount is lowest.
   */
  const first = expression.tieredRates
    .reduce<unknown>(
    function earlier(
      best,
      tier,
    ) {
      if (!isRecord(tier,))
        return best;
      if (!isRecord(best,))
        return tier;
      /**
       Start amount of this tier.
       */
      const start = Number(tier.startUsageAmount ?? 0,);
      /**
       Start amount of the tier kept so far.
       */
      const bestStart = Number(best.startUsageAmount ?? 0,);
      return (start < bestStart) ? tier : best;
    },
    NO_PRICE_RATE,
    );
  if (!isRecord(first,))
    return NO_PRICE_RATE;
  /**
   Unit price of that tier in USD.
   */
  const amount = moneyUsd(first.unitPrice,);
  if (amount === NO_PRICE_RATE)
    return NO_PRICE_RATE;
  /**
   Conversion factor from one usage unit to the base unit.
   */
  const factor = Number(expression.baseUnitConversionFactor ?? 0,);
  /**
   Usage unit the catalog states its price in.
   */
  const usageUnit = (typeof expression.usageUnit) === 'string' ? expression.usageUnit : '';
  /**
   Base unit the conversion factor counts.
   */
  const baseUnit = (typeof expression.baseUnit) === 'string' ? expression.baseUnit : '';
  if (resource === 'CPU') {
    if ((baseUnit === 's') && (factor > 0))
      return amount * (SECONDS_PER_HOUR / factor);
    return (usageUnit === 'h') ? amount : NO_PRICE_RATE;
  }
  if ((baseUnit === 'By.s') && (factor > 0))
    return amount * ((BYTES_IN_GIBIBYTE * SECONDS_PER_HOUR) / factor);
  return (usageUnit === 'GiBy.h') ? amount : NO_PRICE_RATE;
}

/**
 Parses Cloud Run Catalog SKU records into normalized hourly rates.

 @param skus - `skus` array from a Cloud Billing Catalog answer

 @returns every usable rate, with duplicate region/resource pairs collapsed

 @example
 ```ts
 const rates = cloudRunPriceEntriesFromSkus([sku]);
 ```
 */
export function cloudRunPriceEntriesFromSkus(
  skus: readonly unknown[],
): CloudRunPriceEntries {
  /**
   Rates collected so far, keyed by region and resource.
   */
  const collected = new Map<string, CloudRunRateEntry>();
  for (const sku of skus) {
    if (!isRecord(sku,))
      continue;
    if (!isRecord(sku.category,))
      continue;
    if (sku.category
      .usageType
      !== 'OnDemand')
      continue;
    if ((typeof sku.description) !== 'string')
      continue;
    /**
     Resource kind and region the description names, or the sentinel.
     */
    const described: {
      readonly region: string;
      readonly resource: 'CPU' | 'RAM'
    } | typeof NO_DESCRIBED_SKU =
      sku.description
        .startsWith(JOBS_CPU_PREFIX,)
        ? {
          region: sku.description
            .slice(JOBS_CPU_PREFIX.length,)
            .trim(),
          resource: 'CPU',
        }
        : sku.description
          .startsWith(JOBS_MEMORY_PREFIX,)
          ? {
            region: sku.description
              .slice(JOBS_MEMORY_PREFIX.length,)
              .trim(),
            resource: 'RAM',
          }
          : NO_DESCRIBED_SKU;
    if (described === NO_DESCRIBED_SKU)
      continue;
    if (described.region === '')
      continue;
    /**
     Hourly rate of this SKU.
     */
    const usdPerHour = hourlyRateOfSku({
      resource: described.resource,
      sku,
    },);
    if (usdPerHour === NO_PRICE_RATE)
      continue;
    collected.set(
      `${described.region}/${described.resource}`,
      {
        region: described.region,
        resource: described.resource,
        usdPerHour,
      },
    );
  }
  return [...collected.values(),];
}

/**
 Whether a parsed value is every Cloud Run rate row.

 @param value - parsed cache entries

 @returns whether each entry has a region, a resource and a finite rate

 @example
 ```ts
 isCloudRunPriceEntries(rates); // true
 ```
 */
export function isCloudRunPriceEntries(value: unknown,): value is CloudRunPriceEntries {
  if (!Array.isArray(value,))
    return false;
  for (const entry of value) {
    if (!isRecord(entry,))
      return false;
    if ((typeof entry.region) !== 'string')
      return false;
    if ((entry.resource !== 'CPU') && (entry.resource !== 'RAM'))
      return false;
    if (((typeof entry.usdPerHour) !== 'number') || (!Number.isFinite(entry.usdPerHour,)))
      return false;
  }
  return true;
}

//endregion Parsing

//region Reading

/**
 Reads one page of the Cloud Run SKU list with the gcloud login's access token.

 @param token - OAuth access token

 @param pageToken - page token from the previous page, or empty for the first

 @returns the page's skus and nextPageToken

 @throws Error when the API refuses or times out

 @example
 ```ts
 const page = await fetchCloudRunSkuPage({ pageToken: '', token });
 ```
 */
async function fetchCloudRunSkuPage({
  pageToken,
  token,
}: {
  readonly pageToken: string;
  readonly token: string;
},): Promise<{
  readonly nextPageToken: string;
  readonly skus: readonly unknown[];
}> {
  /**
   URL of this page with the currency and page size selected.
   */
  const url = new URL(CLOUDRUN_BILLING_CATALOG_URL,);
  url.searchParams
    .set(
    'currencyCode',
    'USD',
    );
  url.searchParams
    .set(
    'pageSize',
    BILLING_CATALOG_PAGE_SIZE,
    );
  if (pageToken !== '')
    url.searchParams
      .set(
      'pageToken',
      pageToken,
      );
  /**
   Response of this page request.
   */
  const response = await fetch(
    url,
    {
      headers: { Authorization: `Bearer ${token}`, },
      signal: AbortSignal.timeout(PRICE_FETCH_TIMEOUT_MS,),
    },
  );
  if (!response.ok) {
    throw new Error(
      `the Cloud Billing Catalog answered HTTP ${String(response.status,)} for Cloud Run SKUs`,
    );
  }
  /**
   Parsed JSON body of the page.
   */
  const body: unknown = await response.json();
  if ((!isRecord(body,)) || (!Array.isArray(body.skus)))
    throw new Error('the Cloud Billing Catalog answered no skus array',);
  return {
    nextPageToken: ((typeof body.nextPageToken) === 'string') ? body.nextPageToken : '',
    skus: body.skus,
  };
}

/**
 Fetches the whole Cloud Run SKU list and parses its normalized rates.

 @returns normalized rates from the live catalog

 @throws Error when the token read, catalog request or response parsing fails

 @example
 ```ts
 const rates = await fetchCloudRunPriceEntries();
 ```
 */
async function fetchCloudRunPriceEntries(): Promise<CloudRunPriceEntries> {
  /**
   Access token from the gcloud login, held only for these requests.
   */
  const token = await gcloudAccessToken();
  /**
   SKUs collected across the catalog's pages.
   */
  const skus: unknown[] = [];
  /**
   Page token for the next request.
   */
  const pageToken = { next: '', };
  for (;;) {
    // oxlint-disable-next-line no-await-in-loop -- the catalog pages follow one nextPageToken chain
    const page = await fetchCloudRunSkuPage({
      pageToken: pageToken.next,
      token,
    },);
    skus.push(...page.skus,);
    if (page.nextPageToken === '')
      break;
    pageToken.next = page.nextPageToken;
  }
  return cloudRunPriceEntriesFromSkus(skus,);
}

/**
 Reads Cloud Run prices from the dated copy or from the Cloud Billing Catalog
 API when the copy is missing or stale.

 @param dir - dated price-list folder, or the configured one when omitted

 @param now - moment of this read

 @param fetchEntries - reads and parses the live catalog, replaceable in tests

 @returns current rates, stale rates with their old read date, or the unavailable reason

 @example
 ```ts
 const prices = await readCloudRunPriceList();
 ```
 */
export async function readCloudRunPriceList({
  dir,
  fetchEntries = fetchCloudRunPriceEntries,
  now,
}: {
  readonly dir?: string;
  readonly fetchEntries?: () => Promise<CloudRunPriceEntries>;
  readonly now?: Date;
} = {},): Promise<CloudRunPriceListRead> {
  return await readDatedPriceList({
    ...((dir === undefined) ? {} : { dir, }),
    fetchEntries: async function fetchRates(): Promise<CloudRunPriceEntries> {
      return await fetchEntries();
    },
    isEntries: isCloudRunPriceEntries,
    name: CLOUDRUN_PRICE_LIST_NAME,
    ...((now === undefined) ? {} : { now, }),
    source: CLOUDRUN_BILLING_CATALOG_URL,
  },);
}

//endregion Reading

//region Rate lookup

/**
 Finds one normalized Cloud Run rate for a region and resource.

 @param prices - Cloud Run price list answer

 @param region - Cloud Run region

 @param resource - CPU or RAM

 @returns USD per hour, or {@link NO_PRICE_RATE} when the list holds none

 @example
 ```ts
 cloudRunRateUsd({ prices, region: 'us-central1', resource: 'CPU' });
 ```
 */
export function cloudRunRateUsd({
  prices,
  region,
  resource,
}: {
  readonly prices: CloudRunPriceListRead;
  readonly region: string;
  readonly resource: 'CPU' | 'RAM';
},): number | typeof NO_PRICE_RATE {
  if (prices.entries === undefined)
    return NO_PRICE_RATE;
  /**
   Matching rate row, when one exists.
   */
  const entry = prices.entries
    .find(function sameRate(candidate,) {
      return (candidate.region === region) && (candidate.resource === resource);
    },);
  return entry?.usdPerHour ?? NO_PRICE_RATE;
}

/**
 Computes one Cloud Run job's hourly rate for one region from the catalog rates.

 @param prices - Cloud Run price list answer

 @param region - Cloud Run region

 @param vcpus - vCPUs the job is given

 @param memoryGiB - memory the job is given, in gibibytes

 @returns USD per hour, or {@link NO_PRICE_RATE} when either rate is missing

 @example
 ```ts
 cloudRunJobHourUsd({ memoryGiB: 1, prices, region: 'us-central1', vcpus: 4 });
 ```
 */
export function cloudRunJobHourUsd({
  memoryGiB,
  prices,
  region,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly prices: CloudRunPriceListRead;
  readonly region: string;
  readonly vcpus: number;
},): number | typeof NO_PRICE_RATE {
  /**
   CPU rate of this region.
   */
  const cpu = cloudRunRateUsd({
    prices,
    region,
    resource: 'CPU',
  },);
  /**
   Memory rate of this region.
   */
  const ram = cloudRunRateUsd({
    prices,
    region,
    resource: 'RAM',
  },);
  if ((cpu === NO_PRICE_RATE) || (ram === NO_PRICE_RATE))
    return NO_PRICE_RATE;
  return (cpu * vcpus) + (ram * memoryGiB);
}

//endregion Rate lookup
