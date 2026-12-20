/**
 Hand-written stand-ins for NeuralWatt's daily free energy, Synthetic's regenerating credits and
 OpenCode Go's usage meter, used by the allowance-order suites.
 @module
 */

/**
 Display label `GET /v1/quota`'s documented example names for its covered DeepSeek model
 (https://docs.neuralwatt.com/api/quota, response fields "Daily Free Energy", read 2026-12-19).
 */
export const DOCUMENTED_COVERED_MODEL_LABEL = 'DeepSeek-V4.1-Flash';

/**
 Display label of another model the dashboard can cover, used to show that labels control coverage
 rather than the member's provider alone.
 */
export const OTHER_MODEL_LABEL = 'GLM-5.3-Flash';

/**
 Values of the documented `daily_free_energy` example response, in kWh
 (https://docs.neuralwatt.com/api/quota, example response, read 2026-12-19).
 */
export const DOCUMENTED_DAILY_FREE_ENERGY = {
  kwhIncluded: 0.15,
  kwhUsed: 0.0421,
  kwhRemaining: 0.1079,
} as const;

/**
 Stand-in for NeuralWatt's `GET /v1/quota` response carrying a daily free energy block.

 Built from the documented example response shape, not a capture of this account's quota body.

 @param remainingKwh - free energy left today in kWh

 @param resetAt - next reset time the response reports

 @param modelLabels - display labels the response names as covered

 @returns quota response the fixture transport returns

 @example
 ```ts
 neuralwattQuotaResponse({ remainingKwh: DOCUMENTED_DAILY_FREE_ENERGY.kwhRemaining, resetAt: 1_800_000_000_000 });
 ```
 */
export function neuralwattQuotaResponse({
  remainingKwh = DOCUMENTED_DAILY_FREE_ENERGY.kwhRemaining,
  resetAt,
  modelLabels = [DOCUMENTED_COVERED_MODEL_LABEL,],
}: {
  readonly remainingKwh?: number;
  readonly resetAt: number;
  readonly modelLabels?: readonly string[];
},): Response {
  return Response.json({
    daily_free_energy: {
      kwh_included: DOCUMENTED_DAILY_FREE_ENERGY.kwhIncluded,
      kwh_used: DOCUMENTED_DAILY_FREE_ENERGY.kwhUsed,
      kwh_remaining: remainingKwh,
      reset_at: new Date(resetAt,).toISOString(),
      model_labels: [...modelLabels,],
    },
  },);
}

/**
 Stand-in for a NeuralWatt `GET /v1/quota` response where no promo covers a model.

 @returns quota response with a null `daily_free_energy` block

 @example
 ```ts
 neuralwattQuotaWithoutDailyFreeEnergy();
 ```
 */
export function neuralwattQuotaWithoutDailyFreeEnergy(): Response {
  return Response.json({ daily_free_energy: null, },);
}

/**
 Stand-in for OpenCode Go's `GET /inference/go/v1/usage` response with the three documented meters.

 Built from the documented example response shape (https://opencode.ai/docs/console/go, "Check how
 much of your usage limits you've used", read 2026-12-19), not a capture of this account's meter.

 @param monthlyPercent - share of the monthly allowance used

 @param monthlyResetsAt - time the monthly allowance resets

 @returns usage response the fixture transport returns

 @example
 ```ts
 openCodeGoUsageResponse({ monthlyPercent: 50, monthlyResetsAt: 1_800_000_000_000 });
 ```
 */
export function openCodeGoUsageResponse({
  monthlyPercent,
  monthlyResetsAt,
}: {
  readonly monthlyPercent: number;
  readonly monthlyResetsAt: number;
},): Response {
  return Response.json({
    usage: {
      rolling: {
        status: 'ok',
        percent: 30,
        resetsAt: new Date(monthlyResetsAt,).toISOString(),
      },
      weekly: {
        status: 'ok',
        percent: 50,
        resetsAt: new Date(monthlyResetsAt,).toISOString(),
      },
      monthly: {
        status: monthlyPercent >= 100 ? 'rate-limited' : 'ok',
        percent: monthlyPercent,
        resetsAt: new Date(monthlyResetsAt,).toISOString(),
      },
    },
  },);
}
