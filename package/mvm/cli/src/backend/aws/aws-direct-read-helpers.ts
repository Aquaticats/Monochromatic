/**
 Shared request and paging helpers of the direct Amazon reads.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type { AwsDirectReadOptions, } from './aws-direct-read-types.ts';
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

/**
 Version of the EC2 Query API these reads send.
 */
const EC2_API_VERSION = '2016-11-15';

//region Helpers


/**
 Builds an EC2 Query form body.

 @param action - operation name

 @param params - parameters in order

 @returns the URL-encoded body
 */
export function queryBody(
  action: string,
  params: readonly (readonly [string, string])[],
): string {
  /**
   Form body with its first fields.
   */
  const body = new URLSearchParams([
    [
      'Action',
      action
    ],
    [
      'Version',
      EC2_API_VERSION
    ],
  ],);
  for (const [name, value] of params)
    body.append(
      name,
      value,
    );
  return body.toString();
}

/**
 Reads a JSON protocol answer into its parsed value.

 @param text - response body

 @param what - the call, as messages name it

 @returns the parsed JSON value

 @throws {@link AwsCallError} when the body is not JSON
 */
function parseJsonAnswer(
  text: string,
  what: string,
): unknown {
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
export async function followPages({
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
export async function askEc2({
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

/**
 Sends one JSON protocol read and parses its answer.

 @param request - service call details and one page's body object

 @returns the parsed JSON answer

 @throws {@link AwsCallError} when Amazon refuses or the answer is not JSON

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended
 */
export async function askJson({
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
