/**
 Read provider-published quota at routing decision points without exporting Pi credentials.
 @module
 */

import type {
  Api,
  FetchFunction,
  Model,
} from '@earendil-works/pi-ai';
import type { ModelRegistry, } from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  plainFlexIdOf,
  runsOnAFlexLane,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import { describeCaught, } from './error-class-name.ts';
import {
  field,
  finiteNumber,
  resetTime,
  syntheticReset,
} from './rate-limit-evidence.ts';

/**
 Registry operations the dispatcher and its probes need.
 */
export type RoutingRegistry = Pick<ModelRegistry, 'find' | 'getApiKeyAndHeaders' | 'streamSimple'>;

/**
 A supported provider's read failed or could not be attempted; try again at the member's next
 refusal.
 */
export const QUOTA_UNAVAILABLE: unique symbol = Symbol('Quota reading unavailable',);

/**
 Logger whose diagnostics contain only provider identity and parsed capacity.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Synthetic's account quota origin and endpoint.
 */
const SYNTHETIC_QUOTA = 'https://api.synthetic.new/v2/quotas';

/**
 NeuralWatt's per-model rate-limit endpoint, including the flex lane.
 */
const NEURALWATT_LIMITS = 'https://api.neuralwatt.com/v1/rate_limits';

/**
 NeuralWatt's subscription and renewal metadata endpoint.
 */
const NEURALWATT_QUOTA = 'https://api.neuralwatt.com/v1/quota';

/**
 Only the provider-published facts that affect routing.
 */
export type QuotaEvidence = {
  /**
   When a reported exhausted window can first be checked again.
   */
  readonly retryAt?: number;
  /**
   Published ceiling for the requested model and lane, not free slots.
   */
  readonly concurrency?: number;
  /**
   Whether the known pay-as-you-go exception is currently active.
   */
  readonly overage?: boolean;
  /**
   End of the provider's current subscription period.
   */
  readonly periodEnd?: number;
};

/**
 Fetch one official endpoint without letting redirects, errors or body samples disclose credentials.

 @param url - fixed provider endpoint

 @param bearer - registry-resolved authorization value

 @param fetchQuota - request transport

 @param signal - probe cancellation

 @returns parsed quota body; unavailable evidence is undefined
 */
async function requestQuota({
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
 Interpret only the requested lane: NeuralWatt documents a separate flex ceiling, `flex_floor` for
 low-priority flex-lane requests and `effective_concurrency` as the resolved cap for the model
 (https://docs.neuralwatt.com/guides/rate-limits.md, "Checking your current limit"). The row names
 the canonical model, so the lane comes from the id the pool asked for, not from the row.

 Exported for the built-artifact suites: no shipped pool asks the standard lane since 2026-12-15, so no
 dispatch names an id of that lane and its reading is checked directly instead.

 @internal

 @param limits - one model's rate-limit response

 @param quota - account quota response

 @param memberId - exact model id the pool asked for

 @returns qualified ceiling and subscription state
 */
export function neuralWattEvidence({
  limits,
  quota,
  memberId,
}: {
  limits: unknown;
  quota: unknown;
  memberId: string;
},): QuotaEvidence {
  /**
   Candidate responses from the model-scoped limits lookup.
   */
  const models = field({
    value: limits,
    key: 'models',
  },);
  /**
   Single result row for a model-scoped NeuralWatt lookup.
   */
  const row: unknown = Array.isArray(models,) && (models.length === 1) ? models[0] : undefined;
  /**
   Whether the pool asked for the low-priority lane, whose ceiling the endpoint reports separately.
   */
  const flexLane = runsOnAFlexLane(memberId,);
  /**
   Provider-reported ceiling for the lane this member runs in.
   */
  const concurrency = finiteNumber(field({
    value: row,
    key: flexLane ? 'flex_floor' : 'effective_concurrency',
  },),);
  /**
   Subscription data used for the pay-as-you-go exception.
   */
  const subscription = field({
    value: quota,
    key: 'subscription',
  },);
  /**
   Whether included subscription energy was exhausted.
   */
  const inOverage = field({
    value: subscription,
    key: 'in_overage',
  },);
  /**
   Whether the account has auto-renew enabled.
   */
  const autoRenew = field({
    value: subscription,
    key: 'auto_renew',
  },);
  return {
    ...(Number.isSafeInteger(concurrency,) && (concurrency >= 0) ? { concurrency, } : {}),
    ...(((typeof inOverage) === 'boolean') && ((typeof autoRenew) === 'boolean')
      ? { overage: inOverage && (!autoRenew), }
      : {}),
    periodEnd: resetTime(field({
      value: subscription,
      key: 'current_period_end',
    },),),
  };
}

/**
 Check quota only when it belongs to the configured model's origin.

 @param registry - sole credential resolver

 @param model - physical model found in Pi

 @param fetchQuota - request transport, injectable by the consumer

 @param signal - quota deadline and parent request cancellation

 @returns usable limit facts, empty facts when no quota contract applies, or `QUOTA_UNAVAILABLE` for a failed read

 @example
 ```ts
 const evidence = await probeQuota({ registry, model, fetchQuota });
 ```
 */
export async function probeQuota({
  registry,
  model,
  fetchQuota,
  signal,
}: {
  registry: RoutingRegistry;
  model: Model<Api>;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<QuotaEvidence | typeof QUOTA_UNAVAILABLE> {
  /**
   Probe diagnostics, excluding credentials and raw provider responses.
   */
  const rl = tagged({
    tag: probeQuota.name,
    l,
  },);
  /**
   Provider identity used to select an official quota contract.
   */
  const { provider, } = model;
  if ((provider !== 'synthetic') && (provider !== 'neuralwatt'))
    return {};
  /**
   Official endpoint against which authentication is checked.
   */
  const url = provider === 'synthetic' ? SYNTHETIC_QUOTA : NEURALWATT_LIMITS;
  try {
    /**
     Trusted destination on which the registry credential may be used.
     */
    const {origin} = new URL(url,);
    if (URL.parse(model.baseUrl,)
      ?.origin
      !== origin)
      return QUOTA_UNAVAILABLE;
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
      ? ((auth.apiKey === undefined) || (auth.apiKey === '') ? '' : `Bearer ${auth.apiKey}`)
      : (explicit[1] ?? '');
    if ((!bearer.toLowerCase()
      .startsWith('bearer ',)) || (bearer.trimEnd()
        .length
        <= 'Bearer '.length))
      return QUOTA_UNAVAILABLE;
    /**
     Transport and authorized header shared by the member's quota GETs.
     */
    const request = {
      bearer,
      fetchQuota,
      ...(signal === undefined ? {} : { signal, }),
    };
    if (provider === 'synthetic') {
      /**
       Response body when the quota transport and JSON read succeeded.
       */
      const quota = await requestQuota({
        url,
        ...request,
      },);
      return quota === undefined ? QUOTA_UNAVAILABLE : { retryAt: syntheticReset(quota,), };
    }
    /**
     Rate-limit lookup scoped to the model and lane, under the id the endpoint knows the lane by.
     */
    const limitsUrl = new URL(url,);
    limitsUrl.searchParams
      .set(
      'model',
      plainFlexIdOf(model.id,),
      );
    /**
     Independently read model ceiling and account renewal information.
     */
    const [limits, quota,] = await Promise.all([
      requestQuota({
        url: limitsUrl,
        ...request,
      },),
      requestQuota({
        url: NEURALWATT_QUOTA,
        ...request,
      },),
    ],);
    return (limits === undefined) && (quota === undefined) ? QUOTA_UNAVAILABLE : neuralWattEvidence({
      limits,
      quota,
      memberId: model.id,
    },);
  } catch (error) {
    // Only the error class is logged: a credential-resolution error can name the key it read.
    if ((error !== undefined) && (signal?.aborted !== true))
      rl.debug(`${provider} registry auth for quota read unavailable: ${describeCaught(error,)}`,);
    return QUOTA_UNAVAILABLE;
  }
}
