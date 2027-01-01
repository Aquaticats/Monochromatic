import { readFile, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  ABSENT,
  MILLI_PER_UNIT,
  MIN_THREADS,
  TONE_DOWN_STEP,
} from './constants.ts';
import { watchSessionsAndMemory, } from './session-watch.ts';
import { advanceStreak, } from './streak.ts';
import type {
  Metric,
  PassInputs,
  PowerSample,
  WatchState,
} from './types.ts';

/**
 Builds the hardware part of an alert line from a power sample.

 @param power - this pass's power sample

 @returns text such as `package 74 W, average clock 4446 MHz`, empty when nothing was measured

 @example
 ```ts
 describeHardware(power,); // 'package 74 W, average clock 4446 MHz'
 ```
 */
export function describeHardware(power: PowerSample,): string {
  /**
   Text pieces of the hardware description.
   */
  const parts: string[] = [];
  if (!Number.isNaN(power.watts,)) parts.push(`package ${power.watts
    .toFixed(0,)} W`,);
  if (!Number.isNaN(power.mhz,)) parts.push(`average clock ${power.mhz} MHz`,);
  return parts.join(', ',);
}

/**
 Records one sample of a metric and logs the alert or clear it causes.

 
 @param state - state before this sample
 
 @param metric - which metric
 
 @param value - the sample value
 
 @param cap - thread cap in force
 
 @param detail - hardware text for the alert line
 
 @param inputs - constant pass inputs

 @returns the state with the metric's streak advanced

 @example
 ```ts
 recordMetric({ state, metric: 'scheduler-lag-ms', value: 12, cap: 28, detail: '', inputs, },);
 ```
 */
export function recordMetric({
  state,
  metric,
  value,
  cap,
  detail,
  inputs,
}: Readonly<{
  state: WatchState;
  metric: Metric;
  value: number;
  cap: number;
  detail: string;
  inputs: PassInputs;
}>,): WatchState {
  /**
   Logger tagged with this function.
   */
  const rl = tagged({
    tag: recordMetric.name,
    l: inputs.l,
  },);
  /**
   Limit of this metric.
   */
  const limit = inputs.limits[metric];
  /**
   The advanced streak and the event it caused.
   */
  const {
    streak,
    event,
  } = advanceStreak({
    streak: state.streaks[metric],
    isBad: value >= limit,
  },);
  if (event === 'alert') {
    rl.warn(
      `ALERT ${metric}=${value.toFixed(1,)} (limit ${limit}), cap ${cap} threads; ${detail}; `
        + `to tone down write ${Math.max(
          MIN_THREADS,
          cap - TONE_DOWN_STEP,
        )} to ${inputs.paths
          .capFile}`,
    );
  } else if (event === 'clear') {
    rl.info(`CLEAR ${metric}=${value.toFixed(1,)} (limit ${limit}), cap ${cap} threads`,);
  }
  return {
    ...state,
    streaks: {
      ...state.streaks,
      [metric]: streak,
    },
  };
}

/**
 Computes the throttle shortfall: how far the average clock sits below the boost-off clock while Tctl is at the target.
 Counting only at the target keeps idle cores' low clocks from raising the alert.

 
 @param celsius - Tctl in degrees Celsius
 
 @param mhz - average clock in MHz
 
 @param inputs - constant pass inputs

 @returns the shortfall in MHz, 0 below the target

 @example
 ```ts
 throttleShortfall({ celsius: 95, mhz: 4000, inputs, },); // 490 with the default boost-off clock
 ```
 */
export function throttleShortfall({
  celsius,
  mhz,
  inputs,
}: Readonly<{
  celsius: number;
  mhz: number;
  inputs: PassInputs;
}>,): number {
  return celsius >= inputs.thermalTargetCelsius ? Math.max(
    0,
    inputs.boostOffMhz - mhz,
  ) : 0;
}

/**
 Runs the session watch of this pass, which a failure of never stops the cap, the weights, the alerts or the sample row.

 @param state - state after this pass's metrics were recorded

 @param inputs - constant pass inputs

 @param now - current time in milliseconds

 @returns the state with the session watch's streaks replaced, unchanged when the watch could not read the process table or
 the host's memory

 @example
 ```ts
 state = await recordSessions({ state, inputs, now, },);
 ```
 */
export async function recordSessions({
  state,
  inputs,
  now,
}: Readonly<{
  state: WatchState;
  inputs: PassInputs;
  now: number;
}>,): Promise<WatchState> {
  /**
   Logger tagged with this function.
   */
  const rl = tagged({
    tag: recordSessions.name,
    l: inputs.l,
  },);
  try {
    return {
      ...state,
      sessionWatch: await watchSessionsAndMemory({
        state: state.sessionWatch,
        paths: inputs.paths,
        limits: inputs.sessionLimits,
        ending: inputs.ending,
        l: inputs.l,
        notify: inputs.notify,
        now,
      },),
    };
  } catch (error) {
    rl.error(`SESSION-WATCH-FAILED ${caughtValueText(error,)}`,);
    return state;
  }
}

/**
 Reads the Tctl file and logs at error when the read itself fails.

 @param file - Tctl input path

 @param tl - logger tagged with the reading function

 @returns the file text, or {@link ABSENT} when the read failed

 @example
 ```ts
 await readThermalTextOrLog({ file: '/sys/class/hwmon/hwmon0/temp1_input', tl, },);
 ```
 */
async function readThermalTextOrLog({
  file,
  tl,
}: Readonly<{
  file: string;
  tl: Logger;
}>,): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  } catch (error) {
    tl.error(
      `THERMAL-READ-FAILED ${file}: ${caughtValueText(error,)}; the thermal throttle metric is not sampled this pass`,
    );
    return ABSENT;
  }
}

/**
 Records the thermal throttle metric when both Tctl and the average clock are known.
 A read failure or content that is not a finite number leaves the state unchanged and logs why the metric was not sampled.

 @param state - state after the pressure metrics were recorded
 
 @param power - this pass's power sample
 
 @param cap - thread cap in force
 
 @param detail - hardware text for the alert line
 
 @param inputs - constant pass inputs

 @returns the state with the throttle streak advanced, unchanged when Tctl or the clock is unavailable

 @example
 ```ts
 await recordThermal({ state, power, cap: 28, detail: 'package 74 W', inputs, },);
 ```
 */
export async function recordThermal({
  state,
  power,
  cap,
  detail,
  inputs,
}: Readonly<{
  state: WatchState;
  power: PowerSample;
  cap: number;
  detail: string;
  inputs: PassInputs;
}>,): Promise<WatchState> {
  if ((inputs.sensors
    .temperatureFile
    === ABSENT) || Number.isNaN(power.mhz,)) return state;
  /**
   Logger tagged with this function.
   */
  const tl = tagged({
    tag: recordThermal.name,
    l: inputs.l,
  },);
  /**
   Tctl file contents, or ABSENT when the read itself failed and was logged.
   */
  const text = await readThermalTextOrLog({
    file: inputs.sensors
      .temperatureFile,
    tl,
  },);
  if (text === ABSENT) return state;
  /**
   Trimmed contents of the Tctl file.
   */
  const trimmed = text.trim();
  /**
   Millidegrees Celsius as a number.
   */
  const milliCelsius = Number(trimmed,);
  if ((trimmed === ABSENT) || (!Number.isFinite(milliCelsius,))) {
    tl.warn(
      `THERMAL-CONTENT-INVALID ${inputs.sensors
        .temperatureFile} holds ${JSON.stringify(trimmed,)}; the thermal throttle metric is not sampled this pass`,
    );
    return state;
  }
  /**
   Tctl in degrees Celsius.
   */
  const celsius = milliCelsius / MILLI_PER_UNIT;
  return recordMetric({
    state,
    metric: 'cpu-thermal-throttle-mhz',
    value: throttleShortfall({
      celsius,
      mhz: power.mhz,
      inputs,
    },),
    cap,
    detail: `Tctl ${celsius.toFixed(1,)}, ${detail}`,
    inputs,
  },);
}
