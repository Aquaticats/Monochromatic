/**
 The seven Amazon reads of these steps, asked directly over HTTPS and answered
 in the shape the AWS CLI prints for each, all pages followed.

 No caller uses these yet: the switch is the next step.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  AWS_ACCOUNT_REGION,
} from './config.ts';
import type { AwsCredentialsProvider, } from './aws-credentials.ts';
import {
  sendAwsRequest,
  type AwsAnswerProtocol,
  type AwsDirectService,
} from './aws-request.ts';
import {
  parseEc2Answer,
  type Ec2AnswerOperation,
} from './ec2-answer.ts';
import { AwsCallError, } from './failure.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Version of the EC2 Query API these reads send.
 */
const EC2_API_VERSION = '2016-11-15';

/**
 Service code of EC2 in Service Quotas and of EC2 in the Price List Query API.
 */
const EC2_SERVICE_CODE = 'ec2';
const EC2_PRICE_SERVICE_CODE = 'AmazonEC2';

/**
 Product description of Linux spot prices.
 */
const DEFAULT_SPOT_PRODUCT = 'Linux/UNIX';

/**
 Target prefix of Service Quotas.
 */
const SERVICE_QUOTAS_TARGET_PREFIX = 'ServiceQuotasV20190624';

/**
 Target prefix of the Price List Query API.
 */
const PRICING_TARGET_PREFIX = 'AWSPriceListService';

//endregion Constants

//region Types

/**
 Bounds and dependencies every direct read shares.
 */
export type AwsDirectReadOptions = {
  /**
   Credentials provider, or the shared one when omitted.
   */
  readonly credentials?: AwsCredentialsProvider;
  /**
   Function that waits the given milliseconds; tests record its calls.
   */
  readonly pause?: (milliseconds: number,) => Promise<void>;
  /**
   Abort signal that ends the read.
   */
  readonly signal?: AbortSignal;
};

/**
 One filter of an EC2 instance listing: its name and values.

 @example
 ```ts
 const filter: AwsInstanceFilter = { name: 'instance-state-name', values: ['running'] };
 ```
 */
export type AwsInstanceFilter = {
  readonly name: string;
  readonly values: readonly string[];
};

/**
 One filter of a price list query.

 @example
 ```ts
 const filter: AwsPriceFilter = { field: 'regionCode', value: 'us-east-1' };
 ```
 */
export type AwsPriceFilter = {
  readonly field: string;
  /**
   Filter type; `TERM_MATCH` when omitted.
   */
  readonly type?: string;
  readonly value: string;
};

//endregion Types

//region Helpers

/**
 Builds an EC2 Query form body.

 @param action - operation name

 @param params - parameters in order

 @returns the URL-encoded body
 */
function queryBody(action: string, params: readonly (readonly [string, string])[],): string {
  /**
   Form body with its first fields.
   */
  const body = new URLSearchParams([
    ['Action', action],
    ['Version', EC2_API_VERSION],
  ],);
  for (const [name, value] of params)
    body.append(name, value,);
  return body.toString();
}

/**
 Reads a JSON protocol answer into its parsed value.

 @param text - response body

 @param what - the call, as messages name it

 @returns the parsed JSON value

 @throws {@link AwsCallError} when the body is not JSON
 */
function parseJsonAnswer(text: string, what: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error: unknown) {
    // The parser's message quotes the body, which can hold identifiers, so only its class is logged.
    l.debug(`aws ${what}: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
    throw new AwsCallError(`aws ${what} printed something that is not JSON`,);
  }
}

/**
 The token of the next page of an answer, when it carries one.

 @param page - one parsed page

 @returns the token, or undefined
 */
function nextTokenOf(page: unknown,): string | undefined {
  if (!isRecord(page,))
    return undefined;
  /**
   Token field of this answer.
   */
  const token = page.NextToken;
  return ((typeof token) === 'string') && (token !== '') ? token : undefined;
}

/**
 Asks the pages of one read, merging its list and keeping non-aggregate fields
 from the first page, as the AWS CLI's paginator prints them.

 @param ask - asks one page, given the next token or undefined

 @param resultKeys - list keys whose entries are merged

 @param firstPageKeys - keys copied from the first page only

 @param what - the call, as messages name it

 @returns the CLI's merged JSON object

 @throws {@link AwsCallError} when a page is not an object or repeats its token
 */
async function followPages({
  ask,
  firstPageKeys,
  resultKeys,
  what,
}: {
  readonly ask: (token: string | undefined,) => Promise<unknown>;
  readonly firstPageKeys: readonly string[];
  readonly resultKeys: readonly string[];
  readonly what: string;
},): Promise<unknown> {
  /**
   Merged result built page by page.
   */
  const complete: Record<string, unknown> = {};
  /**
   Token of the page to ask next.
   */
  let token: string | undefined;
  /**
   Token that brought the previous page, to refuse a repeated one.
   */
  let previousToken: string | undefined;
  let first = true;
  for (;;) {
    // One page at a time: the next token is only known from this page.
    // oxlint-disable-next-line no-await-in-loop -- pages follow one after another
    const page = await ask(token,);
    if (!isRecord(page,))
      return page;
    for (const key of resultKeys) {
      /**
       Value of this key on this page.
       */
      const value = page[key];
      if (value === undefined)
        continue;
      /**
       Value already collected for this key.
       */
      const existing = complete[key];
      if (existing === undefined) {
        complete[key] = Array.isArray(value) ? [...value,] : value;
        continue;
      }
      if (Array.isArray(existing,) && Array.isArray(value,))
        existing.push(...value,);
    }
    if (first) {
      first = false;
      for (const key of firstPageKeys) {
        if (page[key] !== undefined)
          complete[key] = page[key];
      }
    }
    token = nextTokenOf(page,);
    if (token === undefined)
      return complete;
    if (token === previousToken) {
      throw new AwsCallError(
        `aws ${what} answered the same next page token twice`,
      );
    }
    previousToken = token;
  }
}

/**
 Sends one EC2 Query read and parses its answer.

 @param options - service call details

 @returns the CLI-shaped parsed answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is unusable

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended
 */
async function askEc2({
  body,
  operation,
  options,
  region,
  service,
  what,
}: {
  readonly body: string;
  readonly operation: Ec2AnswerOperation;
  readonly options: AwsDirectReadOptions;
  readonly region: string;
  readonly service: AwsDirectService;
  readonly what: string;
},): Promise<unknown> {
  /**
   Signed 2xx answer.
   */
  const answer = await sendAwsRequest({
    body,
    ...((options.credentials === undefined) ? {} : { credentials: options.credentials, }),
    operation,
    ...((options.pause === undefined) ? {} : { pause: options.pause, }),
    protocol: 'query',
    read: true,
    region,
    service,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    what,
  },);
  return parseEc2Answer({
    operation,
    text: answer.text,
    what,
  },);
}

//endregion Helpers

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
      const params: (readonly [string, string])[] = [];
      if (includeUnsupportedInRegion)
        params.push(['IncludeUnsupportedInRegion', 'true',],);
      if (token !== undefined)
        params.push(['NextToken', token,],);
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
      const params: (readonly [string, string])[] = [
        ['StartTime', startTime],
        ['ProductDescription.1', productDescription],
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
        params.push(['NextToken', token,],);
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
      const params: (readonly [string, string])[] = [];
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
        ] of filter.values.entries()) {
          params.push([
            `Filter.${String(filterNumber,)}.Value.${String(valueIndex + 1,)}`,
            value,
          ],);
        }
      }
      if (token !== undefined)
        params.push(['NextToken', token,],);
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

//region JSON reads

/**
 Sends one JSON protocol read and parses its answer.

 @param request - service call details and one page's body object

 @returns the parsed JSON answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is not JSON

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended
 */
async function askJson({
  bodyObject,
  operation,
  options,
  protocol,
  region,
  service,
  target,
  what,
}: {
  readonly bodyObject: unknown;
  readonly operation: string;
  readonly options: AwsDirectReadOptions;
  readonly protocol: AwsAnswerProtocol;
  readonly region: string;
  readonly service: AwsDirectService;
  readonly target: string;
  readonly what: string;
},): Promise<unknown> {
  /**
   Signed 2xx answer.
   */
  const answer = await sendAwsRequest({
    body: JSON.stringify(bodyObject,),
    ...((options.credentials === undefined) ? {} : { credentials: options.credentials, }),
    operation,
    ...((options.pause === undefined) ? {} : { pause: options.pause, }),
    protocol,
    read: true,
    region,
    service,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    target,
    what,
  },);
  return parseJsonAnswer(
    answer.text,
    what,
  );
}

/**
 What `aws service-quotas list-service-quotas --service-code ec2 --quota-code <code> --output json`
 prints, every page followed.

 @param options - bounds, region, quota code, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await listAwsServiceQuotas({ quotaCode: 'L-1216C47A', region: 'us-east-1' });
 ```
 */
export async function listAwsServiceQuotas({
  quotaCode,
  serviceCode = EC2_SERVICE_CODE,
  ...options
}: AwsDirectReadOptions & {
  readonly quotaCode: string;
  readonly region: string;
  readonly serviceCode?: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `service-quotas list-service-quotas in ${options.region}`;
  /**
   AWS operation name.
   */
  const operation = 'ListServiceQuotas';
  return await followPages({
    ask: async function askPage(token,) {
      return await askJson({
        bodyObject: {
          ...((token === undefined) ? {} : { NextToken: token, }),
          QuotaCode: quotaCode,
          ServiceCode: serviceCode,
        },
        operation,
        options,
        protocol: 'json',
        region: options.region,
        service: 'servicequotas',
        target: `${SERVICE_QUOTAS_TARGET_PREFIX}.${operation}`,
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Quotas',],
    what,
  },);
}

/**
 What `aws service-quotas get-aws-default-service-quota --service-code ec2 --quota-code <code> --output json`
 prints.

 @param options - bounds, region, quota code, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await getAwsDefaultServiceQuota({ quotaCode: 'L-1216C47A', region: 'us-east-1' });
 ```
 */
export async function getAwsDefaultServiceQuota({
  quotaCode,
  serviceCode = EC2_SERVICE_CODE,
  ...options
}: AwsDirectReadOptions & {
  readonly quotaCode: string;
  readonly region: string;
  readonly serviceCode?: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `service-quotas get-aws-default-service-quota in ${options.region}`;
  /**
   AWS operation name.
   */
  const operation = 'GetAWSDefaultServiceQuota';
  return await askJson({
    bodyObject: {
      QuotaCode: quotaCode,
      ServiceCode: serviceCode,
    },
    operation,
    options,
    protocol: 'json',
    region: options.region,
    service: 'servicequotas',
    target: `${SERVICE_QUOTAS_TARGET_PREFIX}.${operation}`,
    what,
  },);
}

/**
 What `aws pricing get-products --service-code AmazonEC2 --filters ... --output json`
 prints, every page followed and its product strings merged.

 @param options - bounds, region, filters, dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await getAwsProducts({ filters: [{ field: 'regionCode', value: 'us-east-1' }], region: 'us-east-1' });
 ```
 */
export async function getAwsProducts({
  filters,
  region = AWS_ACCOUNT_REGION,
  serviceCode = EC2_PRICE_SERVICE_CODE,
  ...options
}: AwsDirectReadOptions & {
  readonly filters: readonly AwsPriceFilter[];
  readonly region?: string;
  readonly serviceCode?: string;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `pricing get-products in ${region}`;
  /**
   AWS operation name.
   */
  const operation = 'GetProducts';
  return await followPages({
    ask: async function askPage(token,) {
      return await askJson({
        bodyObject: {
          Filters: filters.map(function wireFilter(filter,) {
            return {
              Field: filter.field,
              Type: filter.type ?? 'TERM_MATCH',
              Value: filter.value,
            };
          },),
          ...((token === undefined) ? {} : { NextToken: token, }),
          ServiceCode: serviceCode,
        },
        operation,
        options,
        protocol: 'json',
        region,
        service: 'pricing',
        target: `${PRICING_TARGET_PREFIX}.${operation}`,
        what,
      },);
    },
    firstPageKeys: ['FormatVersion',],
    resultKeys: ['PriceList',],
    what,
  },);
}

//endregion JSON reads
