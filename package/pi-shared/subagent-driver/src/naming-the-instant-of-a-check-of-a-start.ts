/**
 Names one instant as a check's scratch folder stamp and as the record of when the check began.

 `check-a-start-after-a-merge-to-the-drivers-source.ts` uses these to name its own scratch folder and print the instant it began.

 @module
 */

/**
 Digits in a two-digit number, which every part of the scratch folder's stamp is padded to.
 */
const STAMP_DIGITS = 2;

/**
 Minutes in one hour, which turns the instant's offset into the stamp's hours.
 */
const MINUTES_PER_HOUR = 60;

/**
 The clock's parts at one instant, in the time zone this command runs in, each padded to two digits where a record pads it.

 @param at - the instant to read
 

 @returns its year, month, day, hours, minutes and seconds, as text
 

 @example
 ```ts
 const parts = localPartsOf({ at: new Date('2026-12-07T11:58:03-05:00'), },);
 ```
 */
function localPartsOf({ at, }: { readonly at: Date },): {
  readonly year: string;
  readonly month: string;
  readonly day: string;
  readonly hours: string;
  readonly minutes: string;
  readonly seconds: string;
} {
  return {
    year: String(at.getFullYear(),),
    month: String(at.getMonth() + 1,)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    day: String(at.getDate(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    hours: String(at.getHours(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    minutes: String(at.getMinutes(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    seconds: String(at.getSeconds(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
  };
}

/**
 Writes the clock's instant as a stamp a folder name can hold.

 @param at - the instant to write
 

 @returns the stamp, as `YYYYMMDDTHHMMSS+ZZZZ`
 

 @example
 ```ts
 const stamp = stampOf({ at: new Date('2026-12-07T11:58:03-05:00'), },); // '20261207T115803-0500'
 ```
 */
export function stampOf({ at, }: { readonly at: Date },): string {
  /**
   The instant's local parts.
   */
  const parts = localPartsOf({ at, },);
  /**
   The instant's offset from UTC, in minutes, which the stamp writes as a record does.
   */
  const offsetMinutes = (-at.getTimezoneOffset());
  /**
   The sign of that offset.
   */
  const sign = (offsetMinutes < 0) ? '-' : '+';
  /**
   The offset's hours, padded to two digits.
   */
  const hours = String(Math.trunc(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,),)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  /**
   The offset's minutes, padded to two digits.
   */
  const minutes = String(Math.abs(offsetMinutes) % MINUTES_PER_HOUR,)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  return `${parts.year}${parts.month}${parts.day}T${parts.hours}${parts.minutes}${parts.seconds}${sign}${hours}${minutes}`;
}

/**
 The clock's instant this check began, written as every record of this package writes one: the local time and its offset from UTC.

 @param at - the instant to write
 

 @returns the instant, as `YYYY-MM-DDTHH:MM:SS+ZZZZ`
 

 @example
 ```ts
 const iso = isoWithOffsetOf({ at: new Date('2026-12-07T11:58:03-05:00'), },);
 ```
 */
export function isoWithOffsetOf({ at, }: { readonly at: Date },): string {
  /**
   The instant's local parts.
   */
  const parts = localPartsOf({ at, },);
  /**
   The instant's offset from UTC, in minutes.
   */
  const offsetMinutes = (-at.getTimezoneOffset());
  /**
   The sign of that offset.
   */
  const sign = (offsetMinutes < 0) ? '-' : '+';
  /**
   The offset's hours, padded to two digits.
   */
  const hours = String(Math.trunc(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,),)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  /**
   The offset's minutes, padded to two digits.
   */
  const minutes = String(Math.abs(offsetMinutes) % MINUTES_PER_HOUR,)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  return `${parts.year}-${parts.month}-${parts.day}T${parts.hours}:${parts.minutes}:${parts.seconds}${sign}${hours}${minutes}`;
}
