import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  DEFAULT_BOOST_OFF_MHZ,
  DEFAULT_BURST_STEP_WATTS,
  DEFAULT_THERMAL_TARGET_CELSIUS,
  limitFromEnv,
  resolveLimits,
  resolvePaths,
  resolveThermalTuning,
} from '../dist/final/node/index.mjs';

/**
 Fixture home folder the path controls resolve locations under.
 */
const FIXTURE_HOME = join(scratchRoot(), 'claude-cpu-cap-paths-home',);

await describe({
  name: 'paths',
  children: [
    describe({
      name: limitFromEnv.name,
      children: [
        it({
          name: 'returns the override as a number or the fallback when unset',
          fn: async function overrides() {
            expect(limitFromEnv({ env: { CPU_WATCH_LIMIT_LAG: '100', }, name: 'LAG', fallback: 250, },),).toBe(100,);
            expect(limitFromEnv({ env: { CPU_WATCH_LIMIT_LAG: '0', }, name: 'LAG', fallback: 250, },),).toBe(0,);
            expect(limitFromEnv({ env: {}, name: 'LAG', fallback: 250, },),).toBe(250,);
          },
        },),
        it({
          name: 'rejects an empty or non-numeric override, naming the variable and its value',
          fn: async function rejectsInvalid() {
            for (const [raw, named,] of [['25O', '25O',], ['', '',], ['   ', '   ',], ['Infinity', 'Infinity',],] as const) {
              let caught: unknown;
              try {
                limitFromEnv({ env: { CPU_WATCH_LIMIT_LAG: raw, }, name: 'LAG', fallback: 250, },);
              } catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(Error,);
              const { message, } = caught as Error;
              expect(message,).toContain('CPU_WATCH_LIMIT_LAG',);
              expect(message,).toContain(JSON.stringify(named,),);
            }
          },
        },),
      ],
    },),
    describe({
      name: resolveLimits.name,
      children: [
        it({
          name: 'defaults to the documented limits and honours each override name',
          fn: async function limits() {
            expect(resolveLimits({},),).toEqual({
              'cpu-pressure-some-avg10': 40,
              'memory-pressure-some-avg10': 10,
              'cpu-thermal-throttle-mhz': 300,
              'scheduler-lag-ms': 250,
            },);
            expect(resolveLimits({
              CPU_WATCH_LIMIT_CPU_SOME: '0',
              CPU_WATCH_LIMIT_MEMORY_SOME: '1',
              CPU_WATCH_LIMIT_THROTTLE_MHZ: '2',
              CPU_WATCH_LIMIT_LAG: '3',
            },),).toEqual({
              'cpu-pressure-some-avg10': 0,
              'memory-pressure-some-avg10': 1,
              'cpu-thermal-throttle-mhz': 2,
              'scheduler-lag-ms': 3,
            },);
          },
        },),
      ],
    },),
    describe({
      name: resolveThermalTuning.name,
      children: [
        it({
          name: 'defaults to 95 degrees, 4490 MHz and 25 W and honours overrides',
          fn: async function tuning() {
            expect(resolveThermalTuning({},),).toEqual({ thermalTargetCelsius: DEFAULT_THERMAL_TARGET_CELSIUS, boostOffMhz: DEFAULT_BOOST_OFF_MHZ, burstStepWatts: DEFAULT_BURST_STEP_WATTS, },);
            expect(resolveThermalTuning({
              CPU_WATCH_LIMIT_TEMP: '90',
              CPU_WATCH_LIMIT_BOOST_OFF_MHZ: '4000',
              CPU_WATCH_LIMIT_BURST_STEP_W: '10',
            },),).toEqual({ thermalTargetCelsius: 90, boostOffMhz: 4_000, burstStepWatts: 10, },);
          },
        },),
      ],
    },),
    describe({
      name: resolvePaths.name,
      children: [
        it({
          name: 'derives the documented locations from the home directory and user id',
          fn: async function defaultPaths() {
            expect(resolvePaths({ env: {}, uid: 1_234, home: FIXTURE_HOME, },),).toEqual({
              capFile: `${FIXTURE_HOME}/.config/claude-cpu-cap/threads`,
              cgroupFile: '/sys/fs/cgroup/user.slice/user-1234.slice/user@1234.service/app.slice/claude-code-bash/cpu.max',
              ioWeightFile: '/sys/fs/cgroup/user.slice/user-1234.slice/user@1234.service/app.slice/claude-code-bash/io.weight',
              ioBfqWeightFile:
                '/sys/fs/cgroup/user.slice/user-1234.slice/user@1234.service/app.slice/claude-code-bash/io.bfq.weight',
              hwmonRoot: '/sys/class/hwmon',
              procRoot: '/proc',
              sampleDir: `${FIXTURE_HOME}/.local/share/claude-cpu-cap/samples`,
              hookClaimsDir: `${FIXTURE_HOME}/.local/state/monochromatic/hook-run-claims`,
            },);
          },
        },),
        it({
          name: 'places the claims folder under the runtime folder when it is named',
          fn: async function runtimeClaims() {
            /**
             Resolved paths with a named runtime folder.
             */
            const resolved = resolvePaths({
              env: { XDG_RUNTIME_DIR: '/run/user/1234', },
              uid: 1_234,
              home: FIXTURE_HOME,
            },);
            expect(resolved.hookClaimsDir,).toBe('/run/user/1234/monochromatic/hook-run-claims',);
          },
        },),
        it({
          name: 'falls back to the home claims folder when the runtime folder is empty',
          fn: async function emptyRuntimeClaims() {
            /**
             Resolved paths with the runtime folder set to the empty string.
             */
            const resolved = resolvePaths({
              env: { XDG_RUNTIME_DIR: '', },
              uid: 1_234,
              home: FIXTURE_HOME,
            },);
            expect(resolved.hookClaimsDir,).toBe(`${FIXTURE_HOME}/.local/state/monochromatic/hook-run-claims`,);
          },
        },),
        it({
          name: 'lets every CPU_WATCH_* variable override its location',
          fn: async function overriddenPaths() {
            expect(resolvePaths({
              env: {
                CPU_WATCH_CAP_FILE: '/a',
                CPU_WATCH_CGROUP_FILE: '/b',
                CPU_WATCH_IO_WEIGHT_FILE: '/f',
                CPU_WATCH_IO_BFQ_WEIGHT_FILE: '/g',
                CPU_WATCH_HWMON_ROOT: '/c',
                CPU_WATCH_PROC_ROOT: '/d',
                CPU_WATCH_SAMPLE_DIR: '/e',
                CPU_WATCH_HOOK_CLAIMS_DIR: '/h',
              },
              uid: 1,
              home: FIXTURE_HOME,
            },),).toEqual({
              capFile: '/a',
              cgroupFile: '/b',
              ioWeightFile: '/f',
              ioBfqWeightFile: '/g',
              hwmonRoot: '/c',
              procRoot: '/d',
              sampleDir: '/e',
              hookClaimsDir: '/h',
            },);
          },
        },),
      ],
    },),
  ],
},);
