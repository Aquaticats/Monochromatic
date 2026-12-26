/**
 Reading Amazon through the direct HTTPS path when it serves the call, and
 through the `aws` command with one line saying why when it does not.

 Every read of the backend asks here, so how a read goes is decided in one
 place:

 - With `MVM_AWS_COMMAND` set, every read goes through that command, as before:
   a test or a caller naming the command has only it to answer.
 - Otherwise a read the direct path knows goes over HTTPS.
 - A read the direct path does not know, a call whose arguments it does not
   understand, credentials it cannot obtain and an answer it cannot read fall
   back to the `aws` command, with one line saying why.
 - A refusal of Amazon's, including an ended sign-in and a throttling that
   outlasted its attempts, is the answer: it is thrown as today and Amazon is
   not asked again through the command.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AWS_COMMAND_ENV, } from './config.ts';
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
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import { maskAwsText, } from './masking.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import { runAws, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Arguments

/**
 What one read of a service operation is asked with.

 @example
 ```ts
 const read: AwsRead = { args: ['ec2', 'describe-regions'], region: 'us-east-1' };
 ```
 */
export type AwsRead = {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
};

/**
 The words after an option, up to the next option.

 @param args - the call's words after service and operation

 @param option - option such as `--quota-code`

 @returns its words, or `undefined` when the option is absent or repeated
 */
function wordsAfterOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): readonly string[] | undefined {
  /**
   Where the option stands.
   */
  const start = args.indexOf(option,);
  if (start === (-1))
    return undefined;
  if (args.indexOf(
    option,
    start + 1,
  ) !== (-1))
    return undefined;
  /**
   Words after the option.
   */
  const rest = args.slice(start + 1,);
  /**
   Where the next option starts.
   */
  const next = rest.findIndex(function isOption(word,) {
    return word.startsWith('--',);
  },);
  return (next === (-1)) ? rest : rest.slice(
    0,
    next,
  );
}

/**
 Whether every word of a call is covered by the named options and their value
 counts.

 @param args - the call's words after service and operation

 @param options - option name and the least and most words it takes

 @returns whether nothing else stands in the words
 */
function onlyOptions({
  args,
  options,
}: {
  readonly args: readonly string[];
  readonly options: readonly {
    readonly max: number;
    readonly min: number;
    readonly name: string;
  }[];
},): boolean {
  /**
   Position being read.
   */
  let at = 0;
  while (at < args.length) {
    /**
     Option word at this position.
     */
    const word = args[at];
    /**
     Definition of that option, when it is one of these.
     */
    const option = options.find(function named(candidate,) {
      return candidate.name === word;
    },);
    if (option === undefined)
      return false;
    at += 1;
    /**
     Words following the option before the next option.
     */
    const following = args.slice(at,)
      .findIndex(function isOption(next,) {
        return next.startsWith('--',);
      },);
    /**
     How many words this option was given.
     */
    const given = (following === (-1)) ? args.length - at : following;
    if ((given < option.min) || (given > option.max))
      return false;
    at += given;
  }
  return true;
}

//endregion Arguments

//region Translation

/**
 What the direct path can do with one read.

 `not-known` is a call it does not know, `not-understood` is one of its calls
 with arguments it does not translate, and `run` is the reader to ask.
 */
type DirectRead =
  | { readonly kind: 'not-known' }
    | { readonly kind: 'not-understood' }
    | { readonly kind: 'run'; readonly run: () => Promise<unknown> };

/**
 Parses one EC2 instance filter of the command line.

 @param word - one `Name=...,Values=...` word

 @returns the filter, or `undefined` when the word is not one
 */
function instanceFilterOf(word: string,): AwsInstanceFilter | undefined {
  if (!word.startsWith('Name=',))
    return undefined;
  /**
   Where the values list starts.
   */
  const valuesAt = word.indexOf(',Values=',);
  if (valuesAt === (-1))
    return undefined;
  /**
   The filter's name.
   */
  const name = word.slice(
    'Name='.length,
    valuesAt,
  );
  if (name === '')
    return undefined;
  /**
   The filter's values.
   */
  const values = word.slice(valuesAt + ',Values='.length,)
    .split(',',);
  return {
    name,
    values,
  };
}

/**
 Parses one price list filter of the command line.

 @param word - one `Type=...,Field=...,Value=...` word

 @returns the filter, or `undefined` when the word is not one
 */
function priceFilterOf(word: string,): AwsPriceFilter | undefined {
  /**
   Fields parsed so far by key.
   */
  const fields = new Map<string, string>();
  for (const part of word.split(',',)) {
    /**
     Where the first `=` stands.
     */
    const equals = part.indexOf('=',);
    if (equals <= 0)
      return undefined;
    fields.set(
      part.slice(
        0,
        equals,
      ),
      part.slice(equals + 1,),
    );
  }
  for (const key of fields.keys()) {
    if (!['Field', 'Type', 'Value',].includes(key,))
      return undefined;
  }
  /**
   The filter's field name.
   */
  const field = fields.get('Field',);
  /**
   The filter's value.
   */
  const value = fields.get('Value',);
  if ((field === undefined) || (value === undefined))
    return undefined;
  /**
   The filter's type, when the word names one.
   */
  const type = fields.get('Type',);
  return {
    field,
    ...((type === undefined) ? {} : { type, }),
    value,
  };
}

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

 @param read - service, operation, their options and the region

 @returns the reader, or that the call or its arguments are not translated
 */
function directReadOf({ args, region, signal, }: AwsRead,): DirectRead {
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

//region Reading

/**
 Whether a refusal of Amazon's, or an ended sign-in, is the answer itself rather
 than a reason to ask the command again.

 @param error - what the direct path threw

 @returns whether it is thrown on unchanged
 */
function isTheAnswer(error: unknown,): boolean {
  if (error instanceof AwsSignInError)
    return true;
  return (error instanceof AwsCallError)
    && (amazonCodeOf(error.message,) !== '');
}

/**
 The words of a fallback line: why the direct path could not serve the read.

 @param error - what the direct path threw

 @returns safe text naming the failure
 */
function fallbackReason(error: unknown,): string {
  if (error instanceof AwsCallError)
    return maskAwsText(error.message,);
  return maskAwsText(caughtValueText(error,),);
}

/**
 Reads one Amazon answer: over HTTPS when the direct path serves the call,
 otherwise through the `aws` command with one line saying why.

 @param read - service, operation, their options and the region

 @returns the CLI-shaped answer

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses, or the command fails

 @example
 ```ts
 const regions = await readAws({ args: ['ec2', 'describe-regions'], region: 'us-east-1' });
 ```
 */
export async function readAws(read: AwsRead,): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `${read.args.slice(
    0,
    2,
  )
    .join(' ',)} in ${read.region}`;
  if (((process.env[AWS_COMMAND_ENV] ?? '') !== '')) {
    l.debug(`aws ${what}: ${AWS_COMMAND_ENV} names the command, so it runs this read`,);
    return await runAws(read,);
  }
  /**
   What the direct path does with this call.
   */
  const direct = directReadOf(read,);
  if (direct.kind === 'not-known') {
    l.warn(`the Amazon read ${what} cannot go over HTTPS (the direct Amazon path does not know this call), so aws runs it`,);
    return await runAws(read,);
  }
  if (direct.kind === 'not-understood') {
    l.warn(`the Amazon read ${what} cannot go over HTTPS (the direct Amazon path does not understand these arguments), so aws runs it`,);
    return await runAws(read,);
  }
  try {
    l.debug(`aws ${what}: asking over HTTPS`,);
    return await direct.run();
  }
  catch (error: unknown) {
    if (isTheAnswer(error,))
      throw error;
    l.warn(`the Amazon read ${what} cannot go over HTTPS (${fallbackReason(error,)}), so aws runs it`,);
    return await runAws(read,);
  }
}

//endregion Reading
