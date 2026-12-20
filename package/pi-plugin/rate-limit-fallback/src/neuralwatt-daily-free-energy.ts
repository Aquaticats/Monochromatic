/**
 Read NeuralWatt's daily free energy and decide whether a pool member draws on it.

 `GET /v1/quota` documents a `daily_free_energy` block with `kwh_included`, `kwh_used`,
 `kwh_remaining`, `reset_at` and `model_labels`
 (https://docs.neuralwatt.com/api/quota, "Daily Free Energy", read 2026-12-19). Free energy covers a
 covered model's standard and Flex tiers and not a Speed lane whose id ends in `-speed`
 (https://docs.neuralwatt.com/billing/daily-free-energy, "Which models are covered").

 @module
 */

import type {
  Api,
  FetchFunction,
  Model,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  FLEX_LANE_SUFFIX,
  plainFlexIdOf,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import { describeCaught, } from './error-class-name.ts';
import { probeQuotaEndpoint, } from './quota-endpoint-request.ts';
import {
  type AllowanceLossProbe,
  type DailyFreeEnergy,
  type DailyFreeEnergyReading,
  NO_ALLOWANCE_LOSS,
  NO_DAILY_FREE_ENERGY,
  QUOTA_UNAVAILABLE,
  type RoutingRegistry,
} from './quota-evidence-types.ts';
import { NEURALWATT_QUOTA, } from './quota-endpoints.ts';
import {
  field,
  finiteNumber,
  resetTime,
} from './rate-limit-evidence.ts';

/**
 Logger whose diagnostics contain no credentials or raw quota bodies.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Parse NeuralWatt's `daily_free_energy` block from a `GET /v1/quota` response.

 The block is always present in the documented schema and is null while no promo covers a model, so
 an absent or null block is {@link NO_DAILY_FREE_ENERGY}. A block that is present but does not carry
 the documented finite remaining amount and string model labels is {@link QUOTA_UNAVAILABLE}, so a
 malformed answer falls back to the pool's own order rather than guessing that energy remains.

 @param quota - parsed `GET /v1/quota` response

 @returns free energy reading, its documented absence, or unavailable malformed evidence

 @example
 ```ts
dailyFreeEnergyReading({ daily_free_energy: { kwh_remaining: 0.5, reset_at: '2026-12-20T00:00:00Z', model_labels: ['DeepSeek-V4.1-Flash'] } });
 ```
 */
export function dailyFreeEnergyReading(
  quota: unknown,
): DailyFreeEnergyReading | typeof QUOTA_UNAVAILABLE {
  /**
   Daily free energy block, null while no promo covers a model.
   */
  const block = field({
    value: quota,
    key: 'daily_free_energy',
  },);
  if ((block === undefined) || (block === null))
    return NO_DAILY_FREE_ENERGY;
  if ((typeof block) !== 'object')
    return QUOTA_UNAVAILABLE;
  /**
   Free energy still available today in kWh.
   */
  const remaining = finiteNumber(field({
    value: block,
    key: 'kwh_remaining',
  },),);
  /**
   Unchecked labels the response names as covered models.
   */
  const rawLabels = field({
    value: block,
    key: 'model_labels',
  },);
  if (Number.isNaN(remaining,) || (!Array.isArray(rawLabels,)))
    return QUOTA_UNAVAILABLE;
  /**
   Covered model display labels after checking every entry is a string.
   */
  const modelLabels: string[] = [];
  for (const label of rawLabels) {
    if ((typeof label) !== 'string')
      return QUOTA_UNAVAILABLE;
    modelLabels.push(label,);
  }
  return {
    remainingKwh: remaining,
    resetAt: resetTime(field({
      value: block,
      key: 'reset_at',
    },),),
    modelLabels,
  };
}

/**
 Normalize a display label or model id for matching covered models.

 The quota's `model_labels` are display names rather than model ids, so casing and punctuation are
 removed on both sides: `DeepSeek-V4.1-Flash` matches `deepseek-v4.1-flash`.

 @param value - model id or display label

 @returns lowercase alphanumeric form for comparison

 @example
 ```ts
 normalizedModelName('DeepSeek-V4.1-Flash'); // 'deepseekv41flash'
 ```
 */
function normalizedModelName(value: string,): string {
  /**
   Lowercased model name before its separators are removed.
   */
  const lowered = value.toLowerCase();
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- short provider display names and model ids; one global scan over [a-z0-9] is linear in their length and no simpler string API strips every separator
  return lowered.replaceAll(
    /[^a-z0-9]/gu,
    '',
  );
}

/**
 Whether a NeuralWatt model id is covered by today's daily free energy.

 Free energy covers a covered model's standard and Flex tiers and not a lane whose name ends in
 `-speed` (`https://docs.neuralwatt.com/billing/daily-free-energy`, "Which models are covered").
 The member id is reduced to its base model (dropping the `-flex` lane and any tier) and compared with
 the displayed labels after normalization.

 @param id - exact model id of a NeuralWatt member

 @param modelLabels - display labels the quota response names as covered

 @returns whether requests to that model draw on the daily free energy

 @example
 ```ts
 isModelCoveredByDailyFreeEnergy({ id: 'deepseek-v4.1-flash-flex-10', modelLabels: ['DeepSeek-V4.1-Flash'] }); // true
 ```
 */
export function isModelCoveredByDailyFreeEnergy({
  id,
  modelLabels,
}: {
  readonly id: string;
  readonly modelLabels: readonly string[];
},): boolean {
  if (id.endsWith('-speed',))
    return false;
  /**
   Model id without its named tier and flex suffix.
   */
  const plain = plainFlexIdOf(id,);
  /**
   Base model id shared by its standard and flex lanes.
   */
  const base = plain.endsWith(FLEX_LANE_SUFFIX,)
    ? plain.slice(
      0,
      -FLEX_LANE_SUFFIX.length,
    )
    : plain;
  /**
   Normalized base model id, or empty when the id names no model.
   */
  const wanted = normalizedModelName(base,);
  if (wanted === '')
    return false;
  return modelLabels.some(function matches(label,) {
    return normalizedModelName(label,) === wanted;
  },);
}

/**
 Read NeuralWatt's daily free energy from `GET /v1/quota`.

 Only the quota endpoint is asked: this pre-dispatch read needs `daily_free_energy` alone, unlike a
 refusal's read that also asks `/v1/rate_limits` for the lane's ceiling. Credential and origin rules
 match {@link probeQuota}.

 @param registry - sole credential resolver

 @param model - physical NeuralWatt model found in Pi

 @param fetchQuota - request transport, injectable by the consumer

 @param signal - quota deadline and parent request cancellation

 @returns free energy reading, its absence, or unavailable evidence for a failed read

 @example
 ```ts
await probeDailyFreeEnergy({ registry, model, fetchQuota });
 ```
 */
export async function probeDailyFreeEnergy({
  registry,
  model,
  fetchQuota,
  signal,
}: {
  registry: RoutingRegistry;
  model: Model<Api>;
  fetchQuota: FetchFunction;
  signal?: AbortSignal;
},): Promise<DailyFreeEnergyReading | typeof QUOTA_UNAVAILABLE> {
  /**
   Probe diagnostics, excluding credentials and raw provider responses.
   */
  const rl = tagged({
    tag: probeDailyFreeEnergy.name,
    l,
  },);
  if (model.provider !== 'neuralwatt')
    return QUOTA_UNAVAILABLE;
  try {
    /**
     Reading of the official quota endpoint, or unavailable evidence.
     */
    const result = await probeQuotaEndpoint({
      url: new URL(NEURALWATT_QUOTA,),
      registry,
      model,
      fetchQuota,
      ...(signal === undefined ? {} : { signal, }),
    },);
    if (result === QUOTA_UNAVAILABLE)
      return QUOTA_UNAVAILABLE;
    return dailyFreeEnergyReading(result.body,);
  } catch (error) {
    // Only the error class is logged: a credential-resolution error can name the key it read.
    if ((error !== undefined) && (signal?.aborted !== true))
      rl.debug(`Neuralwatt daily free energy read unavailable: ${describeCaught(error,)}`,);
    return QUOTA_UNAVAILABLE;
  }
}

/**
 Convert a daily free energy reading into the loss time of one NeuralWatt member.

 @param reading - daily free energy reading, its absence, or unavailable evidence

 @param memberId - exact NeuralWatt member id

 @returns the reset instant when this member has free energy left, no-loss, or unavailable evidence

 @example
 ```ts
 dailyFreeEnergyLoss({ reading: { remainingKwh: 0.1, resetAt: 1_800_000_000_000, modelLabels: ['DeepSeek-V4.1-Flash'] }, memberId: 'deepseek-v4.1-flash-flex-10' });
 ```
 */
export function dailyFreeEnergyLoss({
  reading,
  memberId,
}: {
  readonly reading: DailyFreeEnergy | typeof NO_DAILY_FREE_ENERGY | typeof QUOTA_UNAVAILABLE;
  readonly memberId: string;
},): AllowanceLossProbe {
  if (reading === QUOTA_UNAVAILABLE)
    return QUOTA_UNAVAILABLE;
  if (reading === NO_DAILY_FREE_ENERGY)
    return NO_ALLOWANCE_LOSS;
  if ((!(reading.remainingKwh > 0))
    || (!isModelCoveredByDailyFreeEnergy({
      id: memberId,
      modelLabels: reading.modelLabels,
    },)))
    return NO_ALLOWANCE_LOSS;
  return reading.resetAt > 0 ? { lossAt: reading.resetAt, } : QUOTA_UNAVAILABLE;
}
