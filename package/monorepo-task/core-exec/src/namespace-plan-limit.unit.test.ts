/**
 The rules that stop Namespace's machines before the plan is used up, and the reading of the answers they rest on.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ALLOWED_BEYOND,
  billingPeriodOf,
  decisionOf,
  INCLUDED,
  KEPT_FREE,
  usedInPart,
  valueOfVariable,
} from '../dist/final/node/namespace-plan-limit-testing.mjs';

/**
 A moment inside the period from 26 December 2026.
 */
const NOW = new Date('2026-12-31T23:00:00Z',);

/**
 The day that period's successor starts.
 */
const NEXT = '2027-01-26';

/**
 A use that leaves room.
 */
const LITTLE = {
  unitMinutes: 1,
  cacheGigabyteHours: 1,
};

await describe({
  name: '',
  children: [
    describe({
      name: billingPeriodOf.name,
      children: [
        {
          name: 'spans the turn of the year and asks up to the day before each last one',
          now: '2026-12-31T23:00:00Z',
          days: ['2026-12-26', '2026-12-30', '2027-01-01', '2027-01-24',],
          next: '2027-01-26',
        },
        {
          name: 'still counts to the last month on the day before the start',
          now: '2027-01-25T23:59:59Z',
          days: ['2026-12-26', '2026-12-30', '2027-01-01', '2027-01-24',],
          next: '2027-01-26',
        },
        {
          name: 'begins at midnight of the start day',
          now: '2027-01-26T00:00:00Z',
          days: ['2027-01-26', '2027-01-30', '2027-02-01', '2027-02-24',],
          next: '2027-02-26',
        },
        {
          name: 'ends February at its own last day',
          now: '2028-02-27T12:00:00Z',
          days: ['2028-02-26', '2028-02-28', '2028-03-01', '2028-03-24',],
          next: '2028-03-26',
        },
      ].map(function periodCase({ name, now, days, next, },) {
        return it({
          name,
          fn: async () => {
            const period = billingPeriodOf({ now: new Date(now,), },);
            expect(period.parts.flatMap(function daysOf(part,): readonly string[] {
              return [part.from, part.to,];
            },),).toEqual(days,);
            expect(period.nextStart,).toBe(next,);
          },
        },);
      },),
    },),
    describe({
      name: decisionOf.name,
      children: [
        {
          name: 'leaves the machines alone while there is room',
          used: LITTLE,
          onGitHub: false,
          stoppedUntil: '',
          decision: 'leave',
        },
        {
          name: 'stops when the unit minutes reach what is kept free',
          used: { ...LITTLE, unitMinutes: INCLUDED.unitMinutes - KEPT_FREE.unitMinutes, },
          onGitHub: false,
          stoppedUntil: '',
          decision: 'stop',
        },
        {
          name: 'goes on one minute before that',
          used: { ...LITTLE, unitMinutes: INCLUDED.unitMinutes - KEPT_FREE.unitMinutes - 1, },
          onGitHub: false,
          stoppedUntil: '',
          decision: 'leave',
        },
        {
          name: 'stops for the cache alone',
          used: {
            ...LITTLE,
            cacheGigabyteHours: (INCLUDED.cacheGigabyteHours + ALLOWED_BEYOND.cacheGigabyteHours)
              - KEPT_FREE.cacheGigabyteHours,
          },
          onGitHub: false,
          stoppedUntil: '',
          decision: 'stop',
        },
        {
          name: 'says nothing again while it is stopped',
          used: INCLUDED,
          onGitHub: true,
          stoppedUntil: NEXT,
          decision: 'leave',
        },
        {
          name: 'stays stopped until the period is over, even when the use reads low',
          used: LITTLE,
          onGitHub: true,
          stoppedUntil: NEXT,
          decision: 'leave',
        },
        {
          name: 'starts again once the day has come',
          used: LITTLE,
          onGitHub: true,
          stoppedUntil: '2026-12-26',
          decision: 'start-again',
        },
        {
          name: 'never takes back what somebody set by hand',
          used: LITTLE,
          onGitHub: true,
          stoppedUntil: '',
          decision: 'leave',
        },
      ].map(function decisionCase({ name, used, onGitHub, stoppedUntil, decision, },) {
        return it({
          name,
          fn: async () => {
            expect(decisionOf({ used, onGitHub, stoppedUntil, now: NOW, },),).toBe(decision,);
          },
        },);
      },),
    },),
    describe({
      name: usedInPart.name,
      children: [
        it({
          name: 'reads the counts Namespace writes as text, and the cache in hours',
          fn: async () => {
            expect(usedInPart({
              compute: { total: { instanceMinutes: { unit: '149004', wall: '9850', }, builds: {}, }, },
              volumes: { total: { cacheSnapshotGbMinutes: '794450', }, },
            },),).toEqual({ unitMinutes: 149_004, cacheGigabyteHours: 794_450 / 60, },);
          },
        },),
        it({
          name: 'reads a count that is left out as zero',
          fn: async () => {
            expect(usedInPart({ compute: { total: { instanceMinutes: {}, }, }, volumes: { total: {}, }, },),)
              .toEqual({ unitMinutes: 0, cacheGigabyteHours: 0, },);
          },
        },),
        ...[
          { name: 'an answer without a total', compute: {}, volumes: { total: {}, }, },
          { name: 'an answer about volumes that is no object', compute: { total: { instanceMinutes: {}, }, }, volumes: '', },
          {
            name: 'a count that is no number',
            compute: { total: { instanceMinutes: { unit: 'many', }, }, },
            volumes: { total: {}, },
          },
        ].map(function refusedCase({ name, compute, volumes, },) {
          return it({
            name: `refuses ${name}, which would read as nothing used`,
            fails: true,
            fn: async () => {
              usedInPart({ compute, volumes, },);
            },
          },);
        },),
      ],
    },),
    describe({
      name: valueOfVariable.name,
      children: [
        it({
          name: 'finds a variable and answers empty for one that is not there',
          fn: async () => {
            const variables = [{ name: 'OTHER', value: 'x', }, { name: 'WANTED', value: 'true', },];
            expect(valueOfVariable({ variables, name: 'WANTED', },),).toBe('true',);
            expect(valueOfVariable({ variables, name: 'MISSING', },),).toBe('',);
          },
        },),
        it({
          name: 'refuses an answer that is no list',
          fails: true,
          fn: async () => {
            valueOfVariable({ variables: { message: 'Bad credentials', }, name: 'WANTED', },);
          },
        },),
      ],
    },),
  ],
},);
