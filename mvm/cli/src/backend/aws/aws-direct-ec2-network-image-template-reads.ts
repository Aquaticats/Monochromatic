/**
 Direct EC2 Query reads of what machines stand on (security groups, networks,
 images and launch templates), answered in the CLI's JSON shape.

 @module
 */

import type {
  AwsDirectReadOptions,
  AwsInstanceFilter,
} from './aws-direct-read-types.ts';
import {
  askEc2,
  filterParams,
  followPages,
  queryBody,
} from './aws-direct-read-helpers.ts';

//region EC2 reads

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
