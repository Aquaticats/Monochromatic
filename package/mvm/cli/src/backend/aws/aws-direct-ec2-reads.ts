/**
 Direct EC2 Query reads answered in the CLI's JSON shape.

 @module
 */

import { AWS_ACCOUNT_REGION, } from './config.ts';
import type {
  AwsDirectReadOptions,
  AwsInstanceFilter,
} from './aws-direct-read-types.ts';
import {
  askEc2,
  followPages,
  queryBody,
} from './aws-direct-read-helpers.ts';

//region Constants

/**
 Product description of Linux spot prices.
 */
const DEFAULT_SPOT_PRODUCT = 'Linux/UNIX';

//endregion Constants

//region EC2 reads


/**
 What `aws ec2 describe-regions --output json` prints: the enabled regions.

 @param options - bounds and dependencies

 @param region - region whose endpoint is asked, `us-east-1` when omitted

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsRegions({ region: 'us-east-1' });
 ```
 */
export async function describeAwsRegions({
  region = AWS_ACCOUNT_REGION,
  ...options
}: AwsDirectReadOptions & { readonly region?: string; },): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-regions in ${region}`;
  return await askEc2({
    body: queryBody(
      'DescribeRegions',
      [],
    ),
    operation: 'DescribeRegions',
    options,
    region,
    service: 'ec2',
    what,
  },);
}

/**
 What `aws ec2 describe-instance-types --include-unsupported-in-region --output json`
 prints, every page followed.

 @param options - bounds, region, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsInstanceTypes({ includeUnsupportedInRegion: true, region: 'us-east-1' });
 ```
 */
export async function describeAwsInstanceTypes({
  includeUnsupportedInRegion = false,
  ...options
}: AwsDirectReadOptions & {
  readonly includeUnsupportedInRegion?: boolean;
  readonly region: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-instance-types in ${options.region}`;
  return await followPages({
    ask: async function askPage(token,) {
      /**
       Parameters of this page.
       */
      const params: (readonly [
        string,
        string
      ])[] = [];
      if (includeUnsupportedInRegion)
        params.push([
          'IncludeUnsupportedInRegion',
          'true',
        ],);
      if (token !== undefined)
        params.push([
          'NextToken',
          token,
        ],);
      return await askEc2({
        body: queryBody(
          'DescribeInstanceTypes',
          params,
        ),
        operation: 'DescribeInstanceTypes',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['InstanceTypes',],
    what,
  },);
}

/**
 What `aws ec2 describe-spot-price-history --product-descriptions Linux/UNIX --output json`
 prints, every page followed.

 @param options - bounds, region, instance types, start time, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsSpotPriceHistory({ instanceTypes: ['m7i.xlarge'], region: 'us-east-1', startTime: new Date().toISOString() });
 ```
 */
export async function describeAwsSpotPriceHistory({
  instanceTypes,
  productDescription = DEFAULT_SPOT_PRODUCT,
  startTime,
  ...options
}: AwsDirectReadOptions & {
  readonly instanceTypes: readonly string[];
  readonly productDescription?: string;
  readonly region: string;
  readonly startTime: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-spot-price-history in ${options.region}`;
  return await followPages({
    ask: async function askPage(token,) {
      /**
       Parameters of this page.
       */
      const params: (readonly [
        string,
        string
      ])[] = [
        [
          'StartTime',
          startTime
        ],
        [
          'ProductDescription.1',
          productDescription
        ],
      ];
      for (const [
        index,
        instanceType,
      ] of instanceTypes.entries()) {
        params.push([
          `InstanceType.${String(index + 1,)}`,
          instanceType,
        ],);
      }
      if (token !== undefined)
        params.push([
          'NextToken',
          token,
        ],);
      return await askEc2({
        body: queryBody(
          'DescribeSpotPriceHistory',
          params,
        ),
        operation: 'DescribeSpotPriceHistory',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['SpotPriceHistory',],
    what,
  },);
}

/**
 What `aws ec2 describe-instances --output json` prints for the given filters,
 every page followed.

 @param options - bounds, region, filters, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsInstances({ filters: [{ name: 'instance-state-name', values: ['running'] }], region: 'us-east-1' });
 ```
 */
export async function describeAwsInstances({
  filters = [],
  ...options
}: AwsDirectReadOptions & {
  readonly filters?: readonly AwsInstanceFilter[];
  readonly region: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-instances in ${options.region}`;
  return await followPages({
    ask: async function askPage(token,) {
      /**
       Parameters of this page.
       */
      const params: (readonly [
        string,
        string
      ])[] = [];
      for (const [
        index,
        filter,
      ] of filters.entries()) {
        /**
         One-based number of this filter.
         */
        const filterNumber = index + 1;
        params.push([
          `Filter.${String(filterNumber,)}.Name`,
          filter.name,
        ],);
        for (const [
          valueIndex,
          value,
        ] of filter.values
          .entries()) {
          params.push([
            `Filter.${String(filterNumber,)}.Value.${String(valueIndex + 1,)}`,
            value,
          ],);
        }
      }
      if (token !== undefined)
        params.push([
          'NextToken',
          token,
        ],);
      return await askEc2({
        body: queryBody(
          'DescribeInstances',
          params,
        ),
        operation: 'DescribeInstances',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Reservations',],
    what,
  },);
}


//endregion EC2 reads
