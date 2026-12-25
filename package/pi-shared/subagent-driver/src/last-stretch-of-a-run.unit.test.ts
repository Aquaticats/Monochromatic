/**
 The driver's last stretch against the package's stand-in Pi: a run steered in time that reports, a call cut at the report
 reserve that reports, a cut call silent to the wall clock, and a quick run that notices nothing, with the short wall clock timing
 the steering and the cut.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  delimiter,
  join,
} from 'node:path';
import process from 'node:process';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  POLL_MILLISECONDS,
  SCRATCH_ROOT_VARIABLE,
  TURN_STRETCH_SHARE_DIVISOR,
  TURNS_THE_TURN_STRETCH_NEEDS,
  type RunSummary,
  turnStretchTurnsForCap,
} from '../dist/final/node/index.mjs';
import {
  CLOCK_NOTICE_THEN_TURN_SCENARIO,
  CUT_CALL_THEN_REPORTS_SCENARIO,
  CUT_CALL_THEN_SILENT_SCENARIO,
  HEARS_TURN_STRETCH_SCENARIO,
  LATE_CALL_AFTER_RESERVE_SCENARIO,
  REPORTS_AFTER_LAST_STRETCH_SCENARIO,
  REPORTS_AT_TURN_CAP_SCENARIO,
  SETTLES_IN_THE_TURN_STRETCH_SCENARIO,
  SILENT_AT_TURN_CAP_SCENARIO,
  TURN_NOTICE_THEN_CLOCK_SCENARIO,
} from './stand-in-pi-last-stretch-plays-fixture.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

const DRIVER = new URL('drive-pi-subagent.ts', import.meta.url,).pathname;
const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

const MILLISECONDS_PER_SECOND = 1_000;
const OFFERED_STATUS = 0;

type Finished = {
  readonly status: number;
  readonly summary: RunSummary;
  readonly feed: readonly Record<string, unknown>[];
  readonly sentCommands: readonly Record<string, unknown>[];
};

type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

async function makeFolder(): Promise<DisposableFolder> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-last-stretch-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The message text of one command the stand-in logged, or empty text for a command that carries no string message.

 @param command - one command as the stand-in logged it

 @returns the message text, or empty text
 */
function messageTextOf(command: Record<string, unknown>,): string {
  return ((typeof command.message) === 'string') ? command.message : '';
}

/**
 The exit status of a driver command, whose failure carries the status its process left.

 @param running - the running driver command

 @returns its exit status
 */
async function exitStatusOf(running: ReturnType<typeof execFileAsync>,): Promise<number> {
  try {
    await running;
    return OFFERED_STATUS;
  }
  catch (error) {
    /**
     What the operating system reported about the process's end.
     */
    const { code, } = error as { readonly code?: unknown };
    return ((typeof code) === 'number') ? code : 1;
  }
}

async function readLines(file: string,): Promise<readonly string[]> {
  try {
    return (await readFile(file, 'utf8',)).split('\n',).filter((line,) => line !== '');
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return [];
    }
    throw error;
  }
}

async function runDriver({
  scenario,
  wallSeconds,
  extraOptions,
  turnCap = 8,
}: {
  readonly scenario: string;
  readonly wallSeconds: number;
  readonly extraOptions: readonly string[];
  readonly turnCap?: number;
},): Promise<Finished> {
  await using folder = await makeFolder();
  const runFolder = join(folder.path, 'run',);
  const promptFile = join(folder.path, 'prompt.md',);
  const log = join(folder.path, 'commands.log',);
  const home = join(folder.path, 'home',);
  await mkdir(home,);
  await writeFile(promptFile, 'hello',);
  const launcher = join(folder.path, 'pi',);
  await writeFile(launcher, `#!/usr/bin/env bash\nexec '${process.execPath}' '${STAND_IN}' "$@"\n`,);
  await chmod(launcher, 0o700,);
  const pathWithStandIn = [folder.path, dirname(process.execPath,), '/usr/bin',].join(delimiter,);
  const running = execFileAsync(process.execPath, [
    DRIVER,
    `--run-folder=${runFolder}`,
    `--working-folder=${folder.path}`,
    `--prompt-file=${promptFile}`,
    '--provider=stand-in',
    '--model=stand-in-model',
    `--wall-seconds=${String(wallSeconds,)}`,
    '--idle-seconds=0',
    `--turn-cap=${String(turnCap,)}`,
    ...extraOptions,
  ], {
    env: {
      PATH: pathWithStandIn,
      HOME: home,
      XDG_DATA_HOME: join(folder.path, 'data',),
      XDG_CONFIG_HOME: join(folder.path, 'config',),
      DBUS_SESSION_BUS_ADDRESS: 'unix:path=/nonexistent',
      [SCRATCH_ROOT_VARIABLE]: folder.path,
      STAND_IN_PI_SCENARIO: scenario,
      STAND_IN_PI_INBOX_FILE: join(runFolder, 'inbox', 'before-settle.txt',),
      STAND_IN_PI_LOG: log,
      STAND_IN_PI_START_COUNT_FILE: join(folder.path, 'starts.count',),
    },
    encoding: 'utf8',
    timeout: (wallSeconds + 30) * MILLISECONDS_PER_SECOND,
    killSignal: 'SIGKILL',
  },);
  /**
   The status the driver left.
   */
  const status = await exitStatusOf(running,);
  const summary = JSON.parse(await readFile(join(runFolder, 'summary.json',), 'utf8',),) as RunSummary;
  const feed = (await readLines(join(runFolder, 'feed.jsonl',),)).map(function parse(line,) {
    return JSON.parse(line,) as Record<string, unknown>;
  },);
  const sentCommands = (await readLines(log,)).filter((line,) => line.startsWith('command ',))
    .map(function parse(line,) {
      return JSON.parse(line.slice('command '.length,),) as Record<string, unknown>;
    },);
  return {
    status,
    summary,
    feed,
    sentCommands,
  };
}

await describe({
  name: 'the last stretch of a run',
  children: [
    it({
      name: 'steers a run in its last stretch with the minutes left and what to do, and it reports in time',
      fn: async () => {
        const wallSeconds = 12;
        const lastStretchSeconds = 5;
        const reportReserveSeconds = 2;
        const expectedMinutes = Math.ceil((wallSeconds - lastStretchSeconds) / 60,);
        const run = await runDriver({
          scenario: REPORTS_AFTER_LAST_STRETCH_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(OFFERED_STATUS,);
        expect(typeof run.summary.lastStretch?.beganMilliseconds,).toBe('number',);
        expect(run.summary.lastStretch?.cutCalls,).toBeUndefined();
        expect(run.summary.reportAfterCallCut,).toBeUndefined();
        const steering = run.sentCommands.find((command,) => {
          if (command.type !== 'prompt') {
            return false;
          }
          const text = messageTextOf(command,);
          return text.includes(`${String(expectedMinutes,)} minute`)
            && text.includes('Commit')
            && text.includes('start nothing long')
            && text.includes('rented machine')
            && text.includes('report as your last message');
        },);
        expect(steering,).toBeDefined();
        expect(run.feed.some((entry,) => entry.kind === 'last_stretch',),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'call_cut',),).toBe(false,);
      },
    },),
    it({
      name: 'cuts the call a run is stuck in at the report reserve, asks for the report saying what was cut, and records the rescued report',
      fn: async () => {
        const wallSeconds = 12;
        const lastStretchSeconds = 5;
        const reportReserveSeconds = 2;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_REPORTS_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('the report written after the cut',);
        expect(run.summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.tool,).toBe('bash',);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.command,).toBe('cargo build --release',);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.openMilliseconds,).toBeGreaterThan(0,);
        expect(run.summary.reportAfterCallCut,).toBe(true,);
        expect(run.sentCommands.some((command,) => command.type === 'abort',),).toBe(true,);
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts.length,).toBeGreaterThanOrEqual(3,);
        const reportPrompt = messageTextOf(prompts.at(-1) ?? {},);
        expect(reportPrompt,).toContain('cut');
        expect(reportPrompt,).toContain('bash (cargo build --release)');
        expect(reportPrompt,).toContain('Write your report');
        expect(run.feed.some((entry,) => entry.kind === 'report_after_cut',),).toBe(true,);
      },
    },),
    it({
      name: 'cuts the call a run is stuck in and asks for the report, and a run silent to the end still ends on its wall clock',
      fn: async () => {
        const wallSeconds = 12;
        const lastStretchSeconds = 5;
        const reportReserveSeconds = 2;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_SILENT_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(run.summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(run.summary.reportAfterCallCut,).toBe(false,);
        expect(run.sentCommands.some((command,) => command.type === 'abort',),).toBe(true,);
        expect(run.sentCommands.some((command,) => (command.type === 'prompt') && messageTextOf(command,).includes('Write your report'),),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'report_after_cut',),).toBe(true,);
      },
    },),
    it({
      name: 'notices nothing on a quick run, and times the steering and the cut inside a short wall clock',
      fn: async () => {
        const quick = await runDriver({
          scenario: 'normal',
          wallSeconds: 60,
          extraOptions: [],
        },);
        expect(quick.summary.endReason,).toBe('idle',);
        expect(quick.summary.lastStretch,).toBeUndefined();
        expect(quick.summary.reportAfterCallCut,).toBeUndefined();
        expect(quick.summary.turnStretch,).toBeUndefined();
        expect(quick.summary.turnCapCutCalls,).toBeUndefined();
        expect(quick.summary.reportAfterTurnCap,).toBeUndefined();
        expect(quick.sentCommands.some((command,) => messageTextOf(command,).includes('turn cap')),).toBe(false,);
        const wallSeconds = 12;
        const lastStretchSeconds = 5;
        const reportReserveSeconds = 2;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_SILENT_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        const steered = run.feed.find((entry,) => entry.kind === 'last_stretch',);
        const cut = run.feed.find((entry,) => entry.kind === 'call_cut',);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(typeof steered?.t,).toBe('number',);
        expect(typeof cut?.t,).toBe('number',);
        expect(Number(steered?.t),).toBeGreaterThanOrEqual(
          ((wallSeconds - lastStretchSeconds) * MILLISECONDS_PER_SECOND) - POLL_MILLISECONDS,
        );
        expect(Number(steered?.t),).toBeLessThan(Number(cut?.t),);
        expect(Number(cut?.t),).toBeGreaterThanOrEqual(
          ((wallSeconds - reportReserveSeconds) * MILLISECONDS_PER_SECOND) - POLL_MILLISECONDS,
        );
        expect(Number(cut?.t),).toBeLessThan(wallSeconds * MILLISECONDS_PER_SECOND,);
      },
    },),
    it({
      name: 'steers a run when a quarter of its turn cap is left, names the turns left, and it reports in time',
      fn: async () => {
        const turnCap = 8;
        const turnsBeforeTheTurnStretch = 6;
        const expectedTurnsLeft = turnCap - turnsBeforeTheTurnStretch;
        const run = await runDriver({
          scenario: HEARS_TURN_STRETCH_SCENARIO,
          wallSeconds: 60,
          extraOptions: [],
          turnCap,
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(OFFERED_STATUS,);
        expect(run.summary.turnStretch?.turnsLeft,).toBe(expectedTurnsLeft,);
        expect(typeof run.summary.turnStretch?.beganMilliseconds,).toBe('number',);
        expect(run.summary.turnCapCutCalls,).toBeUndefined();
        expect(run.summary.reportAfterTurnCap,).toBeUndefined();
        const steering = run.sentCommands.find((command,) => {
          if (command.type !== 'prompt') {
            return false;
          }
          const text = messageTextOf(command,);
          return text.includes(`${String(expectedTurnsLeft,)} turns are left before this run's turn cap`)
            && text.includes('Commit')
            && text.includes('start nothing long')
            && text.includes('rented machine')
            && text.includes('report as your last message');
        },);
        expect(steering,).toBeDefined();
        expect(run.feed.some((entry,) => entry.kind === 'turn_stretch',),).toBe(true,);
      },
    },),
    it({
      name: 'sends no notice to a run that has settled, so its report stays its last message',
      fn: async () => {
        const run = await runDriver({
          scenario: SETTLES_IN_THE_TURN_STRETCH_SCENARIO,
          wallSeconds: 60,
          extraOptions: [],
          turnCap: 8,
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.turnStretch,).toBeUndefined();
        expect(run.summary.lastAssistantText,).toBe('the report of a run that needs no notice',);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',),).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves the stretch too small for a notice at the largest cap where its answer would be the last turn',
      fn: async () => {
        /**
         The largest cap whose last stretch holds too few turns for the notice and its answer.
         */
        const turnCap = TURN_STRETCH_SHARE_DIVISOR * (TURNS_THE_TURN_STRETCH_NEEDS - 1);
        expect(turnStretchTurnsForCap({ turnCap, },),).toBeLessThan(TURNS_THE_TURN_STRETCH_NEEDS,);
        expect(turnStretchTurnsForCap({ turnCap: turnCap + 1, },),).toBe(TURNS_THE_TURN_STRETCH_NEEDS,);
      },
    },),
    it({
      name: 'cuts an open call at the turn cap, asks for the report, and ends turn-cap with the report in the summary',
      fn: async () => {
        const run = await runDriver({
          scenario: REPORTS_AT_TURN_CAP_SCENARIO,
          wallSeconds: 60,
          extraOptions: [],
          turnCap: 4,
        },);
        expect(run.summary.endReason,).toBe('turn-cap',);
        expect(run.summary.lastAssistantText,).toBe('the report written at the turn cap',);
        expect(run.summary.turnCapCutCalls,).toHaveLength(1,);
        expect(run.summary.turnCapCutCalls?.[0]?.tool,).toBe('bash',);
        expect(run.summary.turnCapCutCalls?.[0]?.command,).toBe('cargo build --release',);
        expect(run.summary.reportAfterTurnCap,).toBe(true,);
        expect(run.sentCommands.some((command,) => command.type === 'abort',),).toBe(true,);
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        const reportPrompt = messageTextOf(prompts.at(-1) ?? {},);
        expect(reportPrompt,).toContain('turn cap');
        expect(reportPrompt,).toContain('bash (cargo build --release)');
        expect(reportPrompt,).toContain('Write your report');
        expect(run.feed.some((entry,) => entry.kind === 'report_at_turn_cap',),).toBe(true,);
      },
    },),
    it({
      name: 'asks for the report at the turn cap and ends turn-cap when the run stays silent',
      fn: async () => {
        const run = await runDriver({
          scenario: SILENT_AT_TURN_CAP_SCENARIO,
          // The silent run is waited for until this clock, so the case takes as long. Three seconds were too few on a busy machine.
          wallSeconds: 15,
          extraOptions: [],
          turnCap: 4,
        },);
        expect(run.summary.endReason,).toBe('turn-cap',);
        expect(run.summary.turnCapCutCalls,).toEqual([],);
        expect(run.summary.reportAfterTurnCap,).toBe(false,);
        expect(run.sentCommands.some((command,) => (command.type === 'prompt') && messageTextOf(command,).includes('Write your report'),),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'report_at_turn_cap',),).toBe(true,);
      },
    },),
    it({
      name: 'does not steer a run far below its cap, and each of the clock and cap messages names what ends first',
      fn: async () => {
        const downward = await runDriver({
          scenario: 'normal',
          wallSeconds: 60,
          extraOptions: [],
          turnCap: 8,
        },);
        expect(downward.summary.endReason,).toBe('idle',);
        expect(downward.summary.turnStretch,).toBeUndefined();
        expect(downward.feed.some((entry,) => entry.kind === 'turn_stretch',),).toBe(false,);
        const turnFirst = await runDriver({
          scenario: TURN_NOTICE_THEN_CLOCK_SCENARIO,
          wallSeconds: 12,
          extraOptions: ['--last-stretch-seconds=5', '--report-reserve-seconds=2',],
          turnCap: 8,
        },);
        expect(turnFirst.summary.endReason,).toBe('idle',);
        expect(turnFirst.summary.turnStretch?.turnsLeft,).toBe(2,);
        expect(typeof turnFirst.summary.lastStretch?.beganMilliseconds,).toBe('number',);
        const bothNotices = turnFirst.sentCommands.filter((command,) => command.type === 'prompt',)
          .map(messageTextOf,)
          .filter((text,) => text.includes('whichever of its wall clock and its turn cap is reached first'),);
        expect(bothNotices,).toHaveLength(2,);
        expect(bothNotices.some((text,) => text.includes('turns are left before this run\'s turn cap')),).toBe(true,);
        expect(bothNotices.some((text,) => text.includes('left of this run\'s wall clock')),).toBe(true,);
        const clockFirst = await runDriver({
          scenario: CLOCK_NOTICE_THEN_TURN_SCENARIO,
          wallSeconds: 12,
          extraOptions: ['--last-stretch-seconds=5', '--report-reserve-seconds=2',],
          turnCap: 8,
        },);
        expect(clockFirst.summary.endReason,).toBe('idle',);
        expect(clockFirst.summary.turnStretch?.turnsLeft,).toBe(2,);
        expect(typeof clockFirst.summary.lastStretch?.beganMilliseconds,).toBe('number',);
        const bothInOrder = clockFirst.sentCommands.filter((command,) => command.type === 'prompt',)
          .map(messageTextOf,)
          .filter((text,) => text.includes('whichever of its wall clock and its turn cap is reached first'),);
        expect(bothInOrder,).toHaveLength(2,);
      },
    },),
    it({
      name: 'cuts a call started after the reserve and asks for the report',
      fn: async () => {
        const run = await runDriver({
          scenario: LATE_CALL_AFTER_RESERVE_SCENARIO,
          wallSeconds: 12,
          extraOptions: ['--last-stretch-seconds=5', '--report-reserve-seconds=2',],
          turnCap: 8,
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('the report after the late call was cut',);
        expect(run.summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.command,).toBe('cargo build --release',);
        expect(run.summary.reportAfterCallCut,).toBe(true,);
        expect(run.sentCommands.some((command,) => command.type === 'abort',),).toBe(true,);
      },
    },),
  ],
},);
