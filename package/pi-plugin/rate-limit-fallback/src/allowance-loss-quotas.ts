/**
 Read Synthetic's regenerating credits and OpenCode Go's usage meters as allowance-loss times.

 Synthetic's `GET /v2/quotas` weekly block carries `percentRemaining`, `nextRegenPercent` and
 `nextRegenAt` (`doc/troubleshooting/synthetic-quota-weekly-block-renamed.md`, "Root cause", and the
 keyed read of 2026-12-19 recorded by the owner's decision of that day's free-energy answer). Credits
 regenerate over the week, so a tick is lost only when the balance is full: this module reports the
 next tick's time while `percentRemaining + nextRegenPercent >= 100`, which is 98% or more at its tick of 2%.

 OpenCode Go's `GET /inference/go/v1/usage` carries `usage.rolling`, `usage.weekly` and `usage.monthly`
 meters, each with `status`, `percent` and `resetsAt`
 (https://opencode.ai/docs/console/go, "Check how much of your usage limits you've used", read
 2026-12-19). The monthly meter is the plan allowance whose unused part is lost at `resetsAt`; the
 rolling and weekly meters are caps that refresh, not lost allowances.

 Qwen's Token Plan usage is documented only in its console and has no machine-readable account quota
 endpoint (https://docs.qwencloud.com/token-plan/token-plan-usage-quota, "Check quota and usage"), so
 Qwen keeps its place in today's order.

 @module
 */

import type {
  Api,
  FetchFunction,
  Model,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { describeCaught, } from './error-class-name.ts';
import { probeQuotaEndpoint, } from './quota-endpoint-request.ts';
import {
  type AllowanceLossProbe,
  NO_ALLOWANCE_LOSS,
  QUOTA_UNAVAILABLE,
  type RoutingRegistry,
} from './quota-evidence-types.ts';
import { SYNTHETIC_QUOTA, } from './quota-endpoints.ts';
import {
  field,
  finiteNumber,
  resetTime,
} from './rate-limit-evidence.ts';

/**
 OpenCode Go's monthly, weekly and rolling usage meters, at the base URL its models use.
 */
export const OPENCODE_GO_USAGE = 'https://opencode.ai/inference/go/v1/usage';

/**
 Logger whose diagnostics contain no credentials or raw quota bodies.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Parse Synthetic's weekly block into the time its next regeneration tick would be lost.

 @param quota - parsed `GET /v2/quotas` response

 @returns lost-tick time, no-loss, or unavailable evidence for a malformed weekly block

 @example
 ```ts
syntheticAllowanceLoss({ planWeeklyLimit: { percentRemaining: 99.98, nextRegenPercent: 2, nextRegenAt: '2026-12-20T03:00:00Z' } });
 ```
 */
export function syntheticAllowanceLoss(quota: unknown,): AllowanceLossProbe {
  /**
   Weekly block under the current name, or the previous name on an older response.
   */
  const weekly = field({
    value: quota,
    key: 'planWeeklyLimit',
  },) ?? field({
    value: quota,
    key: 'weeklyTokenLimit',
  },);
  if ((weekly === undefined) || (weekly === null))
    return NO_ALLOWANCE_LOSS;
  if ((typeof weekly) !== 'object')
    return QUOTA_UNAVAILABLE;
  /**
   Share of the weekly allowance still remaining.
   */
  const percentRemaining = finiteNumber(field({
    value: weekly,
    key: 'percentRemaining',
  },),);
  /**
   Share of the allowance the next regeneration tick adds.
   */
  const nextRegenPercent = finiteNumber(field({
    value: weekly,
    key: 'nextRegenPercent',
  },),);
  if (Number.isNaN(percentRemaining,) || Number.isNaN(nextRegenPercent,))
    return QUOTA_UNAVAILABLE;
  if ((percentRemaining + nextRegenPercent) < 100)
    return NO_ALLOWANCE_LOSS;
  /**
   Time at which the next tick that would overflow the allowance arrives.
   */
  const lossAt = resetTime(field({
    value: weekly,
    key: 'nextRegenAt',
  },),);
  return lossAt > 0 ? { lossAt, } : QUOTA_UNAVAILABLE;
}

/**
 Parse OpenCode Go's monthly meter into the time its unused allowance is lost.

 @param quota - parsed `GET /inference/go/v1/usage` response

 @returns reset time of unused monthly allowance, no-loss, or unavailable evidence for malformed usage

 @example
 ```ts
openCodeGoAllowanceLoss({ usage: { monthly: { percent: 50, resetsAt: '2026-12-01T00:00:00Z' } } });
 ```
 */
export function openCodeGoAllowanceLoss(quota: unknown,): AllowanceLossProbe {
  /**
   Usage block carrying the three meters.
   */
  const usage = field({
    value: quota,
    key: 'usage',
  },);
  if ((usage === undefined) || (usage === null))
    return NO_ALLOWANCE_LOSS;
  if ((typeof usage) !== 'object')
    return QUOTA_UNAVAILABLE;
  /**
   Monthly meter, the plan allowance whose remaining share expires.
   */
  const monthly = field({
    value: usage,
    key: 'monthly',
  },);
  if ((monthly === undefined) || (monthly === null))
    return NO_ALLOWANCE_LOSS;
  if ((typeof monthly) !== 'object')
    return QUOTA_UNAVAILABLE;
  /**
   Share of the monthly allowance used, as the endpoint states it.
   */
  const percent = finiteNumber(field({
    value: monthly,
    key: 'percent',
  },),);
  if (Number.isNaN(percent,)
    || (percent < 0)
    || (percent > 100))
    return QUOTA_UNAVAILABLE;
  if (percent >= 100)
    return NO_ALLOWANCE_LOSS;
  /**
   Time at which the monthly allowance resets and its unused share is lost.
   */
  const lossAt = resetTime(field({
    value: monthly,
    key: 'resetsAt',
  },),);
  return lossAt > 0 ? { lossAt, } : QUOTA_UNAVAILABLE;
}

/**
 Read Synthetic's weekly quota and report the next regeneration tick that would be lost.

 @param registry - sole credential resolver

 @param model - physical Synthetic model found in Pi

 @param fetchQuota - request transport, injectable by the consumer

 @param signal - quota deadline and parent request cancellation

 @returns lost-tick time, no-loss, or unavailable evidence for a failed read

 @example
 ```ts
await probeSyntheticAllowanceLoss({ registry, model, fetchQuota });
 ```
 */
export async function probeSyntheticAllowanceLoss({
  registry,
  model,
  fetchQuota,
  signal,
}: {
  registry: RoutingRegistry;
  model: Model<Api>;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<AllowanceLossProbe> {
  /**
   Probe diagnostics, excluding credentials and raw provider responses.
   */
  const rl = tagged({
    tag: probeSyntheticAllowanceLoss.name,
    l,
  },);
  if (model.provider !== 'synthetic')
    return QUOTA_UNAVAILABLE;
  try {
    /**
     Response body of the official quotas endpoint, or unavailable evidence.
     */
    const result = await probeQuotaEndpoint({
      url: new URL(SYNTHETIC_QUOTA,),
      registry,
      model,
      fetchQuota,
      ...(signal === undefined ? {} : { signal, }),
    },);
    return result === QUOTA_UNAVAILABLE ? QUOTA_UNAVAILABLE : syntheticAllowanceLoss(result.body,);
  } catch (error) {
    if ((error !== undefined) && (signal?.aborted !== true))
      rl.debug(`Synthetic allowance quota read unavailable: ${describeCaught(error,)}`,);
    return QUOTA_UNAVAILABLE;
  }
}

/**
 Read OpenCode Go's usage meter and report when its unused monthly allowance is lost.

 @param registry - sole credential resolver

 @param model - physical OpenCode Go model found in Pi

 @param fetchQuota - request transport, injectable by the consumer

 @param signal - quota deadline and parent request cancellation

 @returns reset time of unused monthly allowance, no-loss, or unavailable evidence for a failed read

 @example
 ```ts
await probeOpenCodeGoAllowanceLoss({ registry, model, fetchQuota });
 ```
 */
export async function probeOpenCodeGoAllowanceLoss({
  registry,
  model,
  fetchQuota,
  signal,
}: {
  registry: RoutingRegistry;
  model: Model<Api>;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<AllowanceLossProbe> {
  /**
   Probe diagnostics, excluding credentials and raw provider responses.
   */
  const rl = tagged({
    tag: probeOpenCodeGoAllowanceLoss.name,
    l,
  },);
  if (model.provider !== 'opencode-go')
    return QUOTA_UNAVAILABLE;
  try {
    /**
     Response body of the official usage endpoint, or unavailable evidence.
     */
    const result = await probeQuotaEndpoint({
      url: new URL(OPENCODE_GO_USAGE,),
      registry,
      model,
      fetchQuota,
      ...(signal === undefined ? {} : { signal, }),
    },);
    return result === QUOTA_UNAVAILABLE ? QUOTA_UNAVAILABLE : openCodeGoAllowanceLoss(result.body,);
  } catch (error) {
    if ((error !== undefined) && (signal?.aborted !== true))
      rl.debug(`OpenCode Go usage read unavailable: ${describeCaught(error,)}`,);
    return QUOTA_UNAVAILABLE;
  }
}
