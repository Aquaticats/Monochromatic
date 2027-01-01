/**
 Shared quota evidence types and sentinels for the router's quota reads.
 @module
 */

import type {
  Api,
  Model,
} from '@earendil-works/pi-ai';
import type { ModelRegistry, } from '@earendil-works/pi-coding-agent';

/**
 Registry operations the dispatcher and its probes need.
 */
export type RoutingRegistry = Pick<ModelRegistry, 'find' | 'getApiKeyAndHeaders' | 'streamSimple'>;

/**
 A supported provider's read failed or could not be attempted; try again at the member's next
 refusal or refresh.
 */
export const QUOTA_UNAVAILABLE: unique symbol = Symbol('Quota reading unavailable',);

/**
 A quota response whose daily free energy block is absent or null: no promo covers any model today.
 */
export const NO_DAILY_FREE_ENERGY: unique symbol = Symbol('No daily free energy',);

/**
 A quota reading showing no unused allowance that is lost on a known schedule.
 */
export const NO_ALLOWANCE_LOSS: unique symbol = Symbol('No unused allowance at risk',);

/**
 NeuralWatt's daily free energy for this account, from `daily_free_energy` of `GET /v1/quota`.

 The endpoint documents `kwh_included`, `kwh_used`, `kwh_remaining`, `reset_at` and `model_labels`
 (https://docs.neuralwatt.com/api/quota, "Daily Free Energy"). Routing reads the remaining amount,
 the reset time and the covered model labels; the included and used amounts are not needed.
 */
export type DailyFreeEnergy = Readonly<{
  /**
   Free energy left today in kWh, as the endpoint states it; zero or less means none is left.
   */
  remainingKwh: number;
  /**
   Next reset of the daily amount, in epoch milliseconds, or zero when the response names none.
   */
  resetAt: number;
  /**
   Display labels of the models whose requests draw on the free energy right now.
   */
  modelLabels: readonly string[];
}>;

/**
 Successfully read daily free energy, or the absence of any promo covering a model.
 */
export type DailyFreeEnergyReading = DailyFreeEnergy | typeof NO_DAILY_FREE_ENERGY;

/**
 When a provider's unused allowance is next lost, in epoch milliseconds.
 */
export type AllowanceLoss = Readonly<{
  /**
   Instant at which the unused allowance is lost.
   */
  lossAt: number;
}>;

/**
 A provider's unused allowance loss time, or that it has none at risk.
 */
export type AllowanceLossReading = AllowanceLoss | typeof NO_ALLOWANCE_LOSS;

/**
 A pre-dispatch allowance read: a known loss time, no loss at risk, or a failed read.
 */
export type AllowanceLossProbe = AllowanceLossReading | typeof QUOTA_UNAVAILABLE;
