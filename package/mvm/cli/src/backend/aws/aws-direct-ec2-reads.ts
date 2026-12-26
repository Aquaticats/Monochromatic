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

 @param options - bounds, region and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsRegions({ region: 'us-east-1' });
 ```
 */
export async function describeAwsRegions(
  options: AwsDirectReadOptions & { readonly region?: string; } = {},
): Promise<unknown> {
  /**
   Region whose endpoint is asked.
   */
  const region = options.region ?? AWS_ACCOUNT_REGION;
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-regions in ${region}`;
  return await askEc2({
    body: queryBody({
      action: 'DescribeRegions',
      params: [],
    },),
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

 @param options - bounds, region and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsInstanceTypes({ includeUnsupportedInRegion: true, region: 'us-east-1' });
 ```
 */
export async function describeAwsInstanceTypes(
  options: AwsDirectReadOptions & {
    readonly includeUnsupportedInRegion?: boolean;
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Whether unsupported types are included.
   */
  const includeUnsupportedInRegion = options.includeUnsupportedInRegion ?? false;
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-instance-types in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters of this page before the paging token.
       */
      const params: readonly (readonly [
        string,
        string,
      ])[] = includeUnsupportedInRegion
        ? [
          [
            'IncludeUnsupportedInRegion',
            'true',
          ],
        ]
        : [];
      /**
       Parameters including the next page token when there is one.
       */
      const pageParams: readonly (readonly [
        string,
        string
      ])[] = (request.token === undefined)
        ? params
        : [
          ...params,
          [
            'NextToken',
            request.token,
          ],
        ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeInstanceTypes',
          params: pageParams,
        },),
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

 @param options - bounds, region, instance types, start time and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsSpotPriceHistory({ instanceTypes: ['m7i.xlarge'], region: 'us-east-1', startTime: new Date().toISOString() });
 ```
 */
export async function describeAwsSpotPriceHistory(
  options: AwsDirectReadOptions & {
    readonly instanceTypes: readonly string[];
    readonly productDescription?: string;
    readonly region: string;
    readonly startTime: string;
  },
): Promise<unknown> {
  /**
   Product description asked.
   */
  const productDescription = options.productDescription ?? DEFAULT_SPOT_PRODUCT;
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-spot-price-history in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters of this page before the paging token.
       */
      const params: readonly (readonly [
        string,
        string,
      ])[] = [
        [
          'StartTime',
          options.startTime,
        ],
        [
          'ProductDescription.1',
          productDescription,
        ],
        ...options.instanceTypes
          .map(function instanceTypeParam(
            instanceType,
            index,
          ) {
            return [
              `InstanceType.${String(index + 1,)}`,
              instanceType,
            ] as const;
          },),
      ];
      /**
       Parameters including the next page token when there is one.
       */
      const pageParams: readonly (readonly [
        string,
        string
      ])[] = (request.token === undefined)
        ? params
        : [
          ...params,
          [
            'NextToken',
            request.token,
          ],
        ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeSpotPriceHistory',
          params: pageParams,
        },),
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

 @param options - bounds, region, filters and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsInstances({ filters: [{ name: 'instance-state-name', values: ['running'] }], region: 'us-east-1' });
 ```
 */
export async function describeAwsInstances(
  options: AwsDirectReadOptions & {
    readonly filters?: readonly AwsInstanceFilter[];
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Filters asked.
   */
  const filters = options.filters ?? [];
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-instances in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters of this page before the paging token.
       */
      const params: readonly (readonly [
        string,
        string,
      ])[] = filters.flatMap(function filterParams(
        filter,
        index,
      ) {
        /**
         One-based number of this filter.
         */
        const filterNumber = String(index + 1,);
        return [
          [
            `Filter.${filterNumber}.Name`,
            filter.name,
          ] as const,
          ...filter.values
            .map(function filterValue(
              value,
              valueIndex,
            ) {
              return [
                `Filter.${filterNumber}.Value.${String(valueIndex + 1,)}`,
                value,
              ] as const;
            },),
        ];
      },);
      /**
       Parameters including the next page token when there is one.
       */
      const pageParams: readonly (readonly [
        string,
        string
      ])[] = (request.token === undefined)
        ? params
        : [
          ...params,
          [
            'NextToken',
            request.token,
          ],
        ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeInstances',
          params: pageParams,
        },),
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

/**
 Parameters of a list of filters.

 @param filters - filters asked

 @returns flattened query parameters
 */
function filterParams(filters: readonly AwsInstanceFilter[],): readonly (readonly [
  string,
  string
])[] {
  return filters.flatMap(function oneFilter(
    filter,
    index
  ) {
    /**
     One-based number of this filter.
     */
    const filterNumber = String(index + 1,);
    return [
      [
        `Filter.${filterNumber}.Name`,
        filter.name,
      ] as const,
      ...filter.values
        .map(function oneValue(value, valueIndex) {
        return [
          `Filter.${filterNumber}.Value.${String(valueIndex + 1,)}`,
          value,
        ] as const;
      },),
    ];
  },);
}

/**
 What `aws ec2 describe-security-groups --output json` prints, every page followed.

 @param options - bounds, region, filters and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsSecurityGroups({ filters: [{ name: 'group-name', values: ['mvm-no-inbound'] }], region: 'us-east-1' });
 ```
 */
export async function describeAwsSecurityGroups(
  options: AwsDirectReadOptions & {
    readonly filters?: readonly AwsInstanceFilter[];
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Filters asked.
   */
  const filters = options.filters ?? [];
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-security-groups in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters including the paging token when there is one.
       */
      const params = [
        ...filterParams(filters,),
        ...((request.token === undefined) ? [] : [[
          'NextToken',
          request.token,
        ] as const]),
      ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeSecurityGroups',
          params,
        },),
        operation: 'DescribeSecurityGroups',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['SecurityGroups',],
    what,
  },);
}

/**
 What `aws ec2 describe-vpcs --output json` prints, every page followed.

 @param options - bounds, region, filters and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsVpcs({ filters: [{ name: 'is-default', values: ['true'] }], region: 'us-east-1' });
 ```
 */
export async function describeAwsVpcs(
  options: AwsDirectReadOptions & {
    readonly filters?: readonly AwsInstanceFilter[];
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Filters asked.
   */
  const filters = options.filters ?? [];
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-vpcs in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters including the paging token when there is one.
       */
      const params = [
        ...filterParams(filters,),
        ...((request.token === undefined) ? [] : [[
          'NextToken',
          request.token,
        ] as const]),
      ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeVpcs',
          params,
        },),
        operation: 'DescribeVpcs',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Vpcs',],
    what,
  },);
}

/**
 What `aws ec2 describe-images --output json` prints, every page followed.

 @param options - bounds, region, filters, owners, image ids and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsImages({ filters: [{ name: 'state', values: ['available'] }], owners: ['self'], region: 'us-east-1' });
 ```
 */
export async function describeAwsImages(
  options: AwsDirectReadOptions & {
    readonly filters?: readonly AwsInstanceFilter[];
    readonly imageIds?: readonly string[];
    readonly owners?: readonly string[];
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Filters asked.
   */
  const filters = options.filters ?? [];
  /**
   Image owners asked.
   */
  const owners = options.owners ?? [];
  /**
   Image ids asked.
   */
  const imageIds = options.imageIds ?? [];
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-images in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters including the paging token when there is one.
       */
      const params: readonly (readonly [
        string,
        string
      ])[] = [
        ...filterParams(filters,),
        ...owners.map(function oneOwner(
          owner,
          index
        ) {
          return [
            `Owner.${String(index + 1,)}`,
            owner,
          ] as const;
        },),
        ...imageIds.map(function oneId(
          id,
          index
        ) {
          return [
            `ImageId.${String(index + 1,)}`,
            id,
          ] as const;
        },),
        ...((request.token === undefined) ? [] : [[
          'NextToken',
          request.token,
        ] as const]),
      ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeImages',
          params,
        },),
        operation: 'DescribeImages',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Images',],
    what,
  },);
}

/**
 What `aws ec2 describe-launch-templates --output json` prints, every page followed.

 @param options - bounds, region, filters and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await describeAwsLaunchTemplates({ filters: [{ name: 'tag:mvm', values: ['true'] }], region: 'us-east-1' });
 ```
 */
export async function describeAwsLaunchTemplates(
  options: AwsDirectReadOptions & {
    readonly filters?: readonly AwsInstanceFilter[];
    readonly region: string;
  },
): Promise<unknown> {
  /**
   Filters asked.
   */
  const filters = options.filters ?? [];
  /**
   The call as messages name it.
   */
  const what = `ec2 describe-launch-templates in ${options.region}`;
  return await followPages({
    ask: async function askPage(request,) {
      /**
       Parameters including the paging token when there is one.
       */
      const params = [
        ...filterParams(filters,),
        ...((request.token === undefined) ? [] : [[
          'NextToken',
          request.token,
        ] as const]),
      ];
      return await askEc2({
        body: queryBody({
          action: 'DescribeLaunchTemplates',
          params,
        },),
        operation: 'DescribeLaunchTemplates',
        options,
        region: options.region,
        service: 'ec2',
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['LaunchTemplates',],
    what,
  },);
}

//endregion EC2 reads
