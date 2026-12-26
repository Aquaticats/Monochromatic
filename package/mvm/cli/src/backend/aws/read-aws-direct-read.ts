/**
 Choosing the direct reader of one read call, or saying that the direct path
 does not know the call or its arguments.

 @module
 */

import {
  describeAwsInstances,
  describeAwsInstanceTypes,
  describeAwsRegions,
  describeAwsSpotPriceHistory,
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsServiceQuotas,
} from './aws-direct-reads.ts';
import type {
  AwsInstanceFilter,
  AwsPriceFilter,
} from './aws-direct-read-types.ts';
import {
  instanceFilterOf,
  onlyOptions,
  priceFilterOf,
  wordsAfterOption,
  type AwsRead,
} from './read-aws-options.ts';

//region Translation

/**
 What the direct path can do with one read.

 `not-known` is a call it does not know, `not-understood` is one of its calls
 with arguments it does not translate, and `run` is the reader to ask.
 */
export type DirectRead =
  | { readonly kind: 'not-known' }
    | { readonly kind: 'not-understood' }
    | { readonly kind: 'run'; readonly run: () => Promise<unknown> };

/**
 The direct reader of one EC2 read, or why there is none.

 @param args - the call's words after service and operation

 @param region - region asked

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated
 */
function ec2ReadOf({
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
      run: async function run() {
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
      run: async function run() {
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
    if ((startTime === undefined) || (startTime[0] === undefined)
      || (instanceTypes === undefined) || (instanceTypes.length === 0))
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
    const productDescription = productDescriptions?.[0];
    return {
      kind: 'run',
      run: async function run() {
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
    const filterWords = wordsAfterOption({
      args: rest,
      option: '--filters',
    },) ?? [];
    /**
     Parsed filters.
     */
    const filters: AwsInstanceFilter[] = [];
    for (const word of filterWords) {
      /**
       Filter the word names.
       */
      const filter = instanceFilterOf(word,);
      if (filter === undefined)
        return { kind: 'not-understood', };
      filters.push(filter,);
    }
    return {
      kind: 'run',
      run: async function run() {
        return await describeAwsInstances({
          filters,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  return { kind: 'not-known', };
}

/**
 The direct reader of one Service Quotas read, or why there is none.

 @param args - the call's words after service and operation

 @param region - region asked

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated
 */
function serviceQuotasReadOf({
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
  if ((operation !== 'list-service-quotas') && (operation !== 'get-aws-default-service-quota'))
    return { kind: 'not-known', };
  if (!onlyOptions({
    args: rest,
    options: [
      {
        max: 1,
        min: 1,
        name: '--service-code',
      },
      {
        max: 1,
        min: 1,
        name: '--quota-code',
      },
    ],
  },))
    return { kind: 'not-understood', };
  /**
   Quota code asked.
   */
  const quotaCode = wordsAfterOption({
    args: rest,
    option: '--quota-code',
  },)?.[0];
  if (quotaCode === undefined)
    return { kind: 'not-understood', };
  /**
   Service code asked.
   */
  const serviceCode = wordsAfterOption({
    args: rest,
    option: '--service-code',
  },)?.[0];
  return {
    kind: 'run',
    run: async function run() {
      return await ((operation === 'list-service-quotas')
        ? listAwsServiceQuotas({
          quotaCode,
          region,
          ...((serviceCode === undefined) ? {} : { serviceCode, }),
          ...((signal === undefined) ? {} : { signal, }),
        },)
        : getAwsDefaultServiceQuota({
          quotaCode,
          region,
          ...((serviceCode === undefined) ? {} : { serviceCode, }),
          ...((signal === undefined) ? {} : { signal, }),
        },));
    },
  };
}

/**
 The direct reader of one price list read, or why there is none.

 @param args - the call's words after service and operation

 @param region - region asked

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated
 */
function pricingReadOf({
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
  if (operation !== 'get-products')
    return { kind: 'not-known', };
  if (!onlyOptions({
    args: rest,
    options: [
      {
        max: 1,
        min: 1,
        name: '--service-code',
      },
      {
        max: Number.POSITIVE_INFINITY,
        min: 0,
        name: '--filters',
      },
    ],
  },))
    return { kind: 'not-understood', };
  /**
   Filter words.
   */
  const filterWords = wordsAfterOption({
    args: rest,
    option: '--filters',
  },) ?? [];
  /**
   Parsed filters.
   */
  const filters: AwsPriceFilter[] = [];
  for (const word of filterWords) {
    /**
     Filter the word names.
     */
    const filter = priceFilterOf(word,);
    if (filter === undefined)
      return { kind: 'not-understood', };
    filters.push(filter,);
  }
  /**
   Service code asked.
   */
  const serviceCode = wordsAfterOption({
    args: rest,
    option: '--service-code',
  },)?.[0];
  return {
    kind: 'run',
    run: async function run() {
      return await getAwsProducts({
        filters,
        region,
        ...((serviceCode === undefined) ? {} : { serviceCode, }),
        ...((signal === undefined) ? {} : { signal, }),
      },);
    },
  };
}

/**
 Picks the direct reader of one read call.

 @param args - service, operation and their options

 @param region - region asked

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated
 */
export function directReadOf({ args, region, signal, }: AwsRead,): DirectRead {
  /**
   Service word.
   */
  const [service, operation, ...rest] = args;
  if ((service === undefined) || (operation === undefined))
    return { kind: 'not-known', };
  /**
   The words after service and operation.
   */
  const operationArgs = [operation, ...rest,];
  if (service === 'ec2')
    return ec2ReadOf({
      args: operationArgs,
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  if (service === 'service-quotas')
    return serviceQuotasReadOf({
      args: operationArgs,
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  if (service === 'pricing')
    return pricingReadOf({
      args: operationArgs,
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  return { kind: 'not-known', };
}

//endregion Translation
