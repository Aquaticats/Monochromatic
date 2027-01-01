/**
 Shared request and paging helpers of the direct Amazon reads.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type {
  AwsDirectReadOptions,
  AwsInstanceFilter,
} from './aws-direct-read-types.ts';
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
import {
  parseQueryAnswer,
  type QueryAnswerService,
} from './query-answer.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Version of the EC2 Query API these reads send.
 */
const EC2_API_VERSION = '2016-11-15';

/**
 Token value meaning the answer has no next page.
 */
const NO_NEXT_TOKEN: unique symbol = Symbol('answer has no next page token');

/**
 Next page token, or the sentinel when the page had none.
 */
type NextToken = string | typeof NO_NEXT_TOKEN;

/**
 Whether a value is an array of unknown entries.

 @param value - value to check

 @returns whether it is an array
 */
function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

//region Helpers

/**
 Query parameters of a list of EC2 filters, numbered from one as Amazon reads them.

 @param filters - filters asked

 @returns flattened query parameters

 @example
 ```ts
 filterParams([{ name: 'group-name', values: ['mvm-no-inbound'] }]); // Filter.1.Name and Filter.1.Value.1
 ```
 */
export function filterParams(filters: readonly AwsInstanceFilter[],): readonly (readonly [
  string,
  string,
])[] {
  return filters.flatMap(function oneFilter(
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
        .map(function oneValue(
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
}

/**
 Builds a Query form body.

 @param action - operation name

 @param params - parameters in order

 @param version - API version of the service, EC2's when omitted

 @returns the URL-encoded body

 @example
 ```ts
 queryBody({ action: 'DescribeRegions', params: [] });
 ```
 */
export function queryBody({
  action,
  params,
  version = EC2_API_VERSION,
}: {
  readonly action: string;
  readonly params: readonly (readonly [
    string,
    string
  ])[];
  readonly version?: string;
},): string {
  /**
   Form body with its first fields.
   */
  const body = new URLSearchParams([
    [
      'Action',
      action,
    ],
    [
      'Version',
      version,
    ],
  ],);
  for (const [name, value] of params) {
    body.append(
      name,
      value,
    );
  }
  return body.toString();
}

/**
 Reads a JSON protocol answer into its parsed value.

 @param text - response body

 @param what - the call, as messages name it

 @returns the parsed JSON value

 @throws {@link AwsCallError} when the body is not JSON
 */
function parseJsonAnswer({
  text,
  what,
}: {
  readonly text: string;
  readonly what: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error: unknown) {
    // The parser's message quotes the body, which can hold identifiers, so only its class is logged.
    /**
     Class name of the parse failure.
     */
    const kind = Error.isError(error,) ? error.name : 'parse failure';
    l.debug(`aws ${what}: ${kind}`,);
    throw new AwsCallError(`aws ${what} printed something that is not JSON`,);
  }
}

/**
 The token of the next page of an answer, when it carries one.

 @param page - one parsed page

 @returns the token, or {@link NO_NEXT_TOKEN}
 */
function nextTokenOf(page: unknown,): NextToken {
  if (!isRecord(page,)) {
    return NO_NEXT_TOKEN;
  }
  /**
   Token field of this answer.
   */
  const token = page.NextToken;
  return ((typeof token) === 'string') && (token !== '') ? token : NO_NEXT_TOKEN;
}

/**
 Asks the pages of one read, merging its list and keeping non-aggregate fields
 from the first page, as the AWS CLI's paginator prints them.

 @param ask - asks one page, given its next token when there is one

 @param resultKeys - list keys whose entries are merged

 @param firstPageKeys - keys copied from the first page only

 @param what - the call, as messages name it

 @returns the CLI's merged JSON object

 @throws {@link AwsCallError} when a page is not an object or repeats its token

 @example
 ```ts
 await followPages({ ask, firstPageKeys: [], resultKeys: ['Regions'], what: 'ec2 describe-regions' });
 ```
 */
export async function followPages({
  ask,
  firstPageKeys,
  resultKeys,
  what,
}: {
  readonly ask: (request: { readonly token?: string; },) => Promise<unknown>;
  readonly firstPageKeys: readonly string[];
  readonly resultKeys: readonly string[];
  readonly what: string;
},): Promise<unknown> {
  /**
   Paging state carried from one page to the next.
   */
  const state: {
    complete: Record<string, unknown>;
    first: boolean;
    previous: NextToken;
    token: NextToken;
  } = {
    complete: {},
    first: true,
    previous: NO_NEXT_TOKEN,
    token: NO_NEXT_TOKEN,
  };
  for (;;) {
    // One page at a time: the next token is only known from this page.
    // oxlint-disable-next-line no-await-in-loop -- pages follow one after another
    const page = await ask((state.token === NO_NEXT_TOKEN) ? {} : { token: state.token, },);
    if (!isRecord(page,)) {
      return page;
    }
    for (const key of resultKeys) {
      /**
       Value of this key on this page.
       */
      const value = page[key];
      if (value === undefined) {
        continue;
      }
      /**
       Value already collected for this key.
       */
      const existing = state.complete[key];
      if (existing === undefined) {
        state.complete[key] = isUnknownArray(value,) ? [...value,] : value;
        continue;
      }
      if (isUnknownArray(existing,) && isUnknownArray(value,)) {
        state.complete[key] = [
          ...existing,
          ...value,
        ];
      }
    }
    if (state.first) {
      state.first = false;
      for (const key of firstPageKeys) {
        if (page[key] !== undefined) {
          state.complete[key] = page[key];
        }
      }
    }
    state.token = nextTokenOf(page,);
    if (state.token === NO_NEXT_TOKEN) {
      return state.complete;
    }
    if (state.token === state.previous) {
      throw new AwsCallError(
        `aws ${what} answered the same next page token twice`,
      );
    }
    state.previous = state.token;
  }
}

/**
 Sends one EC2 Query read and parses its answer.

 @param options - service call details

 @returns the CLI-shaped parsed answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is unusable

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @example
 ```ts
 await askEc2({ body: 'Action=DescribeRegions&Version=2016-11-15', operation: 'DescribeRegions', options: {}, region: 'us-east-1', service: 'ec2', what: 'ec2 describe-regions' });
 ```
 */
export async function askEc2(
  options: {
    readonly body: string;
    readonly operation: Ec2AnswerOperation;
    readonly options: AwsDirectReadOptions;
    readonly region: string;
    readonly service: AwsDirectService;
    readonly what: string;
  },
): Promise<unknown> {
  /**
   Optional bounds handed to the request layer.
   */
  const {
    credentials,
    pause,
    signal,
  } = options.options;
  /**
   Signed 2xx answer.
   */
  const answer = await sendAwsRequest({
    body: options.body,
    ...((credentials === undefined) ? {} : { credentials, }),
    operation: options.operation,
    ...((pause === undefined) ? {} : { pause, }),
    protocol: 'query',
    read: true,
    region: options.region,
    service: options.service,
    ...((signal === undefined) ? {} : { signal, }),
    what: options.what,
  },);
  /**
   Moment parsing starts.
   */
  const parseStarted = performance.now();
  /**
   Parsed answer.
   */
  const parsed = parseEc2Answer({
    operation: options.operation,
    text: answer.text,
    what: options.what,
  },);
  l.debug(`aws timing ${options.what}: parseMs=${(performance.now() - parseStarted).toFixed(1,)} bytes=${String(answer.text
    .length,)}`,);
  return parsed;
}

/**
 Sends one Query XML read of any service and parses its answer.

 @param options - service call details

 @returns the CLI-shaped parsed answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is unusable

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @example
 ```ts
 await askQuery({ action: 'GetCallerIdentity', operation: 'GetCallerIdentity', options: {}, params: [], region: 'us-east-1', service: 'sts', version: '2011-06-15', what: 'sts get-caller-identity' });
 ```
 */
export async function askQuery(
  options: {
    readonly action: string;
    readonly operation: string;
    readonly options: AwsDirectReadOptions;
    readonly params: readonly (readonly [
      string,
      string
    ])[];
    readonly region: string;
    readonly service: QueryAnswerService;
    readonly version: string;
    readonly what: string;
  },
): Promise<unknown> {
  /**
   Optional bounds handed to the request layer.
   */
  const {
    credentials,
    pause,
    signal,
  } = options.options;
  /**
   Signed 2xx answer.
   */
  const answer = await sendAwsRequest({
    body: queryBody({
      action: options.action,
      params: options.params,
      version: options.version,
    },),
    ...((credentials === undefined) ? {} : { credentials, }),
    operation: options.operation,
    ...((pause === undefined) ? {} : { pause, }),
    protocol: 'query',
    read: true,
    region: options.region,
    service: options.service,
    ...((signal === undefined) ? {} : { signal, }),
    what: options.what,
  },);
  /**
   Moment parsing starts.
   */
  const parseStarted = performance.now();
  /**
   Parsed answer.
   */
  const parsed = parseQueryAnswer({
    operation: options.operation,
    service: options.service,
    text: answer.text,
    what: options.what,
  },);
  l.debug(`aws timing ${options.what}: parseMs=${(performance.now() - parseStarted).toFixed(1,)} bytes=${String(answer.text
    .length,)}`,);
  return parsed;
}

//endregion Helpers

/**
 Sends one JSON protocol read and parses its answer.

 @param options - service call details and one page's body object

 @returns the parsed JSON answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is not JSON

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @example
 ```ts
 await askJson({ bodyObject: {}, operation: 'ListServiceQuotas', options: {}, protocol: 'json', region: 'us-east-1', service: 'servicequotas', target: 'ServiceQuotasV20190624.ListServiceQuotas', what: 'service-quotas list-service-quotas' });
 ```
 */
export async function askJson(
  options: {
    readonly bodyObject?: unknown;
    readonly method?: 'DELETE' | 'GET' | 'POST';
    readonly operation: string;
    readonly options: AwsDirectReadOptions;
    readonly path?: string;
    readonly protocol: AwsAnswerProtocol;
    readonly query?: string;
    readonly region: string;
    readonly service: AwsDirectService;
    readonly target?: string;
    readonly what: string;
  },
): Promise<unknown> {
  /**
   Optional bounds handed to the request layer.
   */
  const {
    credentials,
    pause,
    signal,
  } = options.options;
  /**
   Signed 2xx answer.
   */
  const answer = await sendAwsRequest({
    body: (options.bodyObject === undefined) ? '' : JSON.stringify(options.bodyObject,),
    ...((credentials === undefined) ? {} : { credentials, }),
    ...((options.method === undefined) ? {} : { method: options.method, }),
    operation: options.operation,
    ...((pause === undefined) ? {} : { pause, }),
    ...((options.path === undefined) ? {} : { path: options.path, }),
    protocol: options.protocol,
    ...((options.query === undefined) ? {} : { query: options.query, }),
    read: true,
    region: options.region,
    service: options.service,
    ...((signal === undefined) ? {} : { signal, }),
    ...((options.target === undefined) ? {} : { target: options.target, }),
    what: options.what,
  },);
  /**
   Moment parsing starts.
   */
  const parseStarted = performance.now();
  /**
   Parsed answer.
   */
  const parsed = parseJsonAnswer({
    text: answer.text,
    what: options.what,
  },);
  l.debug(`aws timing ${options.what}: parseMs=${(performance.now() - parseStarted).toFixed(1,)} bytes=${String(answer.text
    .length,)}`,);
  return parsed;
}
