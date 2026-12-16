/**
 Jev's fixed gateway route, credential variable and switch for the stop-reminder judgment.

 @module
 */

//region Contract

/**
 Gateway route serving the Decisions API.
 */
export const DECISIONS_ENDPOINT = 'https://api.llmgateway.io/v1/decisions' as const;

/**
 Environment variable holding the Gateway credential for this hook.
 */
export const GATEWAY_KEY_ENV = 'STOP_REMINDER_LLMGATEWAY_API_KEY' as const;

/**
 Keep the original switch name so existing user and project opt-outs still apply to Jev.

 Any of {@link JUDGE_OFF_VALUES} turns the check off and leaves the state-based
 behavior; anything else, including unset, leaves it on.
 */
export const JUDGE_SWITCH_ENV = 'MONOCHROMATIC_STOP_LUNA' as const;

/**
 Values of {@link JUDGE_SWITCH_ENV} that turn the model check off.
 */
export const JUDGE_OFF_VALUES: ReadonlySet<string> = new Set([
  '0',
  'false',
  'no',
  'off',
],);

/**
 Reports whether the model check is on, given one already-read setting.

 @param rawSetting - value of {@link JUDGE_SWITCH_ENV}, or the empty string

 @returns `false` only for a value in {@link JUDGE_OFF_VALUES}

 @example
 ```ts
 judgeEnabled('off'); // false
 judgeEnabled(''); // true
 ```
 */
export function judgeEnabled(rawSetting: string,): boolean {
  return !JUDGE_OFF_VALUES.has(rawSetting.trim()
    .toLowerCase(),);
}

/**
 Status code of a successful Decisions response.
 */
export const HTTP_OK = 200;

/**
 The gateway refused Jev with this status until the stop key allowed the serving version.
 */
export const HTTP_FORBIDDEN = 403;

/**
 Milliseconds before a request is abandoned and the hook falls back.

 Matches the five-second deadline the auto-mode experiments used; measured
 requests there took 1.2 to 2.1 seconds and 413 milliseconds at the median here.
 */
export const JUDGE_DEADLINE_MS = 5_000;

/**
 Largest accepted gap between the probabilities' sum and one.

 Responses round each probability to two decimals, so each label can drift by
 up to 0.005 from a true sum of one; the tolerance covers every label drifting the same way.
 */
export const DISTRIBUTION_TOLERANCE = 0.05;

//endregion Contract
