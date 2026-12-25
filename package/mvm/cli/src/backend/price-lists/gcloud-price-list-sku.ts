/**
 Reading one Cloud Billing Catalog Compute Engine SKU record into normalized
 hourly CPU and RAM rates.

 @module
 */

import { isRecord, } from '../gcloud/record-fields.ts';
import { NO_PRICE_RATE, } from './price-list-types.ts';
import type {
  GcloudPriceEntries,
  GcloudRateEntry,
} from './gcloud-price-list-types.ts';

//region Constants

/**
 Seconds in one hour, the unit CPU prices are normalized to.
 */
const SECONDS_PER_HOUR: number = 3_600;

/**
 Bytes in one gibibyte, the unit RAM prices are normalized to.
 */
const BYTES_IN_GIBIBYTE: number = 1_073_741_824;

/**
 Nano units in one currency unit.
 */
const NANOS_PER_UNIT: number = 1_000_000_000;

/**
 Usage types the catalog carries that mvm prices: spot and standard.
 */
const PRICED_USAGE_TYPES = new Set([
  'OnDemand',
  'Preemptible',
],);

/**
 Description fragments that mark a catalog row as something other than the
 plain family CPU or RAM rate.
 */
const EXCLUDED_FAMILY_FRAGMENTS = [
  'Committed',
  'Custom',
  'Extended',
  'Instance',
  'Overcommit',
  'Premium',
  'Sole Tenancy',
] as const;

/**
 Prefix every Preemptible row carries before its family token.
 */
const SPOT_DESCRIPTION_PREFIX = 'Spot Preemptible ';

/**
 Description marker after the family token of a CPU row.
 */
const CPU_DESCRIPTION_MARKER = ' Instance Core running in ';

/**
 Description marker after the family token of a RAM row.
 */
const RAM_DESCRIPTION_MARKER = ' Instance Ram running in ';

/**
 Resource groups whose rows price what mvm rents by the hour. Google files the processors and the memory of N1
 under a group of their own, `N1Standard` (read from the catalog on 2026-12-25).
 */
const PRICED_RESOURCE_GROUPS: ReadonlySet<string> = new Set([
  'CPU',
  'GPU',
  'N1Standard',
  'RAM',
],);

/**
 Words a family text may end with that are no part of the family's name: the processor's maker or kind, and
 `Predefined`, which only the rows of N1 carry (`N1 Predefined Instance Core running in Americas`, read from
 the catalog on 2026-12-25).
 */
const FAMILY_SUFFIXES = [
  ' Arm',
  ' AMD',
  ' Predefined',
] as const;

//endregion Constants

//region Parsing one SKU

/**
 Reads a catalog Money amount into USD.

 @param value - candidate Money record

 @returns USD amount, or {@link NO_PRICE_RATE} when the record names no finite amount

 @example
 ```ts
 moneyUsd({ currencyCode: 'USD', nanos: 6_040_000, units: '0' }); // 0.00604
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
 Reads the latest pricing expression of one catalog SKU and normalizes its
 first tiered rate to an hourly rate for the resource it prices.

 @param sku - catalog SKU record

 @param resource - resource kind the SKU's description names

 @returns USD per hour of the resource, or {@link NO_PRICE_RATE} when the SKU carries no usable rate

 @example
 ```ts
 const rate = hourlyRateOfSku({ resource: 'CPU', sku });
 ```
 */
function hourlyRateOfSku({
  resource,
  sku,
}: {
  readonly resource: 'CPU' | 'GPU' | 'RAM';
  readonly sku: Record<string, unknown>;
},): number | typeof NO_PRICE_RATE {
  if (!Array.isArray(sku.pricingInfo,))
    return NO_PRICE_RATE;
  /**
   Pricing entry with the latest effective time, or the last one.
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
       Effective time of this entry, as text.
       */
      const time = (typeof entry.effectiveTime) === 'string' ? entry.effectiveTime : '';
      /**
       Effective time of the entry kept so far, as text.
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
    if ((baseUnit === 's') && (factor > 0)) {
      return amount * (SECONDS_PER_HOUR / factor);
    }
    return (usageUnit === 'h') ? amount : NO_PRICE_RATE;
  }
  if (resource === 'GPU') {
    if ((baseUnit === 's') && (factor > 0)) {
      return amount * (SECONDS_PER_HOUR / factor);
    }
    return (usageUnit === 'h') ? amount : NO_PRICE_RATE;
  }
  if ((baseUnit === 'By.s') && (factor > 0)) {
    return amount * ((BYTES_IN_GIBIBYTE * SECONDS_PER_HOUR) / factor);
  }
  return (usageUnit === 'GiBy.h') ? amount : NO_PRICE_RATE;
}

/**
 Description marker an on-demand graphics-card SKU carries between the card name
 and the region, as the live catalog read on 2026-12-25 wrote it: `Nvidia Tesla
 T4 GPU running in Americas`.
 */
const GPU_ON_DEMAND_DESCRIPTION_MARKER = ' GPU running in ';

/**
 Description marker a spot graphics-card SKU carries between the card name and
 the region, as the live catalog read on 2026-12-25 wrote it: `Nvidia Tesla T4
 GPU attached to Spot Preemptible VMs running in Americas`.
 */
const GPU_SPOT_DESCRIPTION_MARKER = ' GPU attached to Spot Preemptible VMs running in ';

/**
 Reads the accelerator type name from one graphics-card SKU description, such as
 `Nvidia Tesla T4 GPU running in Montreal` to `nvidia-tesla-t4`.

 @param description - human-readable SKU description

 @param usage - catalog usage type of the row

 @returns accelerator type name, or {@link NO_PRICE_RATE} when the row names no card

 @example
 ```ts
 acceleratorOfDescription({ description: 'Nvidia Tesla T4 GPU running in Montreal', usage: 'OnDemand' }); // 'nvidia-tesla-t4'
 ```
 */
function acceleratorOfDescription({
  description,
  usage,
}: {
  readonly description: string;
  readonly usage: 'OnDemand' | 'Preemptible';
},): string | typeof NO_PRICE_RATE {
  if (description.startsWith('Commitment',))
    return NO_PRICE_RATE;
  /**
   Marker that ends the card name for this usage type: the spot rows say the GPU
   is attached to Spot Preemptible VMs, and the on-demand rows name the GPU
   directly.
   */
  const marker = (usage === 'Preemptible')
    ? GPU_SPOT_DESCRIPTION_MARKER
    : GPU_ON_DEMAND_DESCRIPTION_MARKER;
  /**
   Where the card name ends in the description.
   */
  const end = description.indexOf(marker,);
  if (end <= 0)
    return NO_PRICE_RATE;
  /**
   Lower-case card name with its spaces as hyphens, fit for `--accelerator=type=`.
   */
  const name = description.slice(
    0,
    end,
  )
    .trim()
    .toLowerCase()
    .replaceAll(
    ' ',
    '-',
    );
  return (name.startsWith('nvidia-',)) ? name : `nvidia-${name}`;
}

/**
 Reads the family token and resource kind from one SKU description, rejecting
 rows that price another product of the same family.

 @param description - human-readable SKU description

 @param usage - catalog usage type of the row

 @returns family token and resource kind, or {@link NO_PRICE_RATE} when the row is not a plain family rate

 @example
 ```ts
 familyAndResourceOfDescription({ description: 'Spot Preemptible N4 Instance Core running in Montreal', usage: 'Preemptible' });
 ```
 */
function familyAndResourceOfDescription({
  description,
  usage,
}: {
  readonly description: string;
  readonly usage: 'OnDemand' | 'Preemptible';
},): {
  readonly family: string;
  readonly resource: 'CPU' | 'GPU' | 'RAM'
} | typeof NO_PRICE_RATE {
  /**
   Description with its spot prefix removed when this is a spot row.
   */
  const text = (usage === 'Preemptible')
    ? (description.startsWith(SPOT_DESCRIPTION_PREFIX,)
      ? description.slice(SPOT_DESCRIPTION_PREFIX.length,)
      : '')
    : description;
  if (text === '')
    return NO_PRICE_RATE;
  /**
   Index of the CPU marker, when present.
   */
  const cpuAt = text.indexOf(CPU_DESCRIPTION_MARKER,);
  /**
   Index of the RAM marker, when present.
   */
  const ramAt = text.indexOf(RAM_DESCRIPTION_MARKER,);
  if ((cpuAt === (-1)) && (ramAt === (-1)))
    return NO_PRICE_RATE;
  if ((cpuAt !== (-1)) && (ramAt !== (-1)))
    return NO_PRICE_RATE;
  /**
   Whether this row prices CPU rather than memory.
   */
  const resource: 'CPU' | 'RAM' = (cpuAt !== (-1)) ? 'CPU' : 'RAM';
  /**
   Marker that ends the family token.
   */
  const marker = (resource === 'CPU') ? CPU_DESCRIPTION_MARKER : RAM_DESCRIPTION_MARKER;
  /**
   Family text before the marker.
   */
  const familyText = text.slice(
    0,
    text.indexOf(marker,),
  )
    .trim();
  for (const fragment of EXCLUDED_FAMILY_FRAGMENTS) {
    if (familyText.includes(fragment,))
      return NO_PRICE_RATE;
  }
  /**
   Lower-case family token, without the words that only describe it.
   */
  const family = FAMILY_SUFFIXES.reduce<string>(
    function withoutSuffix(
      name,
      suffix,
    ) {
      return name.endsWith(suffix,) ? name.slice(
        0,
        -suffix.length,
      ) : name;
    },
    familyText,
  )
    .trim()
    .toLowerCase();
  if (family === '')
    return NO_PRICE_RATE;
  for (const c of family) {
    if (!(((c >= 'a') && (c <= 'z')) || ((c >= '0') && (c <= '9'))))
      return NO_PRICE_RATE;
  }
  return {
    family,
    resource,
  };
}

/**
 Parses Compute Engine SKU records into normalized hourly rates.

 @param skus - `skus` array from a Cloud Billing Catalog answer

 @returns every usable rate, with duplicate keys collapsed

 @example
 ```ts
 const rates = gcloudPriceEntriesFromSkus([sku]);
 ```
 */
export function gcloudPriceEntriesFromSkus(
  skus: readonly unknown[],
): GcloudPriceEntries {
  /**
   Rates collected so far, keyed by family, region, resource and usage.
   */
  const collected = new Map<string, GcloudRateEntry>();
  for (const sku of skus) {
    if (!isRecord(sku,))
      continue;
    if (!isRecord(sku.category,))
      continue;
    /**
     Category block of this SKU.
     */
    const {category} = sku;
    if (category.resourceFamily !== 'Compute')
      continue;
    if (((typeof category.resourceGroup) !== 'string') || (!PRICED_RESOURCE_GROUPS.has(category.resourceGroup,)))
      continue;
    if ((typeof category.usageType) !== 'string')
      continue;
    if (!PRICED_USAGE_TYPES.has(category.usageType,))
      continue;
    /**
     Usage type narrowed to the two the catalog prices.
     */
    const usage: 'OnDemand' | 'Preemptible' = (category.usageType === 'Preemptible')
      ? 'Preemptible'
      : 'OnDemand';
    if ((typeof sku.description) !== 'string')
      continue;
    /**
     Family and resource kind the description names; a graphics-card row names
     its accelerator type instead of a machine family.
     */
    const parsed = (category.resourceGroup === 'GPU')
      ? (function gpuRow(): {
        readonly family: string;
        readonly resource: 'GPU';
      } | typeof NO_PRICE_RATE {
        /**
         Accelerator type the description names.
         */
        const accelerator = acceleratorOfDescription({
          description: sku.description,
          usage,
        },);
        return (accelerator === NO_PRICE_RATE)
          ? NO_PRICE_RATE
          : {
            family: accelerator,
            resource: 'GPU',
          };
      })()
      : familyAndResourceOfDescription({
        description: sku.description,
        usage,
      },);
    if (parsed === NO_PRICE_RATE)
      continue;
    /**
     USD per hour of this resource.
     */
    const usdPerHour = hourlyRateOfSku({
      resource: parsed.resource,
      sku,
    },);
    if (usdPerHour === NO_PRICE_RATE)
      continue;
    if (!Array.isArray(sku.serviceRegions,))
      continue;
    for (const region of sku.serviceRegions) {
      if ((typeof region) !== 'string')
        continue;
      /**
       Normalized rate row for this region.
       */
      const entry: GcloudRateEntry = {
        family: parsed.family,
        region,
        resource: parsed.resource,
        usage,
        usdPerHour,
      };
      collected.set(
        `${entry.family}|${entry.region}|${entry.resource}|${entry.usage}`,
        entry,
      );
    }
  }
  return [...collected.values(),];
}

/**
 Whether a parsed value is a list of normalized rate entries.

 @param value - parsed cache entries

 @returns whether the value is an array of well-shaped rate entries

 @example
 ```ts
 isGcloudPriceEntries(rates); // true
 ```
 */
export function isGcloudPriceEntries(value: unknown,): value is GcloudPriceEntries {
  if (!Array.isArray(value,))
    return false;
  return value.every(function validEntry(entry,) {
    if (!isRecord(entry,))
      return false;
    return ((typeof entry.family) === 'string')
      && ((typeof entry.region) === 'string')
      && ((entry.resource === 'CPU') || (entry.resource === 'GPU')
        || (entry.resource === 'RAM'))
      && ((entry.usage === 'OnDemand') || (entry.usage === 'Preemptible'))
      && ((typeof entry.usdPerHour) === 'number')
      && Number.isFinite(entry.usdPerHour,);
  },);
}

//endregion Parsing one SKU
