/**
 Which Openference model `openference-free` uses on a given day.

 @module
 */

/**
 The paid model, used until the switch.
 */
export const PAID_MODEL_ID = 'DeepSeek-V4.1-Flash-1214';

/**
 Name the model for one moment: the paid one until 2026-12-26 00:00 UTC, then the free one through 2027-01-31 UTC.

 @param now - moment of the request

 @returns Openference model id

 @throws after 2027-01-31. The text opens with 402 so that the writer and reviewer pools
 (`package/pi-plugin/rate-limit-fallback`) ask their next member instead of ending the run.

 @example
 ```typescript
 modelIdAt(new Date());
 ```
 */
export function modelIdAt(now: Readonly<Date>,): string {
  if (now < new Date('2026-12-26T00:00:00Z',))
    return PAID_MODEL_ID;
  if (now < new Date('2027-02-01T00:00:00Z',))
    return `${PAID_MODEL_ID}-Free`;
  throw new Error('402: openference-free ended on 2027-01-31 (UTC). Choose another model.',);
}
