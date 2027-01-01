/**
 What the driver accepts on its command line.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DriverOptionsError,
  LAST_STRETCH_CEILING_SECONDS,
  MODEL_ERROR_RETRY_BASE_SECONDS,
  MODEL_ERROR_RETRY_CAP,
  parseDriverOptions,
  REPORT_RESERVE_CEILING_SECONDS,
  START_PAUSE_MILLISECONDS,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
} from '../dist/final/node/index.mjs';

const REQUIRED = [
  '--run-folder=/run',
  '--working-folder=/work',
  '--prompt-file=/prompt',
  '--provider=p',
  '--model=m',
  '--wall-seconds=60',
  '--turn-cap=80',
] as const;

const COMPLETE = [...REQUIRED, '--idle-seconds=1.5',] as const;

/**
 Milliseconds in a second, so a limit the options state in seconds is derived from the value the driver ships.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one minute, for the wall clocks the default controls name.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The share divisor of the wall clock the last stretch's default uses: one fifth, the owner's suggestion of 2026-12-25.
 */
const LAST_STRETCH_WALL_SHARE = 5;

/**
 The share divisor of the wall clock the report reserve's default uses: one fifteenth, a third of the stretch's share.
 */
const REPORT_RESERVE_WALL_SHARE = LAST_STRETCH_WALL_SHARE * 3;

/**
 The shorter measured wall clocks the default controls cover, in minutes.
 */
const CONTROL_WALL_MINUTES = [10, 30, 60,] as const;

/**
 The longer wall clock the default controls cover, whose stretch and reserve both reach their ceilings: four hours.
 */
const SEVERAL_HOURS = 4;

/**
 Reads the error a command line gives.

 @param commandLine - arguments

 @returns the error's message
 */
function errorOf(commandLine: readonly string[],): string {
  try {
    parseDriverOptions(commandLine,);
  }
  catch (error) {
    expect(error,).toBeInstanceOf(DriverOptionsError,);
    return (error as DriverOptionsError).message;
  }
  throw new Error('the command line was accepted',);
}

await describe({
  name: parseDriverOptions.name,
  children: [
    it({
      name: 'reads a complete command line, with no session and no extra words by default',
      fn: async () => {
        expect(parseDriverOptions(COMPLETE,),).toEqual({
          runFolder: '/run',
          workingFolder: '/work',
          promptFile: '/prompt',
          provider: 'p',
          model: 'm',
          piArguments: [],
          wallSeconds: 60,
          idleSeconds: 1.5,
          lastStretchSeconds: 60 / LAST_STRETCH_WALL_SHARE,
          reportReserveSeconds: 60 / REPORT_RESERVE_WALL_SHARE,
          turnCap: 80,
          retryCap: MODEL_ERROR_RETRY_CAP,
          retryBaseSeconds: MODEL_ERROR_RETRY_BASE_SECONDS,
          startPauseSeconds: START_PAUSE_MILLISECONDS / MILLISECONDS_PER_SECOND,
        },);
      },
    },),
    it({
      name: 'keeps a session path with spaces and each extra word whole, in order',
      fn: async () => {
        const options = parseDriverOptions([...COMPLETE, '--session=/a b/c.jsonl', '--pi-argument=--x', '--pi-argument=y z',],);
        expect(options.session,).toBe('/a b/c.jsonl',);
        expect(options.piArguments,).toEqual(['--x', 'y z',],);
      },
    },),
    it({
      name: 'requires the wall clock and turn cap, so a run is always bounded',
      fn: async () => {
        for (const name of ['wall-seconds', 'turn-cap',]) {
          expect(
            errorOf(COMPLETE.filter((option,) => !option.startsWith(`--${name}`,)),),
          ).toContain(`--${name} is required`,);
        }
      },
    },),
    it({
      name: 'refuses a limit that is not a number above zero',
      fn: async () => {
        for (const name of ['wall-seconds', 'turn-cap',]) {
          for (const value of ['0', '-1', 'soon', 'Infinity',]) {
            expect(
              errorOf([...COMPLETE.filter((option,) => !option.startsWith(`--${name}`,)), `--${name}=${value}`,],),
            ).toContain('must be a number above zero',);
          }
        }
      },
    },),
    it({
      name: 'refuses a duration whose milliseconds or deadline would not be finite',
      fn: async () => {
        for (const name of ['wall-seconds', 'idle-seconds',]) {
          for (const value of ['1e308', '1e307',]) {
            expect(
              errorOf([...COMPLETE.filter((option,) => !option.startsWith(`--${name}`,)), `--${name}=${value}`,],),
            ).toContain('must be a number of seconds whose milliseconds stay finite',);
          }
        }
      },
    },),
    it({
      name: 'defaults the idle window to zero when no option is given',
      fn: async () => {
        expect(parseDriverOptions(REQUIRED,).idleSeconds,).toBe(0,);
      },
    },),
    it({
      name: 'accepts an explicit zero idle window',
      fn: async () => {
        expect(parseDriverOptions([...REQUIRED, '--idle-seconds=0',],).idleSeconds,).toBe(0,);
      },
    },),
    it({
      name: 'tells the user a negative idle window is outside the allowed range',
      fn: async () => {
        expect(errorOf([...REQUIRED, '--idle-seconds=-1',],),).toContain('--idle-seconds must be zero or more',);
      },
    },),
    it({
      name: 'tells the user an idle window that is not a number is invalid',
      fn: async () => {
        expect(errorOf([...REQUIRED, '--idle-seconds=soon',],),)
          .toContain('--idle-seconds must be a number of seconds; it was "soon".',);
      },
    },),
    it({
      name: 'tells the user an infinite idle window would have infinite milliseconds',
      fn: async () => {
        expect(errorOf([...REQUIRED, '--idle-seconds=Infinity',],),)
          .toContain('--idle-seconds must be a number of seconds whose milliseconds stay finite',);
      },
    },),
    it({
      name: 'reads the bound on retries and the first delay',
      fn: async () => {
        const options = parseDriverOptions([...COMPLETE, '--retry-cap=1', '--retry-base-seconds=0.25',],);
        expect(options.retryCap,).toBe(1,);
        expect(options.retryBaseSeconds,).toBe(0.25,);
        // Zero retries is the run this driver made before it retried anything, so a coordinator may ask for it.
        expect(parseDriverOptions([...COMPLETE, '--retry-cap=0',],).retryCap,).toBe(0,);
      },
    },),
    it({
      name: 'reads the pause before another start, and refuses one that is no number above zero',
      fn: async () => {
        expect(parseDriverOptions([...COMPLETE, '--start-pause-seconds=0.25',],).startPauseSeconds,).toBe(0.25,);
        for (const value of ['0', '-1', 'soon', 'Infinity',]) {
          expect(errorOf([...COMPLETE, `--start-pause-seconds=${value}`,],),).toContain('must be a number above zero',);
        }
      },
    },),
    it({
      name: 'reads the last-stretch and report-reserve lengths, defaults each to a share of the wall clock under its measured ceiling, and refuses a reserve not below the stretch it follows',
      fn: async () => {
        const options = parseDriverOptions([...COMPLETE, '--last-stretch-seconds=90', '--report-reserve-seconds=30',],);
        expect(options.lastStretchSeconds,).toBe(90,);
        expect(options.reportReserveSeconds,).toBe(30,);
        for (const minutes of CONTROL_WALL_MINUTES) {
          const wallSeconds = minutes * SECONDS_PER_MINUTE;
          const parsed = parseDriverOptions([
            ...REQUIRED.filter((option,) => !option.startsWith('--wall-seconds',)),
            `--wall-seconds=${String(wallSeconds,)}`,
          ],);
          const expectedStretch = Math.min(wallSeconds / LAST_STRETCH_WALL_SHARE, LAST_STRETCH_CEILING_SECONDS,);
          const expectedReserve = Math.min(wallSeconds / REPORT_RESERVE_WALL_SHARE, REPORT_RESERVE_CEILING_SECONDS,);
          expect(parsed.lastStretchSeconds,).toBe(wallSeconds / LAST_STRETCH_WALL_SHARE,);
          expect(parsed.reportReserveSeconds,).toBe(wallSeconds / REPORT_RESERVE_WALL_SHARE,);
          expect(parsed.lastStretchSeconds,).toBe(expectedStretch,);
          expect(parsed.reportReserveSeconds,).toBe(expectedReserve,);
          expect(Number(parsed.lastStretchSeconds),).toBeGreaterThan(Number(parsed.reportReserveSeconds),);
        }
        // The longer run reaches both measured ceilings: 901 s for the stretch and 300 s for the reserve.
        const longWallSeconds = SEVERAL_HOURS * SECONDS_PER_MINUTE * SECONDS_PER_MINUTE;
        const long = parseDriverOptions([
          ...REQUIRED.filter((option,) => !option.startsWith('--wall-seconds',)),
          `--wall-seconds=${String(longWallSeconds,)}`,
          TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
        ],);
        expect(long.lastStretchSeconds,).toBe(LAST_STRETCH_CEILING_SECONDS,);
        expect(long.reportReserveSeconds,).toBe(REPORT_RESERVE_CEILING_SECONDS,);
        for (const value of ['0', '-1', 'soon', 'Infinity',]) {
          expect(errorOf([...COMPLETE, `--last-stretch-seconds=${value}`,],),).toContain('must be a number above zero',);
          expect(errorOf([...COMPLETE, `--report-reserve-seconds=${value}`,],),).toContain('must be a number above zero',);
        }
        for (const [stretch, reserve,] of [['30', '30',], ['30', '45',],] as const) {
          expect(
            errorOf([...COMPLETE, `--last-stretch-seconds=${stretch}`, `--report-reserve-seconds=${reserve}`,],),
          ).toContain('--last-stretch-seconds must be above --report-reserve-seconds',);
        }
      },
    },),
    it({
      name: 'refuses a retry bound that is no whole number of attempts and a delay that is no number above zero',
      fn: async () => {
        for (const value of ['-1', '1.5', 'soon', 'Infinity',]) {
          expect(errorOf([...COMPLETE, `--retry-cap=${value}`,],),).toContain('must be a whole number of attempts',);
        }
        for (const value of ['0', '-1', 'soon', 'Infinity',]) {
          expect(errorOf([...COMPLETE, `--retry-base-seconds=${value}`,],),).toContain('must be a number above zero',);
        }
      },
    },),
    it({
      name: 'reads the scratch folder a launcher made, and carries none when no launcher named one',
      fn: async () => {
        expect(parseDriverOptions([...COMPLETE, '--scratch-folder=/fixture/homedir/temp/agent/a-scratch',],).scratchFolder,)
          .toBe('/fixture/homedir/temp/agent/a-scratch',);
        // A driver started by hand is handed none, and its brief names the folder it writes in as every brief did before.
        expect(parseDriverOptions(COMPLETE,).scratchFolder,).toBeUndefined();
      },
    },),
    it({
      name: 'refuses a scratch folder that is not an absolute path, because the run writes there whatever folder it starts in',
      fn: async () => {
        expect(errorOf([...COMPLETE, '--scratch-folder=temp/agent/a-scratch',],),).toContain('--scratch-folder must be an absolute path',);
        expect(errorOf([...COMPLETE, '--scratch-folder=',],),).toContain('--scratch-folder is required',);
      },
    },),
    it({
      name: 'refuses an empty required value',
      fn: async () => {
        expect(errorOf([...COMPLETE.filter((option,) => !option.startsWith('--model',)), '--model=',],),).toContain('--model is required',);
      },
    },),
    it({
      name: 'refuses an unknown option and a stray word, showing the usage',
      fn: async () => {
        expect(errorOf([...COMPLETE, '--nope=1',],),).toContain('Usage:',);
        expect(errorOf([...COMPLETE, 'stray',],),).toContain('Usage:',);
      },
    },),
  ],
},);
