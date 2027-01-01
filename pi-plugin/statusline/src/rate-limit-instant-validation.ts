/**
 ISO-8601 instant shape, calendar range and zone validation for usage reset timestamps.

 @module
 */

//region Text shaping

/**
 ASCII digit characters, each standing for one digit in a text's shape.
 */
const ASCII_DIGITS = '0123456789';

/**
 Shape of an ISO-8601 date and time to the second, with each digit written as `9`.
 */
const ISO_DATE_TIME_SHAPE = '9999-99-99T99:99:99';

/**
 Shapes a zone designator may take once digits are written as `9`: `Z` or a colon-separated offset.
 */
const ISO_ZONE_SHAPES = [
  'Z',
  '+99:99',
  '-99:99',
] as const;

/**
 Index that `findIndex` returns when no character ends the fraction, which means no zone follows.
 */
const NO_ZONE_FOUND = -1;

/**
 Writes each ASCII digit of a text as `9` and leaves every other character as it is.
 
 @param text - text to reduce to its shape
 
 @returns the shape of the text
 
 @example
 ```ts
 shapeOfText('2026-10-23T05:03:47Z');
 ```
 */
function shapeOfText(text: string,): string {
  /**
   Each character of the text, a digit written as `9`.
   */
  const shapedCharacters = Array.from(
    text,
    function shapeOfCharacter(character,): string {
      return ASCII_DIGITS.includes(character,) ? '9' : character;
    },
  );

  return shapedCharacters.join('',);
}

//endregion Text shaping

//region Calendar and zone validation

/**
 Days in a month of thirty-one days.
 */
const LONG_MONTH_DAYS = 31;

/**
 Days in a month of thirty days.
 */
const SHORT_MONTH_DAYS = 30;

/**
 Days in February of a year that is no leap year.
 */
const COMMON_FEBRUARY_DAYS = 28;

/**
 Length in days of each month of a year that is no leap year, January first.
 */
const COMMON_YEAR_MONTH_DAYS = [
  LONG_MONTH_DAYS,
  COMMON_FEBRUARY_DAYS,
  LONG_MONTH_DAYS,
  SHORT_MONTH_DAYS,
  LONG_MONTH_DAYS,
  SHORT_MONTH_DAYS,
  LONG_MONTH_DAYS,
  LONG_MONTH_DAYS,
  SHORT_MONTH_DAYS,
  LONG_MONTH_DAYS,
  SHORT_MONTH_DAYS,
  LONG_MONTH_DAYS,
] as const;

/**
 Position of the February entry in {@link COMMON_YEAR_MONTH_DAYS}, whose length a leap year raises by one day.
 */
const FEBRUARY_INDEX = 1;

/**
 Years divisible by this are leap years, unless divisible by {@link CENTURY_YEARS} and not by
 {@link LEAP_CENTURY_YEARS}.
 */
const LEAP_CYCLE_YEARS = 4;

/**
 Years divisible by this are no leap years, unless divisible by {@link LEAP_CENTURY_YEARS}.
 */
const CENTURY_YEARS = 100;

/**
 Years divisible by this are leap years even when divisible by {@link CENTURY_YEARS}.
 */
const LEAP_CENTURY_YEARS = 400;

/**
 First minute or second value that is no minute of an hour or second of a minute: 60 is no minute, and a leap second is
 not an instant here.
 */
const FIRST_NON_MINUTE_OR_SECOND = 60;

/**
 First hour value that is no hour of a day: 24 is the end-of-day spelling of midnight, which is not an instant here.
 */
const FIRST_NON_HOUR = 24;

/**
 Tells whether a year of the Gregorian calendar has a 29th of February.
 
 @param year - calendar year
 
 @returns true when divisible by 4, and not by 100 unless by 400
 
 @example
 ```ts
 isLeapYear(2024);
 ```
 */
function isLeapYear(year: number,): boolean {
  return ((year % LEAP_CYCLE_YEARS) === 0)
    && (((year % CENTURY_YEARS) !== 0) || ((year % LEAP_CENTURY_YEARS) === 0));
}

/**
 Tells whether a zone designator already known to have the shape `Z`, `+HH:MM` or `-HH:MM` names a real offset.
 
 @param zone - the zone designator
 
 @returns true for `Z`, and for an offset whose hours are below 24 and minutes below 60
 
 @example
 ```ts
 isRealZone('+24:00'); // false
 ```
 */
function isRealZone(zone: string,): boolean {
  if (zone === 'Z')
    return true;

  /**
   The offset after its sign.
   */
  const unsignedOffset = zone.slice(1,);
  /**
   Hours and minutes of the offset, as text.
   */
  const offsetFields = unsignedOffset.split(':',);
  /**
   Hours and minutes of the offset.
   */
  const [offsetHour = 0, offsetMinute = 0,] = offsetFields.map(Number,);

  return (offsetHour < FIRST_NON_HOUR)
    && (offsetMinute < FIRST_NON_MINUTE_OR_SECOND);
}

/**
 Tells whether every field of text already known to have the shape of an ISO-8601 instant with a zone is in range.
 
 Month 01 to 12, day within the month by the Gregorian leap rule, hour 00 to 23, minute and second 00 to 59, offset
 hours 00 to 23 and offset minutes 00 to 59. The verdict never rests on the engine's `Date.parse`.
 
 @param text - text whose first nineteen characters have the shape `YYYY-MM-DDTHH:MM:SS`
 
 @param zone - the zone designator that ends the text
 
 @returns true when every field is in range
 
 @example
 ```ts
 hasRealFields({ text: '2026-04-31T05:03:47Z', zone: 'Z' }); // false
 ```
 */
function hasRealFields({
  text,
  zone,
}: Readonly<{
  text: string;
  zone: string;
}>,): boolean {
  /**
   Leading `YYYY-MM-DDTHH:MM:SS` of the text.
   */
  const dateTime = text.slice(
    0,
    ISO_DATE_TIME_SHAPE.length,
  );
  /**
   Date and time halves of the leading date and time.
   */
  const [datePart = '', timePart = '',] = dateTime.split('T',);
  /**
   Year, month and day fields of the date half, as text.
   */
  const dateFields = datePart.split('-',);
  /**
   Calendar year, month and day of the date half.
   */
  const [year = 0, month = 0, day = 0,] = dateFields.map(Number,);
  /**
   Hour, minute and second fields of the time half, as text.
   */
  const timeFields = timePart.split(':',);
  /**
   Hour, minute and second of the time half.
   */
  const [hour = 0, minute = 0, second = 0,] = timeFields.map(Number,);
  /**
   Days in the named month of a year that is no leap year, absent for a month outside one to twelve.
   */
  const commonYearDays = COMMON_YEAR_MONTH_DAYS[month - 1];
  if (commonYearDays === undefined)
    return false;

  /**
   Days in the named month of the named year.
   */
  const monthDays = ((month - 1) === FEBRUARY_INDEX) && isLeapYear(year,)
    ? commonYearDays + 1
    : commonYearDays;

  return (day >= 1)
    && (day <= monthDays)
    && (hour < FIRST_NON_HOUR)
    && (minute < FIRST_NON_MINUTE_OR_SECOND)
    && (second < FIRST_NON_MINUTE_OR_SECOND)
    && isRealZone(zone,);
}

//endregion Calendar and zone validation

//region ISO instant validation

/**
 Tells whether text is an ISO-8601 instant with a zone: date, `T`, time with an optional fraction, then `Z` or a
 colon-separated offset.
 
 Checked on the untrimmed text, so a trailing newline, a year alone, a month-name form, a local time without a zone and
 an offset without its colon are all outside it. `Date.parse` reads those leniently, and reads the zone-less ones in the
 process's time zone. Every field range is checked here, so the verdict never depends on the engine: month 01 to 12,
 the day against the month's length by the Gregorian leap rule (`Date.parse` rolls 2026-04-31 into May), hour 00 to 23
 (24 is an end-of-day spelling where an instant is wanted), minute and second 00 to 59, offset hours 00 to 23 and offset
 minutes 00 to 59. The caller's `Date.parse` only turns the accepted text into a number.
 
 @param text - candidate reset text
 
 @returns true when the text has the shape
 
 @example
 ```ts
 isIsoInstantWithZone('2026-10-23T05:03:47.000Z');
 ```
 */
function isIsoInstantWithZone(text: string,): boolean {
  /**
   Shape of the text, digits written as `9`.
   */
  const shape = shapeOfText(text,);
  if (!shape.startsWith(ISO_DATE_TIME_SHAPE,))
    return false;

  /**
   Shape after the seconds: a fraction, then the zone.
   */
  const afterSeconds = shape.slice(ISO_DATE_TIME_SHAPE.length,);
  /**
   Whether a fraction follows the seconds.
   */
  const hasFraction = afterSeconds.startsWith('.',);
  /**
   Fraction digits, when present, followed by the zone.
   */
  const fractionAndZone = hasFraction ? afterSeconds.slice('.'.length,) : afterSeconds;
  /**
   Characters of the fraction and zone shape.
   */
  const fractionCharacters = Array.from(fractionAndZone,);
  /**
   Count of fraction digits before the zone begins.
   */
  const fractionLength = fractionCharacters.findIndex(function endsFraction(character,): boolean {
    return character !== '9';
  },);
  if (fractionLength === NO_ZONE_FOUND)
    return false;

  if (hasFraction && (fractionLength === 0))
    return false;

  if ((!hasFraction) && (fractionLength > 0))
    return false;

  /**
   Shape of the zone designator that ends the text.
   */
  const zoneShape = fractionAndZone.slice(fractionLength,);
  if (!(ISO_ZONE_SHAPES as readonly string[]).includes(zoneShape,))
    return false;

  return hasRealFields({
    text,
    zone: text.slice(text.length - zoneShape.length,),
  },);
}

//endregion ISO instant validation

export { isIsoInstantWithZone, };
