import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { reconcileCap, } from './cap.ts';
import {
  BURST_MS,
  DEFAULT_IO_WEIGHT,
  INTERVAL_MS,
  NOT_MEASURED,
  SAMPLE_EVERY_ITERATIONS,
} from './constants.ts';
import { reconcileIoWeightOrLog, } from './io-weight.ts';
import {
  describeHardware,
  recordMetric,
  recordSessions,
  recordThermal,
} from './pass-metrics.ts';
import { samplePower, } from './power.ts';
import { readPressure, } from './pressure.ts';
import { writeSample, } from './samples.ts';
import { INITIAL_SESSION_WATCH, } from './session-watch.ts';
import type {
  PassInputs,
  PowerSample,
  WatchState,
} from './types.ts';

/**
 Advances the tick time of a failed pass, so the next pass measures scheduler lag from the tick that failed.

 @param state - state before the failed pass
 
 @param now - `performance.now()` of the failed tick

 @returns the state after a failed pass, with only the tick time advanced

 @example
 ```ts
 state = stateAfterFailedPass({ state, now: performance.now(), },);
 ```
 */
export function stateAfterFailedPass({
  state,
  now,
}: Readonly<{
  state: WatchState;
  now: number;
}>,): WatchState {
  return {
    ...state,
    previousTickAt: now,
  };
}

/**
 Runs one watcher pass: reconciles the cap, samples power and pressure, advances every streak,
 tracks burst mode and writes a sample row when due.
 IO pressure is deliberately not sampled; instead the cgroup's `io.bfq.weight` (read under BFQ) and `io.weight`
 (read by iocost) are lowered every pass so tool commands yield the NVMe to the desktop
 (2026-10-29, `doc/planning/agent-search-io-throttle.md`; the BFQ file was added on 2026-11-01, because BFQ ignores
 `io.weight`). A weight file that is missing or refuses the write is logged and does not stop the rest of the pass.
 A failure after a metric was logged is logged as `WATCHER-ERROR` and returns the state the pass had reached, so the
 logged alert or clear and its streak are not rolled back.

 @param state - state from the previous pass
 
 @param inputs - constant pass inputs
 
 @param now - `performance.now()` of this tick

 @returns the state for the next pass, with the tick time advanced even when the pass fails

 @example
 ```ts
 state = await runPass({ state, inputs, now: performance.now(), },);
 ```
 */
export async function runPass({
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
    tag: runPass.name,
    l: inputs.l,
  },);
  return await (async function runPassSteps(): Promise<WatchState> {
    /**
     State reached by this pass, which a failure keeps so logged alerts and the tick time survive it.
     */
    let reached = stateAfterFailedPass({
      state,
      now,
    },);
    try {
      /**
       Thread cap in force after reconciling the cgroup.
       */
      const { threads: cap, } = await reconcileCap({
        capFile: inputs.paths
          .capFile,
        cgroupFile: inputs.paths
          .cgroupFile,
        totalThreads: inputs.totalThreads,
        l: rl,
      },);
      await reconcileIoWeightOrLog({
        ioWeightFile: inputs.paths
          .ioWeightFile,
        ioBfqWeightFile: inputs.paths
          .ioBfqWeightFile,
        weight: DEFAULT_IO_WEIGHT,
        l: rl,
      },);
      /**
       Power and clock measurements of this pass.
       */
      const power = await samplePower({
        sensors: inputs.sensors,
        procRoot: inputs.paths
          .procRoot,
        previous: state.reading,
        at: now,
      },);
      /**
       Hardware text shared by the alert lines of this pass.
       */
      const detail = describeHardware(power,);
      /**
       State with this pass's tick bookkeeping applied.
       */
      const ticked: WatchState = {
        ...state,
        reading: power.reading,
        previousTickAt: now,
        iteration: state.iteration + 1,
      };
      reached = recordMetric({
        state: ticked,
        metric: 'scheduler-lag-ms',
        value: Math.max(
          0,
          now - state.previousTickAt
            - INTERVAL_MS,
        ),
        cap,
        detail,
        inputs,
      },);
      /**
       CPU pressure `some avg10` sampled once for both the metric and the sample row.
       */
      const cpuPressure = await readPressure({
        file: join(
          inputs.paths
            .procRoot,
          'pressure',
          'cpu',
        ),
        kind: 'some',
      },);
      reached = recordMetric({
        state: reached,
        metric: 'cpu-pressure-some-avg10',
        value: cpuPressure,
        cap,
        detail,
        inputs,
      },);
      reached = recordMetric({
        state: reached,
        metric: 'memory-pressure-some-avg10',
        value: await readPressure({
          file: join(
            inputs.paths
              .procRoot,
            'pressure',
            'memory',
          ),
          kind: 'some',
        },),
        cap,
        detail,
        inputs,
      },);
      reached = await recordSessions({
        state: reached,
        inputs,
        now,
      },);
      reached = await recordThermal({
        state: reached,
        power,
        cap,
        detail,
        inputs,
      },);
      return await writeDue({
        state: reached,
        inputs,
        power,
        cap,
        now,
        cpuPressure,
      },);
    } catch (error) {
      rl.error(`WATCHER-ERROR ${caughtValueText(error,)}`,);
      return reached;
    }
  }());
}

/**
 Updates burst mode from the package power step and writes a sample row when one is due.

 
 @param state - state after the metrics were recorded
 
 @param inputs - constant pass inputs
 
 @param power - this pass's power sample
 
 @param cap - thread cap in force
 
 @param now - `performance.now()` of this tick
 
 @param cpuPressure - CPU pressure `some avg10` the pass already sampled for its metric

 @returns the state with burst and sample bookkeeping updated

 @example
 ```ts
 state = await writeDue({ state, inputs, power, cap: 28, now, cpuPressure: 1.2, },);
 ```
 */
export async function writeDue({
  state,
  inputs,
  power,
  cap,
  now,
  cpuPressure,
}: Readonly<{
  state: WatchState;
  inputs: PassInputs;
  power: PowerSample;
  cap: number;
  now: number;
  cpuPressure: number;
}>,): Promise<WatchState> {
  /**
   Whether package power moved by more than the burst step since the previous pass.
   */
  const stepped = Math.abs(power.watts - state.previousPassWatts,) > inputs.burstStepWatts;
  /**
   Time until which every pass is sampled.
   */
  const burstUntil = stepped ? now + BURST_MS : state.burstUntil;
  /**
   Package watts to compare the next pass against.
   */
  const previousPassWatts = Number.isNaN(power.watts,) ? state.previousPassWatts : power.watts;
  /**
   Whether burst mode is on.
   */
  const burst = now < burstUntil;
  if (((state.iteration % SAMPLE_EVERY_ITERATIONS) !== 0) && (!burst)) {
    return {
      ...state,
      burstUntil,
      previousPassWatts,
    };
  }
  /**
   Local date of the sample file written.
   */
  const sampleDay = await writeSample({
    paths: inputs.paths,
    sensors: inputs.sensors,
    power,
    cap,
    burst,
    sampleDay: state.sampleDay,
    cpuPressure,
  },);
  return {
    ...state,
    burstUntil,
    previousPassWatts,
    sampleDay,
  };
}

/**
 State before the first pass: every metric quiet, no energy reading, no burst.
 */
export const INITIAL_STATE_BASE: Omit<WatchState, 'streaks' | 'reading' | 'previousTickAt'> = {
  iteration: 0,
  burstUntil: 0,
  previousPassWatts: NOT_MEASURED,
  sampleDay: '',
  sessionWatch: INITIAL_SESSION_WATCH,
};
