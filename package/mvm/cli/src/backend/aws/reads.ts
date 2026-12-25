/**
 What one `sizes` asks Amazon: the enabled regions, what the account may use in
 each, which instance types each offers, and what they cost.

 Limits, types and spot prices are asked every time. The on-demand price list is
 large and is kept as a dated copy refreshed daily, as the other providers' price
 lists are.

 @module
 */

import { readDatedPriceList, } from '../price-lists/dated-price-copy.ts';
import type { PriceListRead, } from '../price-lists/price-list-types.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import {
  defaultQuotaValueOf,
  instanceTypesOf,
  quotaValuesOf,
  regionNamesOf,
  spotPricesOf,
  type AwsInstanceType,
  type AwsSpotPrice,
} from './records.ts';
import {
  isAwsOnDemandPrices,
  onDemandPricesOf,
  type AwsOnDemandPrice,
} from './records-on-demand.ts';
import { runAws, } from './runner.ts';

//region Constants

/**
 Code of the quota "Running On-Demand Standard (A, C, D, H, I, M, R, T, Z)
 instances", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-on-demand-instances.html
 gives it, read on 2026-12-25.
 */
export const ON_DEMAND_STANDARD_QUOTA_CODE = 'L-1216C47A';

/**
 Code of the quota "All Standard (A, C, D, H, I, M, R, T, Z) Spot Instance
 Requests", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/using-spot-limits.html
 gives it, read on 2026-12-25.
 */
export const SPOT_STANDARD_QUOTA_CODE = 'L-34B43A08';

/**
 The product description of the spot prices of a Linux machine.
 */
const LINUX_PRODUCT = 'Linux/UNIX';

//endregion Constants

/**
 The regions enabled for the account.

 @returns their names, sorted

 @example
 ```ts
 const regions = await readRegions();
 ```
 */
export async function readRegions(): Promise<readonly string[]> {
  return regionNamesOf(await runAws({
    args: [
      'ec2',
      'describe-regions',
    ],
    region: AWS_ACCOUNT_REGION,
  },),);
}

/**
 How many vCPUs of the Standard types Amazon lets the account run in one region,
 rented either way.
 */
export type AwsLimits = {
  readonly spot: number;
  readonly onDemand: number;
};

/**
 One limit by its quota code: the applied value, or Amazon's default.

 @param applied - applied values the account's list carries

 @param code - quota code

 @param region - region asked

 @returns vCPUs
 */
async function limitOf({
  applied,
  code,
  region,
}: {
  readonly applied: ReadonlyMap<string, number>;
  readonly code: string;
  readonly region: string;
},): Promise<number> {
  return applied.get(code,) ?? defaultQuotaValueOf(await runAws({
    args: [
      'service-quotas',
      'get-aws-default-service-quota',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
}

/**
 Reads one region's limits. A quota the account's list does not carry has its
 applied value unavailable, so Amazon's default for it is asked.

 @param region - region asked

 @returns the two limits

 @example
 ```ts
 const limits = await readLimits('us-east-1');
 ```
 */
export async function readLimits(region: string,): Promise<AwsLimits> {
  /**
   Applied values the account's list carries.
   */
  const applied = quotaValuesOf(await runAws({
    args: [
      'service-quotas',
      'list-service-quotas',
      '--service-code',
      'ec2',
    ],
    region,
  },),);
  /**
   The two limits.
   */
  const [
    spot,
    onDemand,
  ] = await Promise.all([
    limitOf({
      applied,
      code: SPOT_STANDARD_QUOTA_CODE,
      region,
    },),
    limitOf({
      applied,
      code: ON_DEMAND_STANDARD_QUOTA_CODE,
      region,
    },),
  ],);
  return {
    onDemand,
    spot,
  };
}

/**
 Every instance type one region offers.

 @param region - region asked

 @returns the types

 @example
 ```ts
 const types = await readInstanceTypes('us-east-1');
 ```
 */
export async function readInstanceTypes(region: string,): Promise<readonly AwsInstanceType[]> {
  return instanceTypesOf(await runAws({
    args: [
      'ec2',
      'describe-instance-types',
    ],
    region,
  },),);
}

/**
 The spot prices in effect in one region.

 @param now - moment of the read, whose prices are asked

 @param region - region asked

 @returns each type's price in its cheapest zone

 @example
 ```ts
 const prices = await readSpotPrices({ now: new Date(), region: 'us-east-1' });
 ```
 */
export async function readSpotPrices({
  now,
  region,
}: {
  readonly now: Date;
  readonly region: string;
},): Promise<ReadonlyMap<string, AwsSpotPrice>> {
  return spotPricesOf(await runAws({
    args: [
      'ec2',
      'describe-spot-price-history',
      // A history from this moment on holds the price in effect at this moment.
      '--start-time',
      now.toISOString(),
      '--product-descriptions',
      LINUX_PRODUCT,
    ],
    region,
  },),);
}

/**
 The on-demand prices of one region's Linux machines on shared hardware, from
 the dated copy or from the Price List Query API when the copy is missing or a
 day old.

 @param now - moment of the read

 @param region - region priced

 @returns current prices, stale ones with their old date, or why there are none

 @example
 ```ts
 const prices = await readOnDemandPrices({ now: new Date(), region: 'us-east-1' });
 ```
 */
export async function readOnDemandPrices({
  now,
  region,
}: {
  readonly now: Date;
  readonly region: string;
},): Promise<PriceListRead<readonly AwsOnDemandPrice[]>> {
  /**
   Attributes a product must have: the plain Linux rate, on demand, on shared
   hardware, with nothing installed and no reservation.
   */
  const wanted: readonly (readonly [
    string,
    string,
  ])[] = [
    [
      'regionCode',
      region,
    ],
    [
      'operatingSystem',
      'Linux',
    ],
    [
      'operation',
      'RunInstances',
    ],
    [
      'tenancy',
      'Shared',
    ],
    [
      'preInstalledSw',
      'NA',
    ],
    [
      'capacitystatus',
      'Used',
    ],
    [
      'marketoption',
      'OnDemand',
    ],
  ];
  return await readDatedPriceList({
    fetchEntries: async function fetchPrices() {
      return onDemandPricesOf(await runAws({
        args: [
          'pricing',
          'get-products',
          '--service-code',
          'AmazonEC2',
          '--filters',
          ...wanted.map(function filter([
            field,
            value,
          ],) {
            return `Type=TERM_MATCH,Field=${field},Value=${value}`;
          },),
        ],
        region: AWS_ACCOUNT_REGION,
      },),);
    },
    isEntries: isAwsOnDemandPrices,
    name: `aws-ec2-on-demand-${region}`,
    now,
    source: 'aws pricing get-products --service-code AmazonEC2',
  },);
}
