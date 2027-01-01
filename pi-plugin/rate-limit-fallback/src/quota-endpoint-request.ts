/**
 Authorized quota GETs shared by the router's refusal and allowance reads.
 @module
 */

import type {
  Api,
  FetchFunction,
  Model,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { describeCaught, } from './error-class-name.ts';
import {
  QUOTA_UNAVAILABLE,
  type RoutingRegistry,
} from './quota-evidence-types.ts';

/**
 Logger whose diagnostics contain only provider identity and parsed capacity.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Fetch one official endpoint without letting redirects, errors or body samples disclose credentials.

 @param url - fixed provider endpoint

 @param bearer - registry-resolved authorization value

 @param fetchQuota - request transport

 @param signal - probe cancellation

 @returns parsed quota body; unavailable evidence is undefined

 @example
 ```ts
 await requestQuota({ url: new URL('https://api.neuralwatt.com/v1/quota'), bearer, fetchQuota });
 ```
 */
export async function requestQuota({
  url,
  bearer,
  fetchQuota,
  signal,
}: {
  url: string | URL;
  bearer: string;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<unknown> {
  /**
   Logger siblings can correlate with this quota request without reading its authorization.
   */
  const rl = tagged({
    tag: requestQuota.name,
    l,
  },);
  try {
    /**
     Headers and response status, before a successful body is consumed.
     */
    const response = await fetchQuota(
      url,
      {
        headers: { authorization: bearer, },
        redirect: 'error',
        ...(signal === undefined ? {} : { signal, }),
      },
    );
    if (!response.ok) {
      await response.body
        ?.cancel();
      rl.debug(`Quota endpoint HTTP ${response.status}`,);
      return undefined;
    }
    return await response.json();
  } catch (error) {
    // Only the error class is logged: a transport failure's message can echo the request, and the
    // request carries the authorization header.
    if ((error !== undefined) && (signal?.aborted !== true))
      rl.debug(`Quota response unavailable: ${describeCaught(error,)}`,);
    return undefined;
  }
}

/**
 Resolve the registry credential permitted on an official quota origin.

 Only a bearer authorization is used, whether the registry supplied it as `apiKey` or as an
 `authorization` header; other headers are never forwarded. The origin of a resolved base URL must
 still be the endpoint's own before any credential is used.

 @param registry - sole credential resolver

 @param model - physical model found in Pi

 @param origin - official quota origin for the endpoint being read

 @param signal - quota deadline and parent request cancellation

 @returns bearer authorization or unavailable evidence

 @example
 ```ts
 await authorizedQuotaBearer({ registry, model, origin: 'https://api.neuralwatt.com' });
 ```
 */
export async function authorizedQuotaBearer({
  registry,
  model,
  origin,
  signal,
}: {
  registry: RoutingRegistry;
  model: Model<Api>;
  origin: string;
  signal?: AbortSignal;
},): Promise<{ readonly bearer: string; } | typeof QUOTA_UNAVAILABLE> {
  /**
   Member credentials and endpoint overrides as resolved by Pi.
   */
  const auth = await registry.getApiKeyAndHeaders(model,);
  signal?.throwIfAborted();
  if ((!auth.ok) || (URL.parse(auth.baseUrl ?? model.baseUrl,)
    ?.origin
    !== origin))
    return QUOTA_UNAVAILABLE;
  /**
   An authorization override, including explicit suppression.
   */
  const explicit = Object.entries(auth.headers ?? {},)
    .find(function isAuthorization([header,]: readonly [
      string,
      unknown
    ],) {
      return header.toLowerCase() === 'authorization';
    },);
  /**
   Bearer value permitted by the quota endpoints.
   */
  const bearer = explicit === undefined
    ? ((auth.apiKey === undefined) || (auth.apiKey === '')) ? '' : `Bearer ${auth.apiKey}`
    : (explicit[1] ?? '');
  if ((!bearer.toLowerCase()
    .startsWith('bearer ',)) || (bearer.trimEnd()
      .length
      <= 'Bearer '.length))
    return QUOTA_UNAVAILABLE;
  return { bearer, };
}

/**
 Read one provider endpoint whose origin and credential match the configured model.

 @param url - fixed provider endpoint

 @param registry - sole credential resolver

 @param model - physical model found in Pi

 @param fetchQuota - request transport

 @param signal - quota deadline and parent request cancellation

 @returns response body, or unavailable evidence for an origin, credential or transport failure

 @example
 ```ts
 await probeQuotaEndpoint({ url: new URL('https://api.neuralwatt.com/v1/quota'), registry, model, fetchQuota });
 ```
 */
export async function probeQuotaEndpoint({
  url,
  registry,
  model,
  fetchQuota,
  signal,
}: {
  url: URL;
  registry: RoutingRegistry;
  model: Model<Api>;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<{ readonly body: unknown; } | typeof QUOTA_UNAVAILABLE> {
  if (URL.parse(model.baseUrl,)
    ?.origin
    !== url.origin)
    return QUOTA_UNAVAILABLE;
  /**
   Registry credential permitted on that origin.
   */
  const authorized = await authorizedQuotaBearer({
    registry,
    model,
    origin: url.origin,
    ...(signal === undefined ? {} : { signal, }),
  },);
  if (authorized === QUOTA_UNAVAILABLE)
    return QUOTA_UNAVAILABLE;
  /**
   Quota response body, absent when the transport, status or JSON read failed.
   */
  const body = await requestQuota({
    url,
    bearer: authorized.bearer,
    fetchQuota,
    ...(signal === undefined ? {} : { signal, }),
  },);
  return body === undefined ? QUOTA_UNAVAILABLE : { body, };
}
