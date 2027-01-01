/**
 Reading values out of provider quota and refusal bodies, without coercing absent or null values to
 zero or accepting primitive data as a record. @module
 */

//region Quota value reading

/**
 Parse a reset from a provider-supplied date.

 @param value - candidate date

 @returns epoch milliseconds, or zero for unavailable evidence

 @example
 ```ts
 resetTime('1970-01-01T00:00:01Z'); // 1000
 ```
 */
export function resetTime(value: unknown,): number {
  if ((typeof value) !== 'string')
    return 0;
  /**
   Parsed epoch time before rejecting unavailable date strings.
   */
  const time = Date.parse(value,);
  return Number.isFinite(time,) ? time : 0;
}

/**
 Read finite numeric JSON without coercing absent or null values to zero.

 @param value - untrusted JSON value

 @returns finite number, or NaN if the value is not a finite number

 @example
 ```ts
 finiteNumber('7'); // NaN
 ```
 */
export function finiteNumber(value: unknown,): number {
  return ((typeof value) === 'number') && Number.isFinite(value,) ? value : Number.NaN;
}

/**
 Read one property without accepting primitive data as a record.

 @param value - untrusted JSON value

 @param key - property to inspect

 @returns field if present

 @example
 ```ts
 field({ value: { remaining: 0 }, key: 'remaining' }); // 0
 ```
 */
export function field({
  value,
  key,
}: {
  value: unknown;
  key: string
},): unknown {
  if (((typeof value) !== 'object') || (value === null)
    || (!(key in value)))
    return undefined;
  return Reflect.get(
    value,
    key,
  );
}

/**
 Parse Synthetic's overlapping quota windows. A snapshot can defer a request only when it
 both reports exhaustion and gives a time to check again.

 @param quota - parsed response or response-header body

 @returns latest reported retry time among exhausted windows

 @example
 ```ts
 syntheticReset({ planWeeklyLimit: { percentRemaining: 1 } }); // 0
 ```
 */
export function syntheticReset(quota: unknown,): number {
  /**
   Provider quota block for the paid subscription window.
   */
  const subscription = field({
    value: quota,
    key: 'subscription',
  },);
  /**
   Usage evidence for the request-count window.
   */
  const requests = finiteNumber(field({
    value: subscription,
    key: 'requests',
  },),);
  /**
   Published request allowance for the subscription window.
   */
  const limit = finiteNumber(field({
    value: subscription,
    key: 'limit',
  },),);
  /**
   Renewal time only when the subscription allowance is depleted.
   */
  const subscriptionReset = (limit > 0)
    && (requests >= limit)
    ? resetTime(field({
      value: subscription,
      key: 'renewsAt',
    },),)
    : 0;
  /**
   Weekly block under the current or previous Synthetic field name.
   */
  const weekly = field({
    value: quota,
    key: 'planWeeklyLimit',
  },)
    ?? field({
      value: quota,
      key: 'weeklyTokenLimit',
    },);
  /**
   Regeneration time only when weekly quota is depleted.
   */
  const weeklyReset = field({
    value: weekly,
    key: 'percentRemaining',
  },) === 0
    ? resetTime(field({
      value: weekly,
      key: 'nextRegenAt',
    },),)
    : 0;
  return Math.max(
    subscriptionReset,
    weeklyReset,
  );
}


//endregion Quota value reading
