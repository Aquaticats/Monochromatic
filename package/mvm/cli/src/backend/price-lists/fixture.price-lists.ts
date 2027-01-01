/**
 Stand-in dated price lists for tests: Beam's published tier rates and the
 Compute Engine catalog rates for the families and regions the test worlds use.

 The Beam rates are the rows of `https://www.beam.cloud/pricing.md`'s CPU pricing
 tiers table as read on 2026-12-19. The Google Cloud rates are normalized from
 the Cloud Billing Catalog API's Compute Engine SKUs
 (`services/6F81-5844-456A/skus`) response read on 2026-12-19T21:43-05:00; the
 sample rows were copied from that response and no test claim about the live
 service rests on them. Tests inject these as stand-ins or write them into a
 disposable sandbox's dated price-copy folder.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BEAM_PRICE_LIST_NAME,
  BEAM_PRICE_LIST_URL,
  type BeamPriceListRead,
  type BeamTierRatesMap,
} from './beam-price-list.ts';
import {
  CLOUDRUN_BILLING_CATALOG_URL,
  CLOUDRUN_PRICE_LIST_NAME,
  type CloudRunPriceEntries,
  type CloudRunPriceListRead,
} from './cloudrun-price-list.ts';
import {
  GCLOUD_BILLING_CATALOG_URL,
  GCLOUD_PRICE_LIST_NAME,
  type GcloudPriceEntries,
  type GcloudPriceListRead,
} from './gcloud-price-list-types.ts';
import type { PriceListStatus, } from './price-list-types.ts';

//region Fixtures

/**
 Calendar day the stand-in price lists carry as their read date.
 */
export const FIXTURE_PRICE_READ_ON: string = '2026-12-19';

/**
 Stand-in Beam published tier rates, from Beam's pricing.md CPU pricing tiers
 table read on 2026-12-19.
 */
export const FIXTURE_BEAM_RATES: BeamTierRatesMap = {
  performance: {
    cpuPerHour: 0.05,
    memoryGiBHour: 0.01,
  },
  shared: {
    cpuPerHour: 0.011,
    memoryGiBHour: 0.0055,
  },
  spot: {
    cpuPerHour: 0.0063,
    memoryGiBHour: 0.00135,
  },
};

/**
 Stand-in Cloud Run Jobs CPU and RAM rates, normalized from the Cloud Billing
 Catalog API's Cloud Run SKUs (`services/152E-C115-5142/skus`) response read on
 2026-12-20T03:xx-05:00; the rows were copied from that response and no test
 claim about the live service rests on them.
 */
export const FIXTURE_CLOUDRUN_RATES: CloudRunPriceEntries = [
  {
    region: 'europe-west1',
    resource: 'CPU',
    usdPerHour: 0.0648,
  },
  {
    region: 'europe-west1',
    resource: 'RAM',
    usdPerHour: 0.0072,
  },
  {
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usdPerHour: 0.07776,
  },
  {
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usdPerHour: 0.00864,
  },
  {
    region: 'us-central1',
    resource: 'CPU',
    usdPerHour: 0.0648,
  },
  {
    region: 'us-central1',
    resource: 'RAM',
    usdPerHour: 0.0072,
  },
  {
    region: 'us-west4',
    resource: 'CPU',
    usdPerHour: 0.07776,
  },
  {
    region: 'us-west4',
    resource: 'RAM',
    usdPerHour: 0.00864,
  },
];

/**
 Stand-in Compute Engine CPU and RAM rates, normalized from the Cloud Billing
 Catalog response read on 2026-12-19T21:43-05:00.
 */
export const FIXTURE_GCLOUD_RATES: GcloudPriceEntries = [
  {
    family: 'c3',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03815312,
  },
  {
    family: 'c3',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01574,
  },
  {
    family: 'c3',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00433613,
  },
  {
    family: 'c3',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001791,
  },
  {
    family: 'c3',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03815312,
  },
  {
    family: 'c3',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00845,
  },
  {
    family: 'c3',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00433613,
  },
  {
    family: 'c3',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.00096,
  },
  {
    family: 'c3',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03465,
  },
  {
    family: 'c3',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01167,
  },
  {
    family: 'c3',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.003938,
  },
  {
    family: 'c3',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001324,
  },
  {
    family: 'c4',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03815312,
  },
  {
    family: 'c4',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01374,
  },
  {
    family: 'c4',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.004336132,
  },
  {
    family: 'c4',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001561,
  },
  {
    family: 'c4',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03815312,
  },
  {
    family: 'c4',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00811,
  },
  {
    family: 'c4',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.004336132,
  },
  {
    family: 'c4',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.000921,
  },
  {
    family: 'c4',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03465,
  },
  {
    family: 'c4',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.02074,
  },
  {
    family: 'c4',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.003938,
  },
  {
    family: 'c4',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.002357,
  },
  {
    family: 'c4a',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03397995,
  },
  {
    family: 'c4a',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01663,
  },
  {
    family: 'c4a',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00386486,
  },
  {
    family: 'c4a',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001893,
  },
  {
    family: 'c4a',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03397995,
  },
  {
    family: 'c4a',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01719,
  },
  {
    family: 'c4a',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00386486,
  },
  {
    family: 'c4a',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.00195,
  },
  {
    family: 'c4a',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03086,
  },
  {
    family: 'c4a',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.0184,
  },
  {
    family: 'c4a',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00351,
  },
  {
    family: 'c4a',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.002096,
  },
  {
    family: 'e2',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.02399337,
  },
  {
    family: 'e2',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01348,
  },
  {
    family: 'e2',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00321609,
  },
  {
    family: 'e2',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.00181,
  },
  {
    family: 'e2',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.02401338,
  },
  {
    family: 'e2',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00937,
  },
  {
    family: 'e2',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00321816,
  },
  {
    family: 'e2',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001255,
  },
  {
    family: 'e2',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.02181159,
  },
  {
    family: 'e2',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01309,
  },
  {
    family: 'e2',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00292353,
  },
  {
    family: 'e2',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.001754,
  },
  {
    family: 'n2',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.034773,
  },
  {
    family: 'n2',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00742,
  },
  {
    family: 'n2',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.004661,
  },
  {
    family: 'n2',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.000991,
  },
  {
    family: 'n2',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.034802,
  },
  {
    family: 'n2',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01739,
  },
  {
    family: 'n2',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.004664,
  },
  {
    family: 'n2',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.002329,
  },
  {
    family: 'n2',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.031611,
  },
  {
    family: 'n2',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01896,
  },
  {
    family: 'n2',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.004237,
  },
  {
    family: 'n2',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.002542,
  },
  {
    family: 'n4',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03434331,
  },
  {
    family: 'n4',
    region: 'europe-west1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00424,
  },
  {
    family: 'n4',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.003897894,
  },
  {
    family: 'n4',
    region: 'europe-west1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.00048,
  },
  {
    family: 'n4',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03434331,
  },
  {
    family: 'n4',
    region: 'northamerica-northeast1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.00604,
  },
  {
    family: 'n4',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.003897894,
  },
  {
    family: 'n4',
    region: 'northamerica-northeast1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.000685,
  },
  {
    family: 'n4',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'OnDemand',
    usdPerHour: 0.03119,
  },
  {
    family: 'n4',
    region: 'us-central1',
    resource: 'CPU',
    usage: 'Preemptible',
    usdPerHour: 0.01866,
  },
  {
    family: 'n4',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'OnDemand',
    usdPerHour: 0.00354,
  },
  {
    family: 'n4',
    region: 'us-central1',
    resource: 'RAM',
    usage: 'Preemptible',
    usdPerHour: 0.002119,
  },
];

/**
 Builds a current Beam price list stand-in, allowing a stale date or missing
 entries in one test.

 @param entries - rate map to use, defaulting to the stand-in rates

 @param readOn - calendar day to state, defaulting to the stand-in read date

 @param reason - fallback reason to state

 @param source - where the entries came from

 @param status - price list status, defaulting to current

 @returns Beam price list answer

 @example
 ```ts
 const beamPrices = fixtureBeamPriceListRead();
 ```
 */
export function fixtureBeamPriceListRead({
  entries,
  readOn,
  reason,
  source,
  status,
}: {
  readonly entries?: BeamTierRatesMap;
  readonly readOn?: string;
  readonly reason?: string;
  readonly source?: 'dated-copy' | 'live';
  readonly status?: PriceListStatus;
} = {},): BeamPriceListRead {
  return {
    entries: entries ?? FIXTURE_BEAM_RATES,
    readOn: readOn ?? FIXTURE_PRICE_READ_ON,
    ...((reason === undefined) ? {} : { reason, }),
    ...((source === undefined) ? {} : { source, }),
    status: status ?? 'current',
  };
}

/**
 Builds a current Google Cloud price list stand-in, allowing a stale date or
 missing entries in one test.

 @param entries - rate list to use, defaulting to the stand-in rates

 @param readOn - calendar day to state, defaulting to the stand-in read date

 @param reason - fallback reason to state

 @param source - where the entries came from

 @param status - price list status, defaulting to current

 @returns Google Cloud price list answer

 @example
 ```ts
 const gcloudPrices = fixtureGcloudPriceListRead();
 ```
 */
export function fixtureGcloudPriceListRead({
  entries,
  readOn,
  reason,
  source,
  status,
}: {
  readonly entries?: GcloudPriceEntries;
  readonly readOn?: string;
  readonly reason?: string;
  readonly source?: 'dated-copy' | 'live';
  readonly status?: PriceListStatus;
} = {},): GcloudPriceListRead {
  return {
    entries: entries ?? FIXTURE_GCLOUD_RATES,
    readOn: readOn ?? FIXTURE_PRICE_READ_ON,
    ...((reason === undefined) ? {} : { reason, }),
    ...((source === undefined) ? {} : { source, }),
    status: status ?? 'current',
  };
}

/**
 Builds a current Cloud Run price list stand-in, allowing a stale date or
 missing entries in one test.

 @param entries - rate list to use, defaulting to the stand-in rates

 @param readOn - calendar day to state, defaulting to the stand-in read date

 @param reason - fallback reason to state

 @param source - where the entries came from

 @param status - price list status, defaulting to current

 @returns Cloud Run price list answer

 @example
 ```ts
 const cloudRunPrices = fixtureCloudRunPriceListRead();
 ```
 */
export function fixtureCloudRunPriceListRead({
  entries,
  readOn,
  reason,
  source,
  status,
}: {
  readonly entries?: CloudRunPriceEntries;
  readonly readOn?: string;
  readonly reason?: string;
  readonly source?: 'dated-copy' | 'live';
  readonly status?: PriceListStatus;
} = {},): CloudRunPriceListRead {
  return {
    entries: entries ?? FIXTURE_CLOUDRUN_RATES,
    readOn: readOn ?? FIXTURE_PRICE_READ_ON,
    ...((reason === undefined) ? {} : { reason, }),
    ...((source === undefined) ? {} : { source, }),
    status: status ?? 'current',
  };
}

/**
 Writes fresh dated copies of both stand-in price lists into one folder.

 @param dir - price-list folder to write

 @param now - moment the copies are saved and read, defaulting to the moment of this call

 @param readOn - calendar day to write into the copies

 @example
 ```ts
 await writeFixturePriceLists({ dir: join(home, '.cache', 'mvm', 'price-lists') });
 ```
 */
export async function writeFixturePriceLists({
  dir,
  now = new Date(),
  readOn = FIXTURE_PRICE_READ_ON,
}: {
  readonly dir: string;
  readonly now?: Date;
  readonly readOn?: string;
},): Promise<void> {
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      `${BEAM_PRICE_LIST_NAME}.json`,
    ),
    `${JSON.stringify(
      {
      entries: FIXTURE_BEAM_RATES,
      readOn,
      savedAt: now.toISOString(),
      source: BEAM_PRICE_LIST_URL,
      version: 1,
    },
      null,
      2,
    )}\n`,
    'utf8',
  );
  await writeFile(
    join(
      dir,
      `${GCLOUD_PRICE_LIST_NAME}.json`,
    ),
    `${JSON.stringify(
      {
      entries: FIXTURE_GCLOUD_RATES,
      readOn,
      savedAt: now.toISOString(),
      source: GCLOUD_BILLING_CATALOG_URL,
      version: 1,
    },
      null,
      2,
    )}\n`,
    'utf8',
  );
  await writeFile(
    join(
      dir,
      `${CLOUDRUN_PRICE_LIST_NAME}.json`,
    ),
    `${JSON.stringify(
      {
      entries: FIXTURE_CLOUDRUN_RATES,
      readOn,
      savedAt: now.toISOString(),
      source: CLOUDRUN_BILLING_CATALOG_URL,
      version: 1,
    },
      null,
      2,
    )}\n`,
    'utf8',
  );
}

//endregion Fixtures
