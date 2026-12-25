/**
 Reading the fields mvm uses out of what the `aws` command prints, refusing an
 answer that does not have them rather than guessing.

 The field names are those of the response shapes the installed AWS CLI 2.37.9
 declares (`botocore/data/ec2`, `service-quotas`) and, for a price list product,
 of Amazon's public price file for `AmazonEC2` read on 2026-12-25.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { AwsCallError, } from './failure.ts';

/**
 Mebibytes in a gibibyte.
 */
const MIB_PER_GIB = 1024;

//region Fields

/**
 Reads one field of an answer as a list.

 @param value - parsed answer, or a part of it

 @param key - field name

 @param what - the call, for the refusal

 @returns the list

 @throws {@link AwsCallError} when the field is not a list
 */
function listAt({
  key,
  value,
  what,
}: {
  readonly key: string;
  readonly value: unknown;
  readonly what: string;
},): readonly unknown[] {
  /**
   The field's value, when the answer is a record.
   */
  const field = isRecord(value,) ? value[key] : undefined;
  if (!Array.isArray(field,))
    throw new AwsCallError(`aws ${what} answered no list named ${key}`,);
  return field;
}

/**
 Reads a nested field, or `undefined` where any step is no record.

 @param path - field names, outermost first

 @param value - parsed value

 @returns the field's value
 */
function at({
  path,
  value,
}: {
  readonly path: readonly string[];
  readonly value: unknown;
},): unknown {
  return path.reduce<unknown>(
    function step(
      current,
      key,
    ) {
      return isRecord(current,) ? current[key] : undefined;
    },
    value,
  );
}

/**
 The strings of a value that should be a list of them.

 @param value - parsed value

 @returns its strings, or none
 */
function stringsOf(value: unknown,): readonly string[] {
  return Array.isArray(value,)
    ? value.filter(function isText(element: unknown,): element is string {
      return (typeof element) === 'string';
    },)
    : [];
}

//endregion Fields

//region Regions

/**
 Whether text has the shape of a region name, which also keeps it safe as part of
 a file name.

 @param name - candidate region name

 @returns whether it holds only lowercase letters, digits and hyphens
 */
function isRegionName(name: string,): boolean {
  return (name !== '') && name.split('',)
    .every(function regionCharacter(c,) {
      return ((c >= 'a') && (c <= 'z')) || ((c >= '0') && (c <= '9'))
        || (c === '-');
    },);
}

/**
 The names of the regions `ec2 describe-regions` answered, which are those
 enabled for the account.

 @param answer - parsed answer

 @returns the names, sorted

 @throws {@link AwsCallError} when the answer names none

 @example
 ```ts
 const regions = regionNamesOf({ Regions: [{ RegionName: 'us-east-1' }] });
 ```
 */
export function regionNamesOf(answer: unknown,): readonly string[] {
  /**
   Region names the records carry.
   */
  const names = listAt({
    key: 'Regions',
    value: answer,
    what: 'ec2 describe-regions',
  },)
    .flatMap(function nameOf(record,) {
      /**
       This record's region name.
       */
      const name = at({
        path: ['RegionName',],
        value: record,
      },);
      return (((typeof name) === 'string') && isRegionName(name,)) ? [name,] : [];
    },);
  if (names.length === 0)
    throw new AwsCallError('aws ec2 describe-regions named no region',);
  return names.toSorted();
}

//endregion Regions

//region Instance types

/**
 What mvm reads of one instance type.

 @example
 ```ts
 const type: AwsInstanceType = { architectures: ['x86_64'], burstable: false, memoryGiB: 16, name: 'm7i.xlarge', usageClasses: ['spot'], vcpus: 4, virtualization: ['hvm'] };
 ```
 */
export type AwsInstanceType = {
  readonly name: string;
  readonly vcpus: number;
  readonly memoryGiB: number;
  /**
   Processor architectures, such as `x86_64` and `arm64`.
   */
  readonly architectures: readonly string[];
  /**
   Whether Amazon calls it a burstable performance type.
   */
  readonly burstable: boolean;
  /**
   How it may be rented, such as `on-demand` and `spot`.
   */
  readonly usageClasses: readonly string[];
  /**
   Virtualization types, `hvm` among them for every current image.
   */
  readonly virtualization: readonly string[];
};

/**
 The instance types `ec2 describe-instance-types` answered.

 @param answer - parsed answer

 @returns the types that carry a name, processors and memory

 @throws {@link AwsCallError} when the answer holds no list of types

 @example
 ```ts
 const types = instanceTypesOf(answer);
 ```
 */
export function instanceTypesOf(answer: unknown,): readonly AwsInstanceType[] {
  return listAt({
    key: 'InstanceTypes',
    value: answer,
    what: 'ec2 describe-instance-types',
  },)
    .flatMap(function typeOf(record,): readonly AwsInstanceType[] {
      /**
       Type name.
       */
      const name = at({
        path: ['InstanceType',],
        value: record,
      },);
      /**
       Virtual CPUs.
       */
      const vcpus = at({
        path: [
          'VCpuInfo',
          'DefaultVCpus',
        ],
        value: record,
      },);
      /**
       Memory in mebibytes.
       */
      const memoryMiB = at({
        path: [
          'MemoryInfo',
          'SizeInMiB',
        ],
        value: record,
      },);
      if (((typeof name) !== 'string') || ((typeof vcpus) !== 'number')
        || ((typeof memoryMiB) !== 'number'))
        return [];
      return [{
        architectures: stringsOf(at({
          path: [
            'ProcessorInfo',
            'SupportedArchitectures',
          ],
          value: record,
        },),),
        burstable: at({
          path: ['BurstablePerformanceSupported',],
          value: record,
        },) === true,
        memoryGiB: memoryMiB / MIB_PER_GIB,
        name,
        usageClasses: stringsOf(at({
          path: ['SupportedUsageClasses',],
          value: record,
        },),),
        vcpus,
        virtualization: stringsOf(at({
          path: ['SupportedVirtualizationTypes',],
          value: record,
        },),),
      },];
    },);
}

//endregion Instance types

//region Spot prices

/**
 The spot price in effect for one instance type in one region, in its cheapest
 zone.

 @example
 ```ts
 const price: AwsSpotPrice = { instanceType: 'm7i.xlarge', since: '2026-12-25T05:00:00+00:00', usdPerHour: 0.08, zone: 'us-east-1a' };
 ```
 */
export type AwsSpotPrice = {
  readonly instanceType: string;
  readonly zone: string;
  readonly usdPerHour: number;
  /**
   When Amazon set this price.
   */
  readonly since: string;
};

/**
 The spot prices in effect, from a price history: in each zone the latest record
 of a type, and of a type's zones the cheapest.

 @param answer - parsed `ec2 describe-spot-price-history` answer

 @returns the price of each type the history names

 @throws {@link AwsCallError} when the answer holds no history

 @example
 ```ts
 const prices = spotPricesOf(answer);
 ```
 */
export function spotPricesOf(answer: unknown,): ReadonlyMap<string, AwsSpotPrice> {
  /**
   Latest record of each type and zone.
   */
  const latest = new Map<string, AwsSpotPrice>();
  for (const record of listAt({
    key: 'SpotPriceHistory',
    value: answer,
    what: 'ec2 describe-spot-price-history',
  },)) {
    if (!isRecord(record,))
      continue;
    const {
      AvailabilityZone: zone,
      InstanceType: instanceType,
      SpotPrice: price,
      Timestamp: since,
    } = record;
    if (((typeof zone) !== 'string') || ((typeof instanceType) !== 'string')
      || ((typeof price) !== 'string')
      || ((typeof since) !== 'string'))
      continue;
    /**
     The price as a number.
     */
    const usdPerHour = Number(price,);
    if (!(usdPerHour > 0))
      continue;
    /**
     Key of this type in this zone.
     */
    const key = `${instanceType} ${zone}`;
    /**
     The record held for them so far.
     */
    const held = latest.get(key,);
    if ((held === undefined) || (Date.parse(since,) > Date.parse(held.since,))) {
      latest.set(
        key,
        {
          instanceType,
          since,
          usdPerHour,
          zone,
        },
      );
    }
  }
  /**
   Cheapest zone of each type.
   */
  const cheapest = new Map<string, AwsSpotPrice>();
  for (const price of latest.values()) {
    /**
     The cheapest zone held for this type so far.
     */
    const held = cheapest.get(price.instanceType,);
    if ((held === undefined) || (price.usdPerHour < held.usdPerHour)) {
      cheapest.set(
        price.instanceType,
        price,
      );
    }
  }
  return cheapest;
}

//endregion Spot prices

//region Quotas

/**
 The values of the quotas `service-quotas list-service-quotas` answered.

 @param answer - parsed answer

 @returns each quota's value by its code

 @throws {@link AwsCallError} when the answer holds no list of quotas

 @example
 ```ts
 const values = quotaValuesOf(answer);
 ```
 */
export function quotaValuesOf(answer: unknown,): ReadonlyMap<string, number> {
  return new Map(listAt({
    key: 'Quotas',
    value: answer,
    what: 'service-quotas list-service-quotas',
  },)
    .flatMap(function entry(record,): readonly (readonly [
      string,
      number,
    ])[] {
      if (!isRecord(record,))
        return [];
      const {
        QuotaCode: code,
        Value: value,
      } = record;
      return (((typeof code) === 'string') && ((typeof value) === 'number'))
        ? [[
          code,
          value,
        ],]
        : [];
    },),);
}

/**
 The value `service-quotas get-aws-default-service-quota` answered.

 @param answer - parsed answer

 @returns the value

 @throws {@link AwsCallError} when the answer carries no number

 @example
 ```ts
 defaultQuotaValueOf({ Quota: { Value: 5 } }); // 5
 ```
 */
export function defaultQuotaValueOf(answer: unknown,): number {
  /**
   The number the answer carries.
   */
  const value = at({
    path: [
      'Quota',
      'Value',
    ],
    value: answer,
  },);
  if ((typeof value) !== 'number')
    throw new AwsCallError('aws service-quotas get-aws-default-service-quota answered no value',);
  return value;
}

//endregion Quotas

//region On-demand prices

/**
 The hourly on-demand price of one instance type in one region.

 @example
 ```ts
 const price: AwsOnDemandPrice = { instanceType: 'm7i.xlarge', usdPerHour: 0.2016 };
 ```
 */
export type AwsOnDemandPrice = {
  readonly instanceType: string;
  readonly usdPerHour: number;
};

/**
 Whether a value read back from a dated copy is a list of on-demand prices.

 @param value - parsed JSON value

 @returns whether every entry has a type and a price
 */
export function isAwsOnDemandPrices(value: unknown,): value is readonly AwsOnDemandPrice[] {
  return Array.isArray(value,) && value.every(function isPrice(entry: unknown,) {
    return isRecord(entry,) && ((typeof entry.instanceType) === 'string')
      && ((typeof entry.usdPerHour) === 'number');
  },);
}

/**
 The prices one price list product holds: every positive hourly USD rate of its
 on-demand terms.

 @param product - one parsed `PriceList` entry

 @returns the rates

 @example
 ```ts
 hourlyRatesOf(product);
 ```
 */
function hourlyRatesOf(product: unknown,): readonly number[] {
  /**
   The product's on-demand terms.
   */
  const terms = at({
    path: [
      'terms',
      'OnDemand',
    ],
    value: product,
  },);
  return Object.values(isRecord(terms,) ? terms : {},)
    .flatMap(function ratesOfTerm(term,) {
      /**
       The term's price dimensions.
       */
      const dimensions = at({
        path: ['priceDimensions',],
        value: term,
      },);
      return Object.values(isRecord(dimensions,) ? dimensions : {},)
        .flatMap(function rateOf(dimension,) {
          /**
           Rate of this dimension.
           */
          const usd = Number(at({
            path: [
              'pricePerUnit',
              'USD',
            ],
            value: dimension,
          },),);
          return ((at({
            path: ['unit',],
            value: dimension,
          },) === 'Hrs') && (usd > 0))
            ? [usd,]
            : [];
        },);
    },);
}

/**
 The on-demand prices a `pricing get-products` answer lists.

 @param answer - parsed answer, whose `PriceList` holds one JSON text for each product

 @returns the price of each instance type

 @throws {@link AwsCallError} when the answer holds no priced instance type, so
 that nothing empty is kept as a price list

 @example
 ```ts
 const prices = onDemandPricesOf(answer);
 ```
 */
export function onDemandPricesOf(answer: unknown,): readonly AwsOnDemandPrice[] {
  /**
   Price of each type read so far.
   */
  const prices = new Map<string, number>();
  for (const entry of listAt({
    key: 'PriceList',
    value: answer,
    what: 'pricing get-products',
  },)) {
    if ((typeof entry) !== 'string')
      continue;
    /**
     The product the entry's text holds.
     */
    const product: unknown = JSON.parse(entry,);
    /**
     Its instance type.
     */
    const instanceType = at({
      path: [
        'product',
        'attributes',
        'instanceType',
      ],
      value: product,
    },);
    if ((typeof instanceType) !== 'string')
      continue;
    for (const usd of hourlyRatesOf(product,)) {
      prices.set(
        instanceType,
        Math.min(
          usd,
          prices.get(instanceType,) ?? usd,
        ),
      );
    }
  }
  if (prices.size === 0)
    throw new AwsCallError('aws pricing get-products listed no priced instance type',);
  return Array.from(
    prices,
    function price([
      instanceType,
      usdPerHour,
    ],): AwsOnDemandPrice {
      return {
        instanceType,
        usdPerHour,
      };
    },
  );
}

//endregion On-demand prices
