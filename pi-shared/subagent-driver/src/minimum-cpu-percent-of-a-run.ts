/**
 The smallest CPU share a Pi run may be started with, the words that say why, and what that smallest value rests on.

 `--cpu-percent` is a percentage of one processor: systemd writes it to the run unit's `CPUQuota=<n>%` and the kernel writes that
 to the unit's `cpu.max`. A session that meant two processors once wrote the number 2 into a batch list's percentage field, so
 eight starts of 2026-12-20 ran with `CPUQuota=2%` and were throttled for almost every period until the driver's start-up waits
 ran out; the record is `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`. The option is named `--cpu-percent` and
 the batch field `cpuPercent` since the owner's answer of 2026-12-20, and the old names are refused. This guard refuses a value
 so small that a start cannot finish its start-up work inside the waits the driver gives it, before a worktree, a run folder or
 a unit is made.

 The smallest value rests on a measurement of what a start on this machine costs in CPU time, recorded beside the value and in that
 troubleshooting record: a real start of 2026-12-20T10:06:15-05:00 under `CPUQuota=200%` used 7,223,230 microseconds of CPU time
 when the driver recorded the feed's `state` line at Pi's first answer to `get_state` (the measurement's feed line is quoted in
 that record). The driver gives one start-up answer `START_UP_ANSWER_MILLISECONDS` (120000 ms), so a quota must supply that
 measured CPU cost inside one bound. Four times that measured cost is the headroom this value keeps for a colder or more loaded
 start: 4 * 7.22323 s / 120 s = 24.0774% of one processor, rounded up to the smallest whole percentage, 25%. A start at 25% has
 30 CPU-seconds available inside one start-up bound, which is 4.15 times the measured 7.22323 s.

 @module
 */

import { START_UP_ANSWER_MILLISECONDS, } from './driver-constants.ts';

/**
 Microseconds of CPU time the measured start of 2026-12-20T10:06:15-05:00 had used when Pi first answered `get_state`, under
 `CPUQuota=200%` (the feed's `state` line carried `"cpuUsedMicroseconds":7223230`; the measurement is quoted in
 `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`).
 */
export const MEASURED_START_CPU_MICROSECONDS = 7_223_230;

/**
 Microseconds in one second.
 */
const MICROSECONDS_PER_SECOND = 1_000_000;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Parts in one whole, which turns a CPU share into a percentage.
 */
const PERCENT = 100;

/**
 How many times the measured start cost the smallest accepted quota must cover inside one start-up bound, leaving room for a
 colder cache or a busier host.
 */
const START_COST_HEADROOM_FACTOR = 4;

/**
 Seconds the driver gives one start-up answer.
 */
const START_UP_BOUND_SECONDS = START_UP_ANSWER_MILLISECONDS / MILLISECONDS_PER_SECOND;

/**
 Seconds of CPU the measured start used before Pi first answered.
 */
const MEASURED_START_CPU_SECONDS = MEASURED_START_CPU_MICROSECONDS / MICROSECONDS_PER_SECOND;

/**
 The unrounded percentage the headroom factor gives, which the accepted value is rounded up from.
 */
const UNROUNDED_MINIMUM_PERCENT = ((START_COST_HEADROOM_FACTOR * MEASURED_START_CPU_SECONDS) / START_UP_BOUND_SECONDS) * PERCENT;

/**
 The smallest `--cpu-percent` a Pi run may be started with, as a percentage of one processor: 25, rounded up from 24.0774%.

 A percentage of one processor, so `200` is two processors.
 */
export const MINIMUM_CPU_PERCENT_OF_A_RUN: number = Math.ceil(UNROUNDED_MINIMUM_PERCENT,);

/**
 What the smallest accepted `--cpu-percent` rests on, in words a refusal carries.
 */
export const MINIMUM_CPU_PERCENT_BASIS: string =
  `it gives ${String(START_COST_HEADROOM_FACTOR,)} times the measured ${String(MEASURED_START_CPU_MICROSECONDS,)} microseconds of CPU time a start on this machine had used when Pi first answered get_state on 2026-12-20 under CPUQuota=200% (feed state line, recorded in doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md), inside the ${String(START_UP_ANSWER_MILLISECONDS,)} ms the driver gives one start-up answer: ${String(START_COST_HEADROOM_FACTOR,)} × ${String(MEASURED_START_CPU_SECONDS,)} s / ${String(START_UP_BOUND_SECONDS,)} s = ${UNROUNDED_MINIMUM_PERCENT.toFixed(2,)}% of one processor, rounded up to ${String(MINIMUM_CPU_PERCENT_OF_A_RUN,)}`;

/**
 Says why a `--cpu-percent` value is too small to start a Pi run, in the words a refusal carries.

 @param value - the CPU percentage the command line or batch entry named

 @returns the refusal sentence, which names `--cpu-percent`, its unit, the value, the smallest accepted value, and what that rests on

 @example
 ```ts
 const refusal = cpuPercentTooSmallOf({ value: 2, });
 ```
 */
export function cpuPercentTooSmallOf({ value, }: { readonly value: number },): string {
  return `--cpu-percent=${String(value,)} is too small to start a Pi run: --cpu-percent is a percentage of one processor, so 200 is two processors. The smallest value this command accepts is ${String(MINIMUM_CPU_PERCENT_OF_A_RUN,)}: ${MINIMUM_CPU_PERCENT_BASIS}.`;
}

/**
 Says whether a `--cpu-percent` value is below the smallest value a run may be started with.

 @param value - the CPU percentage the command line or batch entry named

 @returns whether the value is too small

 @example
 ```ts
 const tooSmall = cpuPercentIsTooSmall({ value: 2, });
 ```
 */
export function cpuPercentIsTooSmall({ value, }: { readonly value: number },): boolean {
  return value < MINIMUM_CPU_PERCENT_OF_A_RUN;
}

/**
 The measurement and arithmetic beside the accepted value, for a reader and a test.

 @returns the measured CPU use, the headroom, the start-up bound, the unrounded percentage and the accepted value
 */
export const MINIMUM_CPU_PERCENT_MEASUREMENT: {
  readonly cpuUsedMicroseconds: number;
  readonly headroomFactor: number;
  readonly startUpAnswerMilliseconds: number;
  readonly unroundedMinimumPercent: number;
  readonly minimumPercent: number;
} = {
  cpuUsedMicroseconds: MEASURED_START_CPU_MICROSECONDS,
  headroomFactor: START_COST_HEADROOM_FACTOR,
  startUpAnswerMilliseconds: START_UP_ANSWER_MILLISECONDS,
  unroundedMinimumPercent: UNROUNDED_MINIMUM_PERCENT,
  minimumPercent: MINIMUM_CPU_PERCENT_OF_A_RUN,
};

/**
 Says why the old option name `--cpu` is refused, naming the new option and batch field, the unit in plain words, and the value
 the caller gave so the caller can carry it over.

 @param value - the value the old option was given, as the caller wrote it

 @returns the refusal sentence, which names the new option and batch field and the value the caller gave

 @example
 ```ts
 const refusal = oldCpuOptionRefusalOf({ value: '200', });
 ```
 */
export function oldCpuOptionRefusalOf({ value, }: { readonly value: string },): string {
  return `--cpu is no longer read: use --cpu-percent (in a batch list, cpuPercent), a percentage of one processor, so 200 is two processors; carry over --cpu=${value} as --cpu-percent=${value}.`;
}

/**
 Says why the old batch field name `cpu` is refused, naming the new field and option, the unit in plain words, and the value the
 caller gave so the caller can carry it over.

 @param value - the value the old field held, as the list wrote it

 @returns the refusal sentence, which names the new field and option and the value the caller gave

 @example
 ```ts
 const refusal = oldCpuFieldRefusalOf({ value: 200, });
 ```
 */
export function oldCpuFieldRefusalOf({ value, }: { readonly value: unknown },): string {
  /**
   The value as the list wrote it, so the caller can carry it over exactly.
   */
  const shown = JSON.stringify(value,) ?? String(value,);
  return `cpu is no longer read: use cpuPercent (on a command line, --cpu-percent), a percentage of one processor, so 200 is two processors; carry over "cpu": ${shown} as "cpuPercent": ${shown}.`;
}
