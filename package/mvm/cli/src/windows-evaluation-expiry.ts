/**
 When a Windows evaluation template has aged enough to renew.

 Microsoft's Windows Server 2025 evaluation page states that the trial runs for
 180 days and that the instance deactivates when that period expires
 (`https://www.microsoft.com/en-us/evalcenter/download-windows-server-2025`,
 read 2026-12-23: "this evaluation edition expires in 180 days"; the landing
 page adds "Once the 180 day trial period expires, the trial instance will
 deactivate"). An update that renews only what changed renews an older plain
 Windows template early enough that a guest made from the fresh template still
 has time left to be useful.

 @module
 */

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

//region Constants

/**
 Days the Windows Server 2025 evaluation edition runs from installation.

 Source: Microsoft Evaluation Center,
 `https://www.microsoft.com/en-us/evalcenter/download-windows-server-2025`.
 */
export const WINDOWS_EVALUATION_PERIOD_DAYS: number = 180;

/**
 Days of evaluation a fresh Windows template keeps in reserve, so a guest made
 just before the next renewal still has a month of use.
 */
export const WINDOWS_EVALUATION_RESERVE_DAYS: number = 30;

/**
 Age in days at which a plain Windows template is renewed: the evaluation period
 less the reserve.

 Derived from {@link WINDOWS_EVALUATION_PERIOD_DAYS} and
 {@link WINDOWS_EVALUATION_RESERVE_DAYS}.
 */
export const WINDOWS_EVALUATION_RENEWAL_AGE_DAYS: number =
  WINDOWS_EVALUATION_PERIOD_DAYS - WINDOWS_EVALUATION_RESERVE_DAYS;

/**
 Age in milliseconds at which a plain Windows template is renewed.

 Derived from {@link WINDOWS_EVALUATION_RENEWAL_AGE_DAYS} and `MS_PER_DAY`.
 */
export const WINDOWS_EVALUATION_RENEWAL_AGE_MS: number = WINDOWS_EVALUATION_RENEWAL_AGE_DAYS * MS_PER_DAY;

//endregion Constants

//region The question

/**
 Whether a plain Windows template baked at a moment has aged enough to renew.

 @param bakedAtMs - when the template was baked, in milliseconds since the Unix epoch

 @param nowMs - the current clock reading, in milliseconds since the Unix epoch

 @returns whether the template's age reached the renewal age

 @example
 ```ts
 windowsEvaluationTemplateIsDue({ bakedAtMs: 0, nowMs: WINDOWS_EVALUATION_RENEWAL_AGE_MS });
 // => true
 ```
 */
export function windowsEvaluationTemplateIsDue({
  bakedAtMs,
  nowMs,
}: {
  readonly bakedAtMs: number;
  readonly nowMs: number;
},): boolean {
  return (nowMs - bakedAtMs) >= WINDOWS_EVALUATION_RENEWAL_AGE_MS;
}

//endregion The question
