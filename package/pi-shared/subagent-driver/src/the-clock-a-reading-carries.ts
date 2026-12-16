/**
 The clock readings one line of the probe's readings carries: when its round started, in the form `date --iso-8601=seconds` prints,
 and the stamp a hold unit's name carries.

 Both are the clock's own reading and never a round figure, so a reading can be placed against a commit's time or a journal's.

 @module
 */

/**
 The digits an hour, a minute, a second or an offset takes, so an ISO timestamp keeps its width.
 */
const DIGITS_OF_A_CLOCK_FIELD: number = 2;

/**
 Seconds in a minute, which a clock's offset is measured in.
 */
const SECONDS_PER_MINUTE: number = 60;

/**
 Prints a number with leading zeros, so a timestamp keeps its width.

 @param value - the number to print

 @param digits - how many digits it takes

 @returns the number, padded

 @example
 ```ts
 const shown = padded({ value: 7, digits: 2, },);
 ```
 */
function padded({
  value,
  digits,
}: {
  readonly value: number;
  readonly digits: number;
},): string {
  return String(value,)
    .padStart(
    digits,
    '0',
    );
}

/**
 Reads the offset the clock stands at, as ISO 8601 writes it.

 @param moment - the reading to describe

 @returns the offset, as `+HH:MM` or `-HH:MM`

 @example
 ```ts
 const offset = offsetOf(new Date());
 ```
 */
function offsetOf(moment: Date,): string {
  /**
   The offset in minutes east of UTC, which `getTimezoneOffset` answers inverted.
   */
  const minutesEast = -moment.getTimezoneOffset();
  /**
   The sign the offset is printed with.
   */
  const sign = (minutesEast < 0) ? '-' : '+';
  /**
   The offset without its sign.
   */
  const absolute = Math.abs(minutesEast,);
  /**
   The offset's hours.
   */
  const hours = padded({
    value: Math.floor(absolute / SECONDS_PER_MINUTE,),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },);
  /**
   The offset's minutes.
   */
  const minutes = padded({
    value: absolute % SECONDS_PER_MINUTE,
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },);
  return `${sign}${hours}:${minutes}`;
}

/**
 Reads the date of one clock reading, with its offset.

 @param moment - the clock reading

 @returns the date, as `YYYY-MM-DD`

 @example
 ```ts
 const day = dayOf(new Date());
 ```
 */
function dayOf(moment: Date,): string {
  return `${String(moment.getFullYear(),)}-${padded({
    value: moment.getMonth() + 1,
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },)}-${padded({
    value: moment.getDate(),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },)}`;
}

/**
 Reads the time of day of one clock reading.

 @param moment - the clock reading

 @returns the time, as `HH:MM:SS`

 @example
 ```ts
 const time = timeOf(new Date());
 ```
 */
function timeOf(moment: Date,): string {
  /**
   The hour of the reading.
   */
  const hour = padded({
    value: moment.getHours(),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },);
  /**
   The minute of the reading.
   */
  const minute = padded({
    value: moment.getMinutes(),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },);
  /**
   The second of the reading.
   */
  const second = padded({
    value: moment.getSeconds(),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },);
  return `${hour}:${minute}:${second}`;
}

/**
 Reads a clock reading the way `date --iso-8601=seconds` prints it, so a reading's own start is unambiguous.

 @param moment - the clock reading

 @returns the reading, as `YYYY-MM-DDTHH:MM:SS+HH:MM`, the clock's own and never a round figure

 @example
 ```ts
 const startedAt = isoSecondsOf(new Date());
 ```
 */
export function isoSecondsOf(moment: Date,): string {
  return `${dayOf(moment,)}T${timeOf(moment,)}${offsetOf(moment,)}`;
}

/**
 Reads a clock reading the way a unit's name carries it: `YYYYMMDDTHHMMSS+HHMM`, without the colon a unit name refuses.

 @param moment - the clock reading

 @returns the stamp

 @example
 ```ts
 const stamp = unitStampOf(new Date());
 ```
 */
export function unitStampOf(moment: Date,): string {
  /**
   The offset without the colon between its hours and minutes.
   */
  const offset = offsetOf(moment,)
    .replace(
    ':',
    '',
    );
  return `${String(moment.getFullYear(),)}${padded({
    value: moment.getMonth() + 1,
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },)}${padded({
    value: moment.getDate(),
    digits: DIGITS_OF_A_CLOCK_FIELD,
  },)}T${timeOf(moment,)
    .replaceAll(
      ':',
      '',
    )}${offset}`;
}
