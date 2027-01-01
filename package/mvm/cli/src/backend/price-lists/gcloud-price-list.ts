/**
 Google Cloud Compute Engine prices, read from the Cloud Billing Catalog API's
 Compute Engine SKUs (`6F81-5844-456A`) or from a dated copy of the normalized
 rows, and lookup of one machine type's hourly rate.

 The catalog prices CPU by family and region and RAM by family and region
 separately, so a machine type's hourly rate is its family's CPU rate times its
 vCPUs plus its family's RAM rate times its GiB, for the spot (`Preemptible`) or
 standard (`OnDemand`) usage type.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readDatedPriceList, } from './dated-price-copy.ts';
import {
  GCLOUD_BILLING_CATALOG_URL,
  GCLOUD_PRICE_LIST_NAME,
  type GcloudPriceEntries,
  type GcloudPriceListRead,
} from './gcloud-price-list-types.ts';
import {
  gcloudPriceEntriesFromSkus,
  isGcloudPriceEntries,
} from './gcloud-price-list-sku.ts';
import {
  NO_PRICE_RATE,
  PRICE_FETCH_TIMEOUT_MS,
} from './price-list-types.ts';
import { isRecord, } from '../plain-record.ts';
import { runGcloud, } from '../gcloud-command-runner.ts';
import {
  FORBIDDEN_STATUS,
  UNAUTHORIZED_STATUS,
} from '../gcloud/gcloud-https-requests.ts';

export * from './gcloud-price-list-types.ts';
export {
  gcloudPriceEntriesFromSkus,
  isGcloudPriceEntries,
} from './gcloud-price-list-sku.ts';

//region Constants

/**
 Rows fetched per Cloud Billing Catalog page, the API's documented page limit.
 */
const BILLING_CATALOG_PAGE_SIZE: string = '5000';

/**
 OAuth scope Google requires for reading the Cloud Billing Catalog, the least
 of the three it accepts.

 https://cloud.google.com/billing/docs/reference/rest/v1/services.skus/list#Authorization-scopes
 */
const CLOUD_BILLING_READ_SCOPE: string = 'https://www.googleapis.com/auth/cloud-billing.readonly';

/**
 HTTP answers that refuse the login itself: none accepted, and one without the right.
 */
const LOGIN_REFUSED_STATUSES: ReadonlySet<number> = new Set([
  UNAUTHORIZED_STATUS,
  FORBIDDEN_STATUS,
],);

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Reading the catalog

/**
 Reads Google's own words from a Cloud Billing Catalog refusal body.

 @param inBody - response body of the refusal

 @returns the error message when the body carries one, else the trimmed body

 @example
 ```ts
 refusalWords('{"error":{"message":"Request had insufficient authentication scopes."}}');
 ```
 */
function refusalWords(inBody: string,): string {
  try {
    /**
     Parsed refusal body.
     */
    const parsed: unknown = JSON.parse(inBody,);
    if (isRecord(parsed,) && isRecord(parsed.error,)) {
      /**
       Message the refusal carries, when it carries one.
       */
      const { message, } = parsed.error;
      if (((typeof message) === 'string') && (message !== ''))
        return message;
    }
  }
  catch (error: unknown) {
    l.debug(`the Cloud Billing Catalog refusal body was not JSON: ${caughtValueText(error,)}`,);
  }
  return inBody.trim();
}

/**
 Reads one page of the Compute Engine SKU list with the `gcloud` login's own
 access token, without logging or saving the token.

 @param token - OAuth access token `gcloud auth print-access-token` printed

 @param pageToken - page token from the previous page, or empty for the first page

 @returns the page's `skus` array and `nextPageToken`

 @throws Error when the API refuses or times out

 @example
 ```ts
 const page = await fetchGcloudSkuPage({ pageToken: '', token });
 ```
 */
export async function fetchGcloudSkuPage({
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
  const url = new URL(GCLOUD_BILLING_CATALOG_URL,);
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
    /**
     Google's refusal body.
     */
    const inBody = await response.text();
    /**
     Google's own refusal words.
     */
    const words = refusalWords(inBody,);
    /**
     Whether the refusal names an OAuth token missing a required scope.
     */
    const scopeMissing = words.toLowerCase()
      .includes('insufficient authentication scopes',)
      || inBody.includes('ACCESS_TOKEN_SCOPE_INSUFFICIENT',);
    /**
     Statement of the missing or required right and the unpriced machine.
     */
    const right = scopeMissing
      ? `the account is missing the OAuth scope ${CLOUD_BILLING_READ_SCOPE}`
      : `reading prices needs the OAuth scope ${CLOUD_BILLING_READ_SCOPE} and the Cloud Billing API switched on in the login's project`;
    /**
     What happened: a login Google does not accept, or any other failed answer.
     */
    const happened = LOGIN_REFUSED_STATUSES.has(response.status,)
      ? `the Cloud Billing Catalog refused this login: ${right}`
      : 'the Cloud Billing Catalog did not answer with Compute Engine SKUs';
    throw new Error(
      `${happened}, so the machine runs without a price (HTTP ${String(response.status,)}${(words === '') ? '' : `: ${words}`})`,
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
 Reads an access token from the `gcloud` login for one read-only catalog call.

 @returns the trimmed access token

 @throws Error when `gcloud auth print-access-token` fails or prints nothing

 @example
 ```ts
 const token = await gcloudAccessToken();
 ```
 */
export async function gcloudAccessToken(): Promise<string> {
  /**
   What `gcloud auth print-access-token` answered.
   */
  const answer = await runGcloud({
    args: [
      'auth',
      'print-access-token',
    ],
    deadlineMs: PRICE_FETCH_TIMEOUT_MS,
    formatJson: false,
  },);
  if (answer.timedOut) {
    throw new Error('gcloud auth print-access-token did not finish before its deadline',);
  }
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    throw new Error(
      `gcloud auth print-access-token exited ${String(answer.status,)}; run gcloud auth login and try again`,
    );
  }
  /**
   Trimmed token text, never logged.
   */
  const token = answer.stdout
    .trim();
  if (token === '')
    throw new Error('gcloud auth print-access-token printed no token',);
  return token;
}

/**
 Fetches the whole Compute Engine SKU list and parses its normalized rates.

 @returns normalized rates from the live catalog

 @throws Error when the token read, catalog request or response parsing fails

 @example
 ```ts
 const rates = await fetchGcloudPriceEntries();
 ```
 */
async function fetchGcloudPriceEntries(): Promise<GcloudPriceEntries> {
  /**
   Access token from the gcloud login, held only for these requests.
   */
  const token = await gcloudAccessToken();
  /**
   SKUs collected across the catalog's pages.
   */
  const skus: unknown[] = [];
  /**
   Page token for the next request, empty when no page is left.
   */
  const pageToken = { next: '', };
  for (;;) {
    /**
     One catalog page.
     */
    // oxlint-disable-next-line no-await-in-loop -- the catalog pages follow one nextPageToken chain
    const page = await fetchGcloudSkuPage({
      pageToken: pageToken.next,
      token,
    },);
    skus.push(...page.skus,);
    if (page.nextPageToken === '')
      break;
    pageToken.next = page.nextPageToken;
  }
  return gcloudPriceEntriesFromSkus(skus,);
}

/**
 Reads Compute Engine prices from the dated copy or from the Cloud Billing
 Catalog API when the copy is missing or stale.

 @param dir - dated price-list folder, or the configured one when omitted

 @param now - moment of this read

 @param fetchEntries - reads and parses the live catalog, replaceable in tests

 @returns current rates, stale rates with their old read date, or the unavailable reason

 @example
 ```ts
 const prices = await readGcloudPriceList();
 ```
 */
export async function readGcloudPriceList({
  dir,
  fetchEntries = fetchGcloudPriceEntries,
  now,
}: {
  readonly dir?: string;
  readonly fetchEntries?: () => Promise<GcloudPriceEntries>;
  readonly now?: Date;
} = {},): Promise<GcloudPriceListRead> {
  return await readDatedPriceList({
    ...((dir === undefined) ? {} : { dir, }),
    fetchEntries: async function fetchRates(): Promise<GcloudPriceEntries> {
      return await fetchEntries();
    },
    isEntries: isGcloudPriceEntries,
    name: GCLOUD_PRICE_LIST_NAME,
    ...((now === undefined) ? {} : { now, }),
    source: GCLOUD_BILLING_CATALOG_URL,
  },);
}

//endregion Reading the catalog

//region Rate lookup

/**
 Finds the hourly rate of one graphics card in one region and usage.

 @param prices - Google Cloud price list answer

 @param accelerator - accelerator type name, such as `nvidia-tesla-t4`

 @param region - Compute Engine region

 @param usage - catalog usage type

 @returns USD per hour of one card, or {@link NO_PRICE_RATE} when the list has no such rate

 @example
 ```ts
 gcloudGraphicsCardHourUsd({ accelerator: 'nvidia-tesla-t4', prices, region: 'us-central1', usage: 'Preemptible' });
 ```
 */
export function gcloudGraphicsCardHourUsd({
  accelerator,
  prices,
  region,
  usage,
}: {
  readonly accelerator: string;
  readonly prices: GcloudPriceListRead;
  readonly region: string;
  readonly usage: 'OnDemand' | 'Preemptible';
},): number | typeof NO_PRICE_RATE {
  return gcloudRateUsd({
    family: accelerator,
    prices,
    region,
    resource: 'GPU',
    usage,
  },);
}

/**
 Finds the normalized rate for one family, region, resource and usage.

 @param prices - Google Cloud price list answer

 @param family - lower-case machine family token, such as `n4`

 @param region - Compute Engine region

 @param resource - CPU or RAM rate

 @param usage - catalog usage type

 @returns USD per hour, or {@link NO_PRICE_RATE} when the list has no such rate

 @example
 ```ts
 gcloudRateUsd({ family: 'n4', prices, region: 'northamerica-northeast1', resource: 'CPU', usage: 'Preemptible' });
 ```
 */
export function gcloudRateUsd({
  family,
  prices,
  region,
  resource,
  usage,
}: {
  readonly family: string;
  readonly prices: GcloudPriceListRead;
  readonly region: string;
  readonly resource: 'CPU' | 'GPU' | 'RAM';
  readonly usage: 'OnDemand' | 'Preemptible';
},): number | typeof NO_PRICE_RATE {
  if (prices.entries === undefined)
    return NO_PRICE_RATE;
  /**
   Matching normalized rate row, when one exists.
   */
  const entry = prices.entries
    .find(function sameRate(candidate,) {
      return (candidate.family === family) && (candidate.region === region)
        && (candidate.resource === resource)
        && (candidate.usage === usage);
    },);
  return entry?.usdPerHour ?? NO_PRICE_RATE;
}

/**
 Computes one machine type's hourly rate for one region and usage type from the
 catalog rates.

 @param prices - Google Cloud price list answer

 @param machineType - predefined Compute Engine machine type

 @param vcpus - virtual CPUs the type has

 @param memoryGiB - memory the type has

 @param region - Compute Engine region

 @param usage - catalog usage type

 @returns USD per hour, or {@link NO_PRICE_RATE} when either CPU or RAM rate is missing

 @example
 ```ts
 gcloudMachineHourUsd({ machineType: 'n4-highcpu-4', memoryGiB: 8, prices, region: 'northamerica-northeast1', usage: 'Preemptible', vcpus: 4 }); // 0.02964
 ```
 */
export function gcloudMachineHourUsd({
  machineType,
  memoryGiB,
  prices,
  region,
  usage,
  vcpus,
}: {
  readonly machineType: string;
  readonly memoryGiB: number;
  readonly prices: GcloudPriceListRead;
  readonly region: string;
  readonly usage: 'OnDemand' | 'Preemptible';
  readonly vcpus: number;
},): number | typeof NO_PRICE_RATE {
  /**
   Family token before the first hyphen, lower-cased.
   */
  const dash = machineType.indexOf('-',);
  if (dash <= 0)
    return NO_PRICE_RATE;
  /**
   Lower-case family token.
   */
  const family = machineType.slice(
    0,
    dash,
  )
    .toLowerCase();
  /**
   CPU rate of this family in this region and usage.
   */
  const cpu = gcloudRateUsd({
    family,
    prices,
    region,
    resource: 'CPU',
    usage,
  },);
  /**
   RAM rate of this family in this region and usage.
   */
  const ram = gcloudRateUsd({
    family,
    prices,
    region,
    resource: 'RAM',
    usage,
  },);
  if ((cpu === NO_PRICE_RATE) || (ram === NO_PRICE_RATE))
    return NO_PRICE_RATE;
  return (cpu * vcpus) + (ram * memoryGiB);
}

//endregion Rate lookup

export { priceListsDir, } from './dated-price-copy.ts';
