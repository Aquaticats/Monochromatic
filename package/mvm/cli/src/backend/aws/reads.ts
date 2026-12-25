/**
 What one `sizes` asks Amazon: the enabled regions, what the account may use in
 each, which instance types there are, and what they cost where.

 Regions, limits and spot prices are asked every time. The instance types, the
 same wherever they are offered, and the on-demand price lists are large and are
 kept as dated copies refreshed daily, as the other providers' price lists are.

 @module
 */

import { readDatedPriceList, } from '../price-lists/dated-price-copy.ts';
import type { PriceListRead, } from '../price-lists/price-list-types.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import { AwsCallError, } from './failure.ts';
import {
  defaultQuotaValueOf,
  instanceTypesOf,
  isAwsInstanceTypes,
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
 One limit by its quota code: the applied value, or Amazon's default where the
 account's list does not carry it. Only this quota is asked for: the whole list
 of `ec2` is over a thousand quotas, a page of a hundred at a time.

 @param code - quota code

 @param region - region asked

 @returns vCPUs
 */
async function limitOf({
  code,
  region,
}: {
  readonly code: string;
  readonly region: string;
},): Promise<number> {
  /**
   The applied value the account's list carries, when it does.
   */
  const applied = quotaValuesOf(await runAws({
    args: [
      'service-quotas',
      'list-service-quotas',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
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

 The two are never kept: a raise Amazon grants counts from the next listing.

 @param region - region asked

 @returns the two limits

 @example
 ```ts
 const limits = await readLimits('us-east-1');
 ```
 */
export async function readLimits(region: string,): Promise<AwsLimits> {
  /**
   The two limits.
   */
  const [
    spot,
    onDemand,
  ] = await Promise.all([
    limitOf({
      code: SPOT_STANDARD_QUOTA_CODE,
      region,
    },),
    limitOf({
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
 Every instance type of every region, asked of one region that is near, and kept
 for a day: what a type holds does not change from region to region, and which
 region offers it shows in that region's prices. A copy a day old stays in use
 when it cannot be read anew.

 @param now - moment of the read

 @returns the types

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the types cannot be read and no copy is kept

 @example
 ```ts
 const types = await readInstanceTypes(new Date());
 ```
 */
export async function readInstanceTypes(now: Date,): Promise<readonly AwsInstanceType[]> {
  /**
   What stopped a fresh read, thrown when no copy can stand in for it.
   */
  const failures: Error[] = [];
  /**
   The kept copy, or what was read now.
   */
  const read = await readDatedPriceList({
    fetchEntries: async function fetchTypes() {
      try {
        return instanceTypesOf(await runAws({
          args: [
            'ec2',
            'describe-instance-types',
            '--include-unsupported-in-region',
          ],
          region: AWS_ACCOUNT_REGION,
        },),);
      }
      catch (error: unknown) {
        if (Error.isError(error,))
          failures.push(error,);
        throw error;
      }
    },
    isEntries: isAwsInstanceTypes,
    name: 'aws-ec2-instance-types',
    now,
    source: 'aws ec2 describe-instance-types --include-unsupported-in-region',
  },);
  if (read.entries !== undefined)
    return read.entries;
  /**
   The failure of the fresh read, when that is what left nothing.
   */
  const [failure,] = failures;
  throw failure ?? new AwsCallError(`no AWS instance types: ${read.reason ?? 'no reason given'}`,);
}

/**
 The spot prices in effect in one region for some instance types. Naming the
 types keeps a far region's answer small: only those the limit there allows are
 asked about.

 @param instanceTypes - types asked about, at least one

 @param now - moment of the read, whose prices are asked

 @param region - region asked

 @returns each type's price in its cheapest zone, for the types offered there

 @example
 ```ts
 const prices = await readSpotPrices({ instanceTypes: ['m7i.xlarge'], now: new Date(), region: 'us-east-1' });
 ```
 */
export async function readSpotPrices({
  instanceTypes,
  now,
  region,
}: {
  readonly instanceTypes: readonly string[];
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
      '--instance-types',
      ...instanceTypes,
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
