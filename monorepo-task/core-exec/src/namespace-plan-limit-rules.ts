/**
 When the machines of Namespace are to stop, so that the plan is used up and nothing beyond it is charged.

 Namespace charges everything beyond the plan and has no switch its dashboard or command line offers against that. Its
 interface answers what was used, and the workflows go to GitHub's machines while a repository variable says so. These
 rules decide from the first what the second has to say; `namespace-plan-limit.ts` asks and sets.

 @module
 */

//region The plan

/**
 What was used, or what may be used, in one billing period.
 */
export type NamespaceUse = {
  /**
   Unit minutes: one processor with 2 GB of memory for a minute, times ten on a Mac and times two on Windows.
   */
  readonly unitMinutes: number;
  /**
   Gigabyte-hours of cache volumes: the size a job orders, not what it fills, times how long the job runs.
   */
  readonly cacheGigabyteHours: number;
};

/**
 The day of the month a billing period starts on, from the owner's usage page (26 December 2026 to 25 January 2027).
 */
export const BILLING_START_DAY = 26;

/**
 What the Business plan includes in a period (https://namespace.so/pricing, read 2026-12-31). The interface does not
 answer it.
 */
export const INCLUDED: NamespaceUse = {
  unitMinutes: 250_000,
  cacheGigabyteHours: 15_000,
};

/**
 What may be used beyond the plan, until the large jobs rent spot machines: the cache runs out days before the unit
 minutes do, and beyond the plan it costs $0.002 a GB-hour, so these are $25. The owner's answer of 2026-12-31 stands in
 `doc/decision/ci-provider.md`.
 */
export const ALLOWED_BEYOND: NamespaceUse = {
  unitMinutes: 0,
  cacheGigabyteHours: 12_500,
};

/**
 What is kept free for the jobs that run when the stop is decided and those that start before the next look: all 160
 processors of the plan for 40 minutes, which is ten machines with a cache volume of 100 GB each. Ten of those minutes
 are the wait until the next look, and thirty are for the jobs that have started by then.
 */
export const KEPT_FREE: NamespaceUse = {
  unitMinutes: 6_400,
  cacheGigabyteHours: 667,
};

//endregion The plan

//region The billing period

/**
 The question about one part of a billing period that lies in one month, as `YYYY-MM-DD`. Namespace answers for one month
 at a time.
 */
export type PeriodPart = {
  /**
   The first day.
   */
  readonly from: string;
  /**
   The day before the last one the answer covers. Namespace counts the day after the one it is asked up to as well: asked
   from the 26th to the 26th of December 2026 it answered for the 26th and the 27th, although its documentation calls
   both ends inclusive. Asked for the last day itself, the first of a month would count in both parts.
   */
  readonly to: string;
};

/**
 A day as `YYYY-MM-DD`.

 @param year - the year

 @param month - the month counted from zero, which may lie outside the year

 @param day - the day, where zero is the last day of the month before and minus one the day before that

 @returns the day's text

 @example
 ```ts
 dayOf({ year: 2026, month: 12, day: 1 }); // '2027-01-01'
 ```
 */
function dayOf({
  year,
  month,
  day,
}: {
  readonly year: number;
  readonly month: number;
  readonly day: number;
},): string {
  return new Date(Date.UTC(
    year,
    month,
    day,
  ),).toISOString()
    .slice(
    0,
    'YYYY-MM-DD'.length,
    );
}

/**
 The billing period a moment lies in.

 @param now - the moment

 @returns the period's two parts and the day the next period starts

 @example
 ```ts
 billingPeriodOf({ now: new Date('2026-12-31T23:00:00Z') }).nextStart; // '2027-01-26'
 ```
 */
export function billingPeriodOf({ now, }: { readonly now: Date; },): {
  readonly parts: readonly PeriodPart[];
  readonly nextStart: string;
} {
  /**
   The month the period starts in, counted from zero, which is the month before while the start day is still to come.
   */
  const month = now.getUTCMonth() - (now.getUTCDate() < BILLING_START_DAY ? 1 : 0);
  /**
   The year the two months are counted from.
   */
  const year = now.getUTCFullYear();
  return {
    parts: [
      {
        from: dayOf({
          year,
          month,
          day: BILLING_START_DAY,
        },),
        to: dayOf({
          year,
          month: month + 1,
          day: -1,
        },),
      },
      {
        from: dayOf({
          year,
          month: month + 1,
          day: 1,
        },),
        to: dayOf({
          year,
          month: month + 1,
          day: BILLING_START_DAY - 2,
        },),
      },
    ],
    nextStart: dayOf({
      year,
      month: month + 1,
      day: BILLING_START_DAY,
    },),
  };
}

//endregion The billing period

//region The decision

/**
 What is to happen: the jobs go to GitHub's machines, they may go to Namespace again, or everything stays as it is.
 */
export type Decision = 'stop' | 'start-again' | 'leave';

/**
 What the machines are to do.

 Somebody who sent the jobs to GitHub by hand, as when Namespace is down, left no day behind, and this never takes that
 back.

 @param used - what the period has used so far

 @param onGitHub - whether the jobs go to GitHub's machines now

 @param stoppedUntil - the day an earlier stop of this rule ends, empty when there was none

 @param now - the moment

 @returns the decision

 @example
 ```ts
 decisionOf({ used: { unitMinutes: 249_000, cacheGigabyteHours: 0 }, onGitHub: false, stoppedUntil: '', now }); // 'stop'
 ```
 */
export function decisionOf({
  used,
  onGitHub,
  stoppedUntil,
  now,
}: {
  readonly used: NamespaceUse;
  readonly onGitHub: boolean;
  readonly stoppedUntil: string;
  readonly now: Date;
},): Decision {
  /**
   Whether either amount would run out with the jobs that are still to end.
   */
  const usedUp = ((used.unitMinutes + KEPT_FREE.unitMinutes) >= (INCLUDED.unitMinutes + ALLOWED_BEYOND.unitMinutes))
    || ((used.cacheGigabyteHours + KEPT_FREE.cacheGigabyteHours)
      >= (INCLUDED.cacheGigabyteHours + ALLOWED_BEYOND.cacheGigabyteHours));
  if (usedUp) return onGitHub ? 'leave' : 'stop';
  /**
   Whether this rule stopped the machines and the period it did so for is over.
   */
  const over = (stoppedUntil !== '') && (now.toISOString() >= stoppedUntil);
  return onGitHub && over ? 'start-again' : 'leave';
}

//endregion The decision
