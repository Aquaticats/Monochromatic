/**
 Reading the on-demand prices out of what `aws pricing get-products` prints, and
 out of the dated copy kept of them.

 The field names of a price list product are those of Amazon's public price file
 for `AmazonEC2` read on 2026-12-25.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { AwsCallError, } from './failure.ts';
import {
  at,
  listAt,
} from './records.ts';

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

 @example
 ```ts
 isAwsOnDemandPrices([{ instanceType: 'm7i.xlarge', usdPerHour: 0.2016, },]); // true
 ```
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
    ]: readonly [
      string,
      number,
    ],): AwsOnDemandPrice {
      return {
        instanceType,
        usdPerHour,
      };
    },
  );
}

//endregion On-demand prices
