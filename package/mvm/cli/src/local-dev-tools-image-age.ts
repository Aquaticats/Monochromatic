/**
 How old a local dev-tools image is, in words and whether it passed a day.

 A local image older than a day is still used and renewed beside the run; a
 stored image at a rented place is never used once it reaches a day because it
 costs money for every hour it is kept.

 @module
 */

import {
  HOURS_PER_DAY,
  MINUTES_PER_HOUR,
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';
import {
  readTemplateBakeRecord,
  templateBakedAtMs,
} from './template-bake-record.ts';

//region Constants

/**
 How old a local dev-tools image may be before a create renews it beside the run:
 24 hours, the same day a stored dev-tools image lives.
 */
const LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS: number = MS_PER_DAY;

//endregion Constants

//region Checks

/**
 Whether a local dev-tools image has reached a day old.

 @param madeAtMs - moment the image was made, in milliseconds since the Unix epoch

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns whether the image is a day old or older

 @example
 ```ts
 localDevToolsImageIsTooOld({ madeAtMs: 0, nowMs: LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS }); // true
 ```
 */
export function localDevToolsImageIsTooOld({
  madeAtMs,
  nowMs,
}: {
  readonly madeAtMs: number;
  readonly nowMs: number;
},): boolean {
  if (!Number.isFinite(madeAtMs,))
    return true;
  return (nowMs - madeAtMs) >= LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS;
}

/**
 One local image's age in words a person reads, such as "25 hours old",
 "1 day old" or "of unknown age".

 @param madeAtMs - moment the image was made, in milliseconds since the Unix epoch

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the age in words

 @example
 ```ts
 localDevToolsImageAgeWords({ madeAtMs: 0, nowMs: MS_PER_DAY }); // '1 day old'
 ```
 */
export function localDevToolsImageAgeWords({
  madeAtMs,
  nowMs,
}: {
  readonly madeAtMs: number;
  readonly nowMs: number;
},): string {
  if (!Number.isFinite(madeAtMs,))
    return 'of unknown age';
  /**
   Whole elapsed milliseconds, never negative for a timestamp slightly ahead of this clock.
   */
  const elapsedMs = Math.max(
    0,
    nowMs - madeAtMs,
  );
  /**
   Whole minutes elapsed.
   */
  const minutes = Math.floor(elapsedMs / MS_PER_MINUTE,);
  if (minutes < 1)
    return 'less than a minute old';
  if (minutes < MINUTES_PER_HOUR)
    return `${String(minutes,)} minute${(minutes === 1) ? '' : 's'} old`;
  /**
   Whole hours elapsed.
   */
  const hours = Math.floor(minutes / MINUTES_PER_HOUR,);
  if (hours < HOURS_PER_DAY)
    return `${String(hours,)} hour${(hours === 1) ? '' : 's'} old`;
  /**
   Whole days elapsed.
   */
  const days = Math.floor(hours / HOURS_PER_DAY,);
  return `${String(days,)} day${(days === 1) ? '' : 's'} old`;
}

/**
 Age and day-old verdict of one standing dev-tools template from its bake record
 or dated name.

 @param templatePath - template file whose age is judged

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the age in words and whether it reached a day

 @example
 ```ts
 const { ageWords, tooOld } = await localDevToolsTemplateAge({ nowMs: Date.now(), templatePath: '/cache/template.qcow2' });
 ```
 */
export async function localDevToolsTemplateAge({
  nowMs,
  templatePath,
}: {
  readonly nowMs: number;
  readonly templatePath: string;
},): Promise<{
  readonly ageWords: string;
  readonly tooOld: boolean;
}> {
  /**
   Record written beside the template, when one is there.
   */
  const record = await readTemplateBakeRecord(templatePath,);
  /**
   Moment the template was baked.
   */
  const madeAtMs = await templateBakedAtMs({
    record,
    templatePath,
  },);
  return {
    ageWords: localDevToolsImageAgeWords({
      madeAtMs,
      nowMs,
    },),
    tooOld: localDevToolsImageIsTooOld({
      madeAtMs,
      nowMs,
    },),
  };
}

//endregion Checks
