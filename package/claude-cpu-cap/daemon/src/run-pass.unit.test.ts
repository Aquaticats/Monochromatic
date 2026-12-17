import { mkdir, readdir, readFile, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { ABSENT, DEFAULT_BOOST_OFF_MHZ, DEFAULT_IO_WEIGHT, DEFAULT_THERMAL_TARGET_CELSIUS, INTERVAL_MS, PERIOD_USEC, SAMPLE_HEADER, } from './constants.ts';
import { discoverSensors, } from './hwmon.ts';
import {
  describeHardware,
  recordThermal,
  throttleShortfall,
} from './pass-metrics.ts';
import { resolveLimits, resolveSessionLimits, resolveThermalTuning, } from './paths.ts';
import { NO_READING, } from './power.ts';
import {
  INITIAL_STATE_BASE,
  runPass,
  stateAfterFailedPass,
} from './run-pass.ts';
import { INITIAL_STREAKS, } from './streak.ts';
import {
  makeHost,
  notificationRecorder,
  recordingEnding,
  recordingLogger,
  type RecordingLogger,
  TOOL_CGROUP_LEAF,
} from './test-fixture.ts';
import type {
  PassInputs,
  WatchState,
} from './types.ts';

/**
 Builds pass inputs for a fresh disposable host, which removes itself when the
 caller's scope ends.

 @param env - `CPU_WATCH_LIMIT_*` overrides
 @param cpuPressure - CPU pressure written into the fixture

 @returns the inputs, the logger recording their output, the host root, and an
   async disposer that removes the host
 */
async function makeInputs({ env, cpuPressure, }: Readonly<{
  env: Readonly<Record<string, string>>;
  cpuPressure: number;
}>,): Promise<Readonly<{
  inputs: PassInputs;
  l: RecordingLogger;
  root: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}>> {
  /**
   Disposable host.
   */
  const host = await makeHost({ threads: '28', cpuPressure, },);
  const { root, paths, } = host;
  /**
   Recorder for the logged lines.
   */
  const l = recordingLogger();
  return {
    root,
    l,
    inputs: {
      paths,
      sensors: await discoverSensors(paths.hwmonRoot,),
      limits: resolveLimits(env,),
      ...resolveThermalTuning(env,),
      totalThreads: 32,
      sessionLimits: resolveSessionLimits(env,),
      // A pass of this suite judges no hook run, and the ending records rather than sending whatever it is asked to.
      ending: recordingEnding({
        mode: 'report',
        intervalMs: INTERVAL_MS,
      },),
      notify: notificationRecorder().notify,
      l,
    },
    [Symbol.asyncDispose]: async function removeHostFixture(): Promise<void> {
      await host[Symbol.asyncDispose]();
    },
  };
}

/**
 State before the first pass.
 */
const FRESH: WatchState = { ...INITIAL_STATE_BASE, streaks: INITIAL_STREAKS, reading: NO_READING, previousTickAt: 0, };

/**
 Runs several passes one interval apart.

 @param inputs - pass inputs
 @param passes - number of passes
 @param start - state to start from

 @returns the state after the last pass
 */
async function runPasses({ inputs, passes, start, }: Readonly<{
  inputs: PassInputs;
  passes: number;
  start: WatchState;
}>,): Promise<WatchState> {
  return Array.from({ length: passes, }, function passNumber(_unused, index,): number {
    return index + 1;
  },).reduce(async function next(previous: Promise<WatchState>, pass,): Promise<WatchState> {
    return runPass({ state: await previous, inputs, now: pass * INTERVAL_MS, },);
  }, Promise.resolve(start,),);
}

await describe({
  name: 'run-pass',
  children: [
    it({
      name: 'describeHardware lists what was measured',
      fn: async function describes() {
        /**
         A power sample with watts and clock only.
         */
        const base = { reading: NO_READING, watts: 74.8, chiplet1Watts: Number.NaN, chiplet2Watts: Number.NaN, mhz: 4_446, };
        expect(describeHardware(base,),).toBe('package 75 W, average clock 4446 MHz',);
        expect(describeHardware({ ...base, watts: Number.NaN, mhz: Number.NaN, },),).toBe('',);
      },
    },),
    it({
      name: 'throttleShortfall counts the clock deficit only at the thermal target',
      fn: async function shortfall() {
        /**
         Inputs with the default tuning.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, } = fixture;
        expect(throttleShortfall({ celsius: DEFAULT_THERMAL_TARGET_CELSIUS, mhz: DEFAULT_BOOST_OFF_MHZ - 490, inputs, },),).toBe(490,);
        expect(throttleShortfall({ celsius: 94.9, mhz: 1_000, inputs, },),).toBe(0,);
        expect(throttleShortfall({ celsius: DEFAULT_THERMAL_TARGET_CELSIUS, mhz: 4_600, inputs, },),).toBe(0,);
      },
    },),
    it({
      name: 'quiet passes apply the cap, write one sample on the fifth pass and log no alert',
      fn: async function quietPasses() {
        /**
         Inputs for a healthy host.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        /**
         State after five passes.
         */
        const state = await runPasses({ inputs, passes: 5, start: FRESH, },);
        expect(state.iteration,).toBe(5,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${28 * PERIOD_USEC} ${PERIOD_USEC}`,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.weight',), 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.bfq.weight',), 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(l.messages.warn,).toEqual([],);
        expect(l.messages.error,).toEqual([],);
        /**
         Daily sample files written under the fixture.
         */
        const files = await readdir(inputs.paths.sampleDir,);
        expect(files,).toHaveLength(1,);
        const sampleLines = (await readFile(join(inputs.paths.sampleDir, files[0] ?? '',), 'utf8',)).trimEnd().split('\n',);
        expect(sampleLines,).toHaveLength(2,);
        const cpuPressureColumn = SAMPLE_HEADER.trimEnd().split(',',).indexOf('cpu_pressure_some_avg10',);
        expect(sampleLines[1]?.split(',',)[cpuPressureColumn],).toBe('0.0',);
      },
    },),
    it({
      name: 'a cgroup without any weight file logs IO-WEIGHT-UNAVAILABLE but the pass still applies the cap and advances',
      fn: async function noWeightFiles() {
        /**
         Inputs for a host whose cgroup directory has no weight file.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        await rm(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.weight',),);
        await rm(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.bfq.weight',),);
        /**
         State after one pass.
         */
        const state = await runPass({ state: FRESH, inputs, now: INTERVAL_MS, },);
        expect(state.iteration,).toBe(1,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${28 * PERIOD_USEC} ${PERIOD_USEC}`,);
        expect(l.messages.warn,).toHaveLength(1,);
        expect(l.messages.warn[0],).toContain('IO-WEIGHT-UNAVAILABLE',);
        expect(l.messages.error,).toEqual([],);
      },
    },),
    it({
      name: 'a weight file that fails logs IO-WEIGHT-FAILED but the pass still applies the cap and the other weight',
      fn: async function failingWeightFile() {
        /**
         Inputs for a host whose io.weight cannot be read as a file.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        await rm(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.weight',),);
        await mkdir(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.weight',),);
        /**
         State after one pass.
         */
        const state = await runPass({ state: FRESH, inputs, now: INTERVAL_MS, },);
        expect(state.iteration,).toBe(1,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${28 * PERIOD_USEC} ${PERIOD_USEC}`,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.bfq.weight',), 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(l.messages.error,).toHaveLength(1,);
        expect(l.messages.error[0],).toContain('IO-WEIGHT-FAILED',);
      },
    },),
    it({
      name: 'positive control: a CPU pressure limit of 0 raises ALERT on the third pass, and CLEAR after recovery',
      fn: async function alertsAndClears() {
        /**
         Inputs whose CPU pressure limit is 0, so any pressure is bad.
         */
        await using fixture = await makeInputs({ env: { CPU_WATCH_LIMIT_CPU_SOME: '0', }, cpuPressure: 1, },);
        const { inputs, l, root, } = fixture;
        /**
         State after three passes.
         */
        const alerting = await runPasses({ inputs, passes: 3, start: FRESH, },);
        expect(l.messages.warn,).toHaveLength(1,);
        expect(l.messages.warn[0],).toContain('ALERT cpu-pressure-some-avg10=1.0 (limit 0)',);
        expect(l.messages.warn[0],).toContain(`to tone down write 26 to ${inputs.paths.capFile}`,);
        expect(alerting.streaks['cpu-pressure-some-avg10'].alerting,).toBe(true,);
        // A limit above the pressure is the negative control: the same pressure no longer counts as bad.
        await writeFile(join(root, 'proc', 'pressure', 'cpu',), 'some avg10=0.00 avg60=0 avg300=0 total=0\n',);
        const quietLimits = { ...inputs, limits: resolveLimits({},), };
        await runPasses({ inputs: quietLimits, passes: 5, start: alerting, },);
        expect(l.messages.info.some(function isClear(line,): boolean {
          return line.includes('CLEAR cpu-pressure-some-avg10',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'positive control: a memory pressure limit of 0 raises ALERT on the third pass, and CLEAR after recovery',
      fn: async function memoryAlertsAndClears() {
        /**
         Inputs whose memory pressure limit is 0, so any memory pressure is bad.
         */
        await using fixture = await makeInputs({ env: { CPU_WATCH_LIMIT_MEMORY_SOME: '0', }, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        await writeFile(
          join(root, 'proc', 'pressure', 'memory',),
          'some avg10=2.50 avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
        );
        /**
         State after three passes.
         */
        const alerting = await runPasses({ inputs, passes: 3, start: FRESH, },);
        expect(l.messages.warn,).toHaveLength(1,);
        expect(l.messages.warn[0],).toContain('ALERT memory-pressure-some-avg10=2.5 (limit 0)',);
        expect(l.messages.warn[0],).toContain(`to tone down write 26 to ${inputs.paths.capFile}`,);
        expect(alerting.streaks['memory-pressure-some-avg10'].alerting,).toBe(true,);
        // A limit above the pressure is the negative control: the same pressure no longer counts as bad.
        await writeFile(
          join(root, 'proc', 'pressure', 'memory',),
          'some avg10=0.00 avg60=0 avg300=0 total=0\n',
        );
        const quietLimits = { ...inputs, limits: resolveLimits({},), };
        await runPasses({ inputs: quietLimits, passes: 5, start: alerting, },);
        expect(l.messages.info.some(function isMemoryClear(line,): boolean {
          return line.includes('CLEAR memory-pressure-some-avg10',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'a thermal throttle alert needs Tctl at the target and a clock far below the boost-off clock',
      fn: async function throttleAlert() {
        /**
         Inputs with the thermal target lowered to the fixture's 61.5 degrees and a boost-off clock 300 MHz above it.
         */
        await using fixture = await makeInputs({
          env: { CPU_WATCH_LIMIT_TEMP: '61', CPU_WATCH_LIMIT_BOOST_OFF_MHZ: '4750', },
          cpuPressure: 0,
        },);
        const { inputs, l, } = fixture;
        await runPasses({ inputs, passes: 3, start: FRESH, },);
        expect(l.messages.warn[0],).toContain('ALERT cpu-thermal-throttle-mhz=300.0 (limit 300)',);
        expect(l.messages.warn[0],).toContain('Tctl 61.5',);
      },
    },),
    it({
      name: 'a power step larger than the burst step turns burst mode on for the following passes',
      fn: async function burstMode() {
        /**
         Inputs for a healthy host.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, root, } = fixture;
        /**
         State after two passes with a flat counter, giving a known 0 W reading.
         */
        const flat = await runPasses({ inputs, passes: 2, start: FRESH, },);
        expect(flat.burstUntil,).toBe(0,);
        // 100 J over the next 2 s interval is 50 W, a step of 50 W from 0 W.
        await writeFile(join(root, 'hwmon', 'hwmon1', 'energy1_input',), '101000000\n',);
        /**
         State after the pass that sees the step.
         */
        const stepped = await runPass({ state: flat, inputs, now: 3 * INTERVAL_MS, },);
        expect(stepped.burstUntil,).toBeGreaterThan(3 * INTERVAL_MS,);
        expect(stepped.previousPassWatts,).toBe(50,);
      },
    },),
    it({
      name: 'a session watch that cannot read the host logs SESSION-WATCH-FAILED and the pass still caps, samples and holds its weight',
      fn: async function sessionWatchFailureDoesNotStopThePass() {
        /**
         Inputs for a healthy host whose memory the session watch cannot judge.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        // Without meminfo the watch cannot read the host's memory; nothing else in the pass depends on it.
        await rm(join(root, 'proc', 'meminfo',),);
        /**
         State after five passes.
         */
        const state = await runPasses({ inputs, passes: 5, start: FRESH, },);
        expect(state.iteration,).toBe(5,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${28 * PERIOD_USEC} ${PERIOD_USEC}`,);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'io.bfq.weight',), 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(l.messages.error.filter(function isSessionWatchFailure(line,): boolean {
          return line.includes('SESSION-WATCH-FAILED');
        },),).toHaveLength(5,);
        expect(await readdir(inputs.paths.sampleDir,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'recordThermal leaves the state unchanged when Tctl cannot be read or holds no number',
      fn: async function thermalUnavailable() {
        /**
         Inputs for a fixture host.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, } = fixture;
        /**
         Power sample with a clock that would compute a shortfall if a number were read.
         */
        const power = { reading: NO_READING, watts: Number.NaN, chiplet1Watts: Number.NaN, chiplet2Watts: Number.NaN, mhz: 4_000, };
        expect(await recordThermal({
          state: FRESH,
          power,
          cap: 28,
          detail: '',
          inputs: { ...inputs, sensors: { ...inputs.sensors, temperatureFile: ABSENT, }, },
        },),).toBe(FRESH,);
        expect(await recordThermal({ state: FRESH, power: { ...power, mhz: Number.NaN, }, cap: 28, detail: '', inputs, },),).toBe(FRESH,);
        await rm(inputs.sensors.temperatureFile,);
        expect(await recordThermal({ state: FRESH, power, cap: 28, detail: '', inputs, },),).toBe(FRESH,);
        expect(l.messages.error.some(function isReadFailure(line,): boolean {
          return line.includes('THERMAL-READ-FAILED',);
        },),).toBe(true,);
        await writeFile(inputs.sensors.temperatureFile, 'not-a-number\n',);
        expect(await recordThermal({ state: FRESH, power, cap: 28, detail: '', inputs, },),).toBe(FRESH,);
        expect(l.messages.warn.some(function isContentFailure(line,): boolean {
          return line.includes('THERMAL-CONTENT-INVALID',);
        },),).toBe(true,);
        await writeFile(inputs.sensors.temperatureFile, '',);
        expect(await recordThermal({ state: FRESH, power, cap: 28, detail: '', inputs, },),).toBe(FRESH,);
      },
    },),
    it({
      name: 'a later step that throws keeps alerts the same pass already logged and their streaks',
      fn: async function laterFailureKeepsAlerts() {
        /**
         Inputs whose CPU pressure limit is 0, so any pressure becomes bad.
         */
        await using fixture = await makeInputs({ env: { CPU_WATCH_LIMIT_CPU_SOME: '0', }, cpuPressure: 1, },);
        const { inputs, l, } = fixture;
        /**
         State with burst mode on, so every pass attempts to write a sample row.
         */
        const bursting: WatchState = { ...FRESH, burstUntil: 10 * INTERVAL_MS, };
        const first = await runPass({ state: bursting, inputs, now: INTERVAL_MS, },);
        const second = await runPass({ state: first, inputs, now: 2 * INTERVAL_MS, },);
        // Make the sample directory a regular file so the third pass's sample write fails after its alert is logged.
        await rm(inputs.paths.sampleDir, { recursive: true, force: true, },);
        await writeFile(inputs.paths.sampleDir, 'not a directory',);
        /**
         State after the failing pass, or the previous state when the pass threw as it did before the fix.
         */
        const failed = await (async function failingPass(): Promise<WatchState> {
          try {
            return await runPass({ state: second, inputs, now: 3 * INTERVAL_MS, },);
          } catch (error) {
            expect(error,).toBeInstanceOf(Error,);
            return second;
          }
        }());
        expect(failed.streaks['cpu-pressure-some-avg10'].alerting,).toBe(true,);
        expect(l.messages.warn.filter(function isAlert(line,): boolean {
          return line.includes('ALERT cpu-pressure-some-avg10',);
        },),).toHaveLength(1,);
        await rm(inputs.paths.sampleDir, { force: true, },);
        await runPass({ state: failed, inputs, now: 4 * INTERVAL_MS, },);
        expect(l.messages.warn.filter(function isAlertAgain(line,): boolean {
          return line.includes('ALERT cpu-pressure-some-avg10',);
        },),).toHaveLength(1,);
      },
    }),
    it({
      name: 'a failed pass advances the tick time so the next pass does not read the failure as scheduler lag',
      fn: async function failedPassIsNotLag() {
        /**
         Inputs for a healthy host.
         */
        await using fixture = await makeInputs({ env: {}, cpuPressure: 0, },);
        const { inputs, l, root, } = fixture;
        const first = await runPass({ state: FRESH, inputs, now: INTERVAL_MS, },);
        /**
         The CPU clock file, whose removal makes the pass fail in samplePower.
         */
        const cpuinfo = join(root, 'proc', 'cpuinfo',);
        const cpuinfoText = await readFile(cpuinfo, 'utf8',);
        await rm(cpuinfo,);
        const failed = await runPass({ state: first, inputs, now: 2 * INTERVAL_MS, },);
        expect(failed.previousTickAt,).toBe(2 * INTERVAL_MS,);
        expect(l.messages.error.some(function isPassError(line,): boolean {
          return line.includes('WATCHER-ERROR',);
        },),).toBe(true,);
        await writeFile(cpuinfo, cpuinfoText,);
        const next = await runPass({ state: failed, inputs, now: 3 * INTERVAL_MS, },);
        expect(next.streaks['scheduler-lag-ms'].bad,).toBe(0,);
        expect(l.messages.warn,).toEqual([],);
      },
    }),
    it({
      name: 'a pass that stalls beyond the interval raises scheduler lag',
      fn: async function lagAlert() {
        /**
         Inputs with the lag limit at 100 ms.
         */
        await using fixture = await makeInputs({ env: { CPU_WATCH_LIMIT_LAG: '100', }, cpuPressure: 0, },);
        const { inputs, l, } = fixture;
        /**
         State after the first pass.
         */
        const first = await runPass({ state: FRESH, inputs, now: INTERVAL_MS, },);
        /**
         State after three passes that each arrive 500 ms late.
         */
        const lateTicks = [1, 2, 3,].reduce(async function late(previous: Promise<WatchState>, pass,): Promise<WatchState> {
          return runPass({ state: await previous, inputs, now: INTERVAL_MS + (pass * (INTERVAL_MS + 500)), },);
        }, Promise.resolve(first,),);
        await lateTicks;
        expect(l.messages.warn[0],).toContain('ALERT scheduler-lag-ms=500.0',);
      },
    },),
  ],
},);
