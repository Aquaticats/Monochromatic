/**
 Formats an instant as ISO 8601 with the local offset.

 @module
 */

//region Constants

/**
 Minutes in one hour, for the local offset.
 */
const MINUTES_PER_HOUR = 60;

/**
 Digits in the year field of an ISO 8601 timestamp.
 */
const YEAR_FIELD_DIGITS = 4;

//endregion Constants

//region Time

/**
 Formats a timestamp as ISO 8601 with the local offset.

 @param date - moment to format

 @returns timestamp text with offset

 @example
 ```ts
 isoWithOffset(new Date('2026-12-19T18:00:00Z'));
 ```
 */
export function isoWithOffset(date: Date,): string {
  /**
   Local time offset from UTC, in minutes.
   */
  const offsetMinutes = -date.getTimezoneOffset();
  /**
   Sign of the offset.
   */
  const sign = offsetMinutes >= 0 ? '+' : '-';
  /**
   Absolute offset hours.
   */
  const hours = Math.floor(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,);
  /**
   Absolute offset minutes.
   */
  const minutes = Math.abs(offsetMinutes) % MINUTES_PER_HOUR;
  /**
   Padded date part.
   */
  const datePart = `${String(date.getFullYear(),)
    .padStart(
      YEAR_FIELD_DIGITS,
      '0'
    )}-${
    String(date.getMonth() + 1,)
      .padStart(
        2,
        '0'
      )
  }-${String(date.getDate(),)
    .padStart(
      2,
      '0'
    )}`;
  /**
   Padded time part.
   */
  const timePart = `${String(date.getHours(),)
    .padStart(
      2,
      '0'
    )}:${
    String(date.getMinutes(),)
      .padStart(
        2,
        '0'
      )
  }:${String(date.getSeconds(),)
    .padStart(
      2,
      '0'
    )}`;
  return `${datePart}T${timePart}${sign}${String(hours,)
    .padStart(
      2,
      '0'
    )}:${
    String(minutes,)
      .padStart(
        2,
        '0'
      )
  }`;
}

//endregion Time
