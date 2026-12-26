/**
 The direct reader of one EC2 read, or why there is none.

 `ec2ReadOf` translates `describe-regions`, `describe-instance-types`,
 `describe-spot-price-history` and `describe-instances` into their readers, and
 says `not-known` or `not-understood` for anything else, which sends the read
 back to the `aws` command.

 @module
 */


import {
  describeAwsImages,
  describeAwsInstances,
  describeAwsInstanceTypes,
  describeAwsLaunchTemplates,
  describeAwsRegions,
  describeAwsSecurityGroups,
  describeAwsSpotPriceHistory,
  describeAwsVpcs,
} from './aws-direct-reads.ts';
import type {
  AwsInstanceFilter,
} from './aws-direct-read-types.ts';
import {
  instanceFilterOf,
  NO_INSTANCE_FILTER,
  NO_OPTION_WORDS,
  onlyOptions,
  wordsAfterOption,
  type DirectRead,
} from './read-aws-options.ts';

//region EC2

/**
 The direct reader of one EC2 read, or why there is none.

 @param args - the call's words after service and operation

 @param region - region asked

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated

 @example
 ```ts
 ec2ReadOf({ args: ['describe-regions'], region: 'us-east-1' });
 ```
 */
export function ec2ReadOf({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): DirectRead {
  /**
   Operation word.
   */
  const [operation, ...rest] = args;
  if (operation === 'describe-regions') {
    if (rest.length > 0)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await describeAwsRegions({
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'describe-instance-types') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 0,
        min: 0,
        name: '--include-unsupported-in-region',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Whether unsupported types are included.
     */
    const includeUnsupportedInRegion = rest.includes('--include-unsupported-in-region',);
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await describeAwsInstanceTypes({
          includeUnsupportedInRegion,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'describe-spot-price-history') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--start-time',
        },
        {
          max: 1,
          min: 1,
          name: '--product-descriptions',
        },
        {
          max: Number.POSITIVE_INFINITY,
          min: 1,
          name: '--instance-types',
        },
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Start time asked.
     */
    const startTime = wordsAfterOption({
      args: rest,
      option: '--start-time',
    },);
    /**
     Instance types asked.
     */
    const instanceTypes = wordsAfterOption({
      args: rest,
      option: '--instance-types',
    },);
    if ((startTime === NO_OPTION_WORDS) || (startTime.length === 0)
      || (instanceTypes === NO_OPTION_WORDS)
      || (instanceTypes.length === 0))
      return { kind: 'not-understood', };
    /**
     Product descriptions asked.
     */
    const productDescriptions = wordsAfterOption({
      args: rest,
      option: '--product-descriptions',
    },);
    /**
     The one product description asked, when one is named.
     */
    const productDescription = (productDescriptions === NO_OPTION_WORDS)
      ? undefined
      : productDescriptions[0];
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await describeAwsSpotPriceHistory({
          instanceTypes,
          ...((productDescription === undefined) ? {} : { productDescription, }),
          region,
          ...((signal === undefined) ? {} : { signal, }),
          startTime: startTime[0] ?? '',
        },);
      },
    };
  }
  if (operation === 'describe-instances') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: Number.POSITIVE_INFINITY,
        min: 0,
        name: '--filters',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Filter words.
     */
    const namedFilters = wordsAfterOption({
      args: rest,
      option: '--filters',
    },);
    /**
     Filter words.
     */
    const filterWords = (namedFilters === NO_OPTION_WORDS) ? [] : namedFilters;
    /**
     Parsed filters.
     */
    const filters: AwsInstanceFilter[] = [];
    for (const word of filterWords) {
      /**
       Filter the word names.
       */
      const filter = instanceFilterOf(word,);
      if (filter === NO_INSTANCE_FILTER)
        return { kind: 'not-understood', };
      filters.push(filter,);
    }
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await describeAwsInstances({
          filters,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if ((operation === 'describe-security-groups') || (operation === 'describe-vpcs')
    || (operation === 'describe-launch-templates')) {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: Number.POSITIVE_INFINITY,
        min: 0,
        name: '--filters',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Filter words.
     */
    const namedFilters = wordsAfterOption({
      args: rest,
      option: '--filters',
    },);
    /**
     Filter words.
     */
    const filterWords = (namedFilters === NO_OPTION_WORDS) ? [] : namedFilters;
    /**
     Parsed filters.
     */
    const filters: AwsInstanceFilter[] = [];
    for (const word of filterWords) {
      /**
       Filter the word names.
       */
      const filter = instanceFilterOf(word,);
      if (filter === NO_INSTANCE_FILTER)
        return { kind: 'not-understood', };
      filters.push(filter,);
    }
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        if (operation === 'describe-security-groups')
          return await describeAwsSecurityGroups({
            filters,
            region,
            ...((signal === undefined) ? {} : { signal, }),
          },);
        if (operation === 'describe-vpcs')
          return await describeAwsVpcs({
            filters,
            region,
            ...((signal === undefined) ? {} : { signal, }),
          },);
        return await describeAwsLaunchTemplates({
          filters,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'describe-images') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: Number.POSITIVE_INFINITY,
          min: 1,
          name: '--owners',
        },
        {
          max: Number.POSITIVE_INFINITY,
          min: 0,
          name: '--filters',
        },
        {
          max: 1,
          min: 1,
          name: '--image-ids',
        },
      ],
    },))
      return { kind: 'not-understood', };
/**
 namedOwners of this change.
 */
    const namedOwners = wordsAfterOption({
      args: rest,
      option: '--owners',
    },);
/**
 namedFilters of this change.
 */
    const namedFilters = wordsAfterOption({
      args: rest,
      option: '--filters',
    },);
/**
 namedImageIds of this change.
 */
    const namedImageIds = wordsAfterOption({
      args: rest,
      option: '--image-ids',
    },);
/**
 owners of this change.
 */
    const owners = (namedOwners === NO_OPTION_WORDS) ? [] : namedOwners;
/**
 filterWords of this change.
 */
    const filterWords = (namedFilters === NO_OPTION_WORDS) ? [] : namedFilters;
/**
 imageIds of this change.
 */
    const imageIds = (namedImageIds === NO_OPTION_WORDS) ? [] : namedImageIds;
/**
 filters of this change.
 */
    const filters: AwsInstanceFilter[] = [];
    for (const word of filterWords) {
/**
 filter of this change.
 */
      const filter = instanceFilterOf(word,);
      if (filter === NO_INSTANCE_FILTER)
        return { kind: 'not-understood', };
      filters.push(filter,);
    }
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await describeAwsImages({
          filters,
          ...((imageIds.length === 0) ? {} : { imageIds, }),
          ...((owners.length === 0) ? {} : { owners, }),
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  return { kind: 'not-known', };
}

//endregion EC2
