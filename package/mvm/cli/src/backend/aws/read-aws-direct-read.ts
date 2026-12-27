/**
 Choosing the direct reader of one read call, or saying that the direct path
 does not know the call or its arguments.

 @module
 */

import {
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsSchedules,
  listAwsServiceQuotas,
} from './aws-direct-reads.ts';
import type { AwsPriceFilter, } from './aws-direct-read-types.ts';
import { ec2ReadOf, } from './read-aws-ec2-read.ts';
import { iamStsReadOf, } from './read-aws-iam-sts-read.ts';
import {
  NO_OPTION_WORDS,
  NO_PRICE_FILTER,
  onlyOptions,
  priceFilterOf,
  wordsAfterOption,
  type AwsRead,
  type DirectRead,
} from './read-aws-options.ts';

//region Translation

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
  const quotaWords = wordsAfterOption({
    args: rest,
    option: '--quota-code',
  },);
  /**
   Quota code asked.
   */
  const quotaCode = (quotaWords === NO_OPTION_WORDS) ? undefined : quotaWords[0];
  if (quotaCode === undefined)
    return { kind: 'not-understood', };
  /**
   Service code asked.
   */
  const serviceWords = wordsAfterOption({
    args: rest,
    option: '--service-code',
  },);
  /**
   Service code asked.
   */
  const serviceCode = (serviceWords === NO_OPTION_WORDS) ? undefined : serviceWords[0];
  return {
    kind: 'run',
    run: async function run(): Promise<unknown> {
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
  const filters: AwsPriceFilter[] = [];
  for (const word of filterWords) {
    /**
     Filter the word names.
     */
    const filter = priceFilterOf(word,);
    if (filter === NO_PRICE_FILTER)
      return { kind: 'not-understood', };
    filters.push(filter,);
  }
  /**
   Service code asked.
   */
  const serviceNamed = wordsAfterOption({
    args: rest,
    option: '--service-code',
  },);
  /**
   Service code asked.
   */
  const serviceCode = (serviceNamed === NO_OPTION_WORDS) ? undefined : serviceNamed[0];
  return {
    kind: 'run',
    run: async function run(): Promise<unknown> {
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

 @example
 ```ts
 directReadOf({ args: ['ec2', 'describe-regions'], region: 'us-east-1' });
 ```
 */
export function directReadOf({
  args,
  region,
  signal,
}: AwsRead,): DirectRead {
  /**
   Service word.
   */
  const [
    service,
    operation,
    ...rest
  ] = args;
  if ((service === undefined) || (operation === undefined))
    return { kind: 'not-known', };
  /**
   The words after service and operation.
   */
  const operationArgs = [
    operation,
    ...rest,
  ];
  if (service === 'ec2')
    return ec2ReadOf({
      args: operationArgs,
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  if ((service === 'iam') || (service === 'sts'))
    return iamStsReadOf({
      args: operationArgs,
      service,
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
  if (service === 'scheduler') {
    if (operation !== 'list-schedules')
      return { kind: 'not-known', };
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--name-prefix',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Name prefix asked.
     */
    const prefixWords = wordsAfterOption({
      args: rest,
      option: '--name-prefix',
    },);
    if (prefixWords === NO_OPTION_WORDS)
      return { kind: 'not-understood', };
    /**
     Name prefix.
     */
    const namePrefix = prefixWords[0] ?? '';
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await listAwsSchedules({
          namePrefix,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  return { kind: 'not-known', };
}

//endregion Translation
