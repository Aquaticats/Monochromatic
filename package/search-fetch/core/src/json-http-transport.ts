/**
 Shared JSON HTTP transport for search-fetch providers.
 
 @module
 */

import { caughtValueText as errorMessage, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  ABORT_ERROR_NAME,
  CONTENT_TYPE_HEADER,
  HTTP_POST,
  JSON_CONTENT_TYPE,
  USER_AGENT_HEADER,
  USER_AGENT_VALUE,
} from './client-constants.ts';
import type { FetchLike, } from './client-types.ts';

/**
 Logger root for pi-search-fetch after removing the package log shim.
 */
const transportLogger = tagged({ tag: 'pi-search-fetch', },);

/**
 Module logger.
 */
const l = tagged({
  tag: 'json-http-transport',
  l: transportLogger,
},);

//region Types

/**
 Provider runtime values needed to send one JSON request.
 */
type JsonHttpRuntime = {
  /**
   Optional provider API key.
   */
  readonly apiKey?: string;
  /**
   Provider API base URL.
   */
  readonly baseUrl: string;
  /**
   Optional value-free credential-store diagnostic appended to missing-key errors.
   */
  readonly credentialHint?: string;
  /**
   Fetch implementation.
   */
  readonly fetchImpl: FetchLike;
};

/**
 Provider authentication header pair.
 */
type JsonHttpAuth = {
  /**
   Header name carrying the provider credential.
   */
  readonly headerName: string;
  /**
   Literal prefix placed before the credential, empty when the header carries it raw.
   */
  readonly valuePrefix: string;
};

/**
 Arguments for one provider JSON POST request.
 */
type PostJsonOptions = {
  /**
   Provider runtime values.
   */
  readonly runtime: JsonHttpRuntime;
  /**
   Provider display name used in diagnostics.
   */
  readonly provider: string;
  /**
   Endpoint path beginning with slash.
   */
  readonly endpoint: string;
  /**
   JSON request body.
   */
  readonly body: unknown;
  /**
   Provider authentication header pair.
   */
  readonly auth: JsonHttpAuth;
  /**
   Environment variable name named in a missing-key diagnostic.
   */
  readonly apiKeyEnvironmentName: string;
  /**
   Abort signal from the caller.
   */
  readonly signal?: AbortSignal;
  /**
   Extra provider-specific request headers.
   */
  readonly extraHeaders?: Readonly<Record<string, string>>;
  /**
   Optional per-request timeout bound in milliseconds.
   */
  readonly timeoutMs?: number;
};

//endregion Types

//region Helpers

/**
 Return whether a failure was caused by aborting the request.
 
 @param error - thrown fetch error
 
 @param signal - optional caller abort signal
 
 @returns whether failure is an abort
 */
function isAbortError(
  {
    error,
    signal,
  }: {
    readonly error: unknown;
    readonly signal?: AbortSignal;
  },
): boolean {
  if (signal?.aborted === true)
    return true;
  return Error.isError(error,)
    && (error.name === ABORT_ERROR_NAME);
}

/**
 Extract a provider error message suffix from a JSON error response body.
 
 @param provider - provider display name for the log line
 
 @param responseText - raw error response text
 
 @returns safe suffix beginning with colon when present
 */
function providerErrorMessage(
  {
    provider,
    responseText,
  }: {
    readonly provider: string;
    readonly responseText: string;
  },
): string {
  /**
   Logger tagged for this extraction call.
   */
  const innerL = tagged({
    tag: providerErrorMessage.name,
    l,
  },);
  try {
    /**
     Parsed error response.
     */
    const parsed = JSON.parse(responseText,) as unknown;
    if (!isRecord(parsed,))
      return '';
    if ((typeof parsed.message) === 'string')
      return `: ${parsed.message}`;
    if ((typeof parsed.error) === 'string')
      return `: ${parsed.error}`;
    if (!isRecord(parsed.error,))
      return '';
    /**
     Parsed nested provider error.
     */
    const nestedError = parsed.error;
    if ((typeof nestedError.message) !== 'string')
      return '';
    return `: ${nestedError.message}`;
  }
  catch (error: unknown) {
    innerL.debug(`ignoring unparsable ${provider} error response body: ${String(error,)}`,);
    return '';
  }
}

/**
 Format a non-2xx provider failure without exposing request secrets.
 
 @param provider - provider display name
 
 @param endpoint - endpoint path for diagnostics
 
 @param response - provider response metadata
 
 @param responseText - raw response text
 
 @returns safe error message
 */
function formatHttpError(
  {
    provider,
    endpoint,
    response,
    responseText,
  }: {
    readonly provider: string;
    readonly endpoint: string;
    readonly response: Response;
    readonly responseText: string;
  },
): string {
  /**
   Status text with leading space, when present.
   */
  const statusText = response.statusText
    .trim()
    === ''
    ? ''
    : ` ${response.statusText}`;
  /**
   Provider message suffix.
   */
  const messageSuffix = providerErrorMessage({
    provider,
    responseText,
  },);
  return `${provider} ${endpoint} failed with HTTP ${String(response.status,)}${statusText}${messageSuffix}`;
}

/**
 Parse a successful provider JSON response text.
 
 @param provider - provider display name
 
 @param endpoint - endpoint path for diagnostics
 
 @param responseText - raw response text
 
 @returns parsed JSON response
 
 @throws when the response is not valid JSON
 */
function parseJsonResponse(
  {
    provider,
    endpoint,
    responseText,
  }: {
    readonly provider: string;
    readonly endpoint: string;
    readonly responseText: string;
  },
): unknown {
  try {
    return JSON.parse(responseText,) as unknown;
  }
  catch (error: unknown) {
    throw new Error(
      `${provider} ${endpoint} returned invalid JSON response: ${errorMessage(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Return a configured API key or throw a provider-specific missing-key error.
 
 @param provider - provider display name
 
 @param endpoint - endpoint path for diagnostics
 
 @param apiKey - optional configured API key
 
 @param apiKeyEnvironmentName - environment variable named in the diagnostic
 
 @param credentialHint - optional value-free store diagnostic
 
 @returns configured API key
 */
function apiKeyForEndpoint(
  {
    provider,
    endpoint,
    apiKey,
    apiKeyEnvironmentName,
    credentialHint,
  }: {
    readonly provider: string;
    readonly endpoint: string;
    readonly apiKey?: string;
    readonly apiKeyEnvironmentName: string;
    readonly credentialHint?: string;
  },
): string {
  if ((apiKey === undefined) || (apiKey.trim() === ''))
    throw new Error(
      `${provider} ${endpoint} missing API key. Set ${apiKeyEnvironmentName} in the environment or add it to .env.local.json.${credentialHint === undefined ? '' : ` Credential store: ${credentialHint}`}`,
    );
  return apiKey;
}

/**
 Send one provider JSON request and normalize abort, timeout, or network failures.
 
 @param request - provider and request values
 
 @returns fetch response
 
 @mutates request - `runtime.fetchImpl` may invoke provider behavior and retain request state;
   `JSON.stringify` may invoke hooks on `request.body`.
 */
async function sendJsonRequest(
  request: {
    readonly runtime: JsonHttpRuntime;
    readonly provider: string;
    readonly endpoint: string;
    readonly requestUrl: string;
    readonly apiKey: string;
    readonly auth: JsonHttpAuth;
    readonly body: unknown;
    readonly signal?: AbortSignal;
    readonly extraHeaders?: Readonly<Record<string, string>>;
    readonly timeoutMs?: number;
  },
): Promise<Response> {
  /**
   Request values extracted after naming the provider effect boundary.
   */
  const {
    runtime,
    provider,
    endpoint,
    requestUrl,
    apiKey,
    auth,
    body,
    signal,
    extraHeaders,
    timeoutMs,
  } = request;
  /**
   Optional local timeout signal bounding one provider request independently of caller cancellation.
   */
  const timeoutSignal = timeoutMs === undefined
    ? undefined
    : AbortSignal.timeout(timeoutMs,);
  /**
   Request signal aborted by either the caller or the local timeout, when either exists.
   */
  const requestSignal = timeoutSignal === undefined
    ? signal
    : signal === undefined
      ? timeoutSignal
      : AbortSignal.any([
        signal,
        timeoutSignal,
      ],);
  try {
    /**
     Fetch request init without undefined optional properties.
     */
    const requestInit: RequestInit = {
      method: HTTP_POST,
      headers: {
        [auth.headerName]: `${auth.valuePrefix}${apiKey}`,
        [CONTENT_TYPE_HEADER]: JSON_CONTENT_TYPE,
        ...extraHeaders,
        [USER_AGENT_HEADER]: USER_AGENT_VALUE,
      },
      body: JSON.stringify(body,),
      ...(requestSignal === undefined ? {} : { signal: requestSignal, }),
    };
    return await runtime.fetchImpl(
      requestUrl,
      requestInit,
    );
  }
  catch (error: unknown) {
    if (signal?.aborted === true)
      throw new Error(
        `${provider} ${endpoint} request aborted`,
        { cause: error, },
      );
    if ((timeoutMs !== undefined) && (timeoutSignal?.aborted === true))
      throw new Error(
        `${provider} ${endpoint} request timed out after ${String(timeoutMs,)} ms`,
        { cause: error, },
      );
    if (isAbortError({
      error,
      ...(signal === undefined ? {} : { signal, }),
    },))
      throw new Error(
        `${provider} ${endpoint} request aborted`,
        { cause: error, },
      );
    throw new Error(
      `${provider} ${endpoint} request failed: ${errorMessage(error,)}`,
      { cause: error, },
    );
  }
}

//endregion Helpers

//region Public API

/**
 POST JSON to a provider and parse the JSON response.
 
 @param options - provider runtime, endpoint, body, auth header pair, and optional bounds
 
 @returns parsed JSON response
 
 @throws when the API key is absent, the provider rejects, JSON parsing fails,
 the request aborts or times out, or the network fails
 
 @mutates options - `runtime.fetchImpl` may invoke provider behavior and retain request state;
   `JSON.stringify` may invoke conversion hooks on request data.
 
 @example
 ```ts
 await postJson({
   runtime,
   provider: 'Linkup',
   endpoint: '/search',
   body: { q: 'docs' },
   auth: { headerName: 'Authorization', valuePrefix: 'Bearer ' },
   apiKeyEnvironmentName: 'LINKUP_API_KEY',
 });
 ```
 */
async function postJson(
  options: PostJsonOptions,
): Promise<unknown> {
  /**
   Request values extracted after naming the provider effect boundary.
   */
  const {
    runtime,
    provider,
    endpoint,
    body,
    auth,
    apiKeyEnvironmentName,
    signal,
    extraHeaders,
    timeoutMs,
  } = options;
  /**
   API key validated for this endpoint.
   */
  const apiKey = apiKeyForEndpoint({
    provider,
    endpoint,
    ...(runtime.apiKey === undefined ? {} : { apiKey: runtime.apiKey, }),
    ...(runtime.credentialHint === undefined ? {} : { credentialHint: runtime.credentialHint, }),
    apiKeyEnvironmentName,
  },);
  /**
   Full provider request URL.
   */
  const requestUrl = `${runtime.baseUrl}${endpoint}`;
  /**
   Fetch response from the provider.
   */
  const response = await sendJsonRequest({
    runtime,
    provider,
    endpoint,
    requestUrl,
    apiKey,
    auth,
    body,
    ...(signal === undefined ? {} : { signal, }),
    ...(extraHeaders === undefined ? {} : { extraHeaders, }),
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  /**
   Raw response text.
   */
  const responseText = await response.text();

  if (!response.ok)
    throw new Error(formatHttpError({
      provider,
      endpoint,
      response,
      responseText,
    },),);

  return parseJsonResponse({
    provider,
    endpoint,
    responseText,
  },);
}

//endregion Public API

export { postJson, };
