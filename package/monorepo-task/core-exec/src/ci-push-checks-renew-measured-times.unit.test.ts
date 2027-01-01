/**
 Controls for the one measured-time line, its warning, the renewal of the measured-time lists from job logs as text,
 and the daily update step that commits the renewed lists.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  farLongerThanListedWarning,
  measurementsByListOf,
  measurementsOfLog,
  MEASURED_TIME_LISTS,
  MEASURED_TIME_WARNING,
  renewMeasuredTimes,
  renewedMeasuredTimeFiles,
  renewMeasuredTimesForUpdate,
  RENEW_MEASURED_TIMES_COMMIT_SUBJECT,
  reportMeasuredTime,
  type CheckEffects,
  type DailyUpdateEffects,
  type MeasuredTimesGhRunner,
} from '../dist/final/node/testing.mjs';

/**
 A recorded job log, as GitHub's job-log API writes the lines the producers print: the lines are built the way
 `ci-push-checks-measured-time.ts` builds the measured-time line and `root-unit-test-discovery.ts` builds the passed file
 line, with GitHub's timestamp in front. The captured shape of the timestamp and group prefix is
 `ci-push-checks-package-test-parts.unit.test.ts` from run 51901013856.
 */
const RECORDED_LOG = [
  '2026-12-26T05:17:49.3630679Z measured-time package-tests package/a/core 120000',
  '2026-12-26T05:17:49.3630679Z measured-time package-tests package/same/core 120000',
  '2026-12-26T05:17:49.3630679Z measured-time package-test-files package/mvm/cli/src/a.unit.test.ts 12000',
  '2026-12-26T05:17:49.3630679Z unit test file passed: package/legacy/cli/src/a.unit.test.ts after 7 s',
  '2026-12-26T05:17:49.3630679Z unit test file passed: src/relative.unit.test.ts after 99 s',
  '2026-12-26T05:17:49.3630679Z unit test file failed: package/mvm/cli/src/b.unit.test.ts after 20 s',
  '2026-12-26T05:17:49.3630679Z measured-time rust-tests package/b/core-rust 98765',
  '2026-12-26T05:17:49.3630679Z measured-time rust-lint package/b/core-rust 5000',
  '2026-12-26T05:17:49.3630679Z measured-time closure-packages package/b/core-rust 30000',
  '2026-12-26T05:17:49.3630679Z measured-time unknown-list package/c/core 1',
  'measured-time package-tests package/bad 12x',
  'measured-time package-tests 12',
].join('\n',);

/**
 The five list files a renewal test supplies.
 */
const LIST_PATHS = {
  packageTests: 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json',
  packageTestFiles: 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json',
  rustTests: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.json',
  rustLint: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.json',
  closurePackages: 'package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.data.json',
} as const;

/**
 The name of the one job whose log prints measured times in the fake run.
 */
const MEASURED_JOB_NAME = 'TypeScript package type checks and tests (1/1)';

/**
 The name of a job whose log prints no measured time.
 */
const OTHER_JOB_NAME = 'quick checks';

/**
 One job of a fake run.
 */
type FakeJob = {
  readonly conclusion?: string;
  readonly runner_name?: string;
  readonly id: number;
  readonly name: string;
};

/**
 One fake `gh` answer.
 */
type FakeAnswer = {
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 A fake `gh` that answers the run list, each run's jobs and each job's log.

 @param runsAnswer - the JSON text the run-list request answers
 @param jobAnswers - each run's jobs answer
 @param logAnswers - each job's log answer
 @returns the runner and the requests it received
 */
function ghOf({
  runsAnswer,
  jobAnswers,
  logAnswers,
}: {
  readonly runsAnswer: string;
  readonly jobAnswers: ReadonlyMap<number, string>;
  readonly logAnswers: ReadonlyMap<number, FakeAnswer>;
},): { readonly runGh: MeasuredTimesGhRunner; readonly requests: (readonly string[])[]; } {
  /**
   The requests the fake `gh` received.
   */
  const requests: (readonly string[])[] = [];
  return {
    requests,
    runGh: async function answer(request,) {
      requests.push(request.args,);
      /**
       The API path this request names.
       */
      const path = request.args.find(function isPath(arg: string,): boolean {
        return arg.startsWith('repos/',);
      },) ?? '';
      /**
       The run identifier a jobs request names.
       */
      const jobRunId = path.split('/runs/',)[1]?.split('/jobs',)[0];
      if (jobRunId !== undefined) {
        /**
         The jobs answer of that run.
         */
        const jobs = jobAnswers.get(Number(jobRunId,),);
        if (jobs === undefined) return { exitCode: 1, stdout: '', stderr: 'no such jobs answer', };
        return { exitCode: 0, stdout: jobs, stderr: '', };
      }
      /**
       The job identifier a log request names.
       */
      const jobId = path.split('/jobs/',)[1]?.split('/logs',)[0];
      if (jobId !== undefined) {
        /**
         The log answer of that job.
         */
        const log = logAnswers.get(Number(jobId,),);
        if (log === undefined) return { exitCode: 1, stdout: '', stderr: 'no such job log', };
        return log;
      }
      return { exitCode: 0, stdout: runsAnswer, stderr: '', };
    },
  };
}

/**
 The jobs answer of a run with one measured-time job, one job that prints no measured time, one that was skipped, which
 has no log, and one that ran on a Namespace machine, whose times are not a GitHub machine's.

 @param runId - the run's number, which names the measured-time job

 @returns the JSON text
 */
function jobsAnswerOf({ runId, }: { readonly runId: number; },): string {
  /**
   The jobs of the run.
   */
  const jobs: readonly FakeJob[] = [
    { id: (runId * 10) + 1, name: MEASURED_JOB_NAME, },
    { id: (runId * 10) + 2, name: OTHER_JOB_NAME, },
    { id: (runId * 10) + 3, name: MEASURED_JOB_NAME, conclusion: 'skipped', },
    { id: (runId * 10) + 4, name: MEASURED_JOB_NAME, conclusion: 'success', runner_name: 'nsc-runner-1', },
  ];
  return JSON.stringify({ jobs, },);
}

/**
 The five current list texts a renewal test starts from.
 */
const CURRENT_TEXTS = new Map<string, string>([
  [LIST_PATHS.packageTests, '{"package/gone/core": 5000, "package/moved/core": 100000, "package/same/core": 100000, "package/stable/core": 1000}'],
  [LIST_PATHS.packageTestFiles, '{"package/mvm/cli": {"src/a.unit.test.ts": 5000, "src/gone.unit.test.ts": 9000}}'],
  [LIST_PATHS.rustTests, '{"package/b/core-rust": 50000}'],
  [LIST_PATHS.rustLint, '{"package/b/core-rust": 4000}'],
  [LIST_PATHS.closurePackages, '{"package/b/core-rust": 25000}'],
],);

await describe({
  name: '',
  children: [
    describe({
      name: farLongerThanListedWarning.name,
      children: [
        it({
          name: 'warns only past twice the listed time and five minutes beyond it, and names both times',
          fn: async () => {
            expect(farLongerThanListedWarning({ item: 'package/a/core', listedMilliseconds: 0, measuredMilliseconds: 900_000, },),).toBe('',);
            expect(farLongerThanListedWarning({ item: 'package/a/core', listedMilliseconds: 84_000, measuredMilliseconds: 168_000, },),).toBe('',);
            expect(farLongerThanListedWarning({ item: 'package/a/core', listedMilliseconds: 84_000, measuredMilliseconds: 383_000, },),).toBe('',);
            /**
             The warning for the incident's numbers.
             */
            const warning = farLongerThanListedWarning({ item: 'package/music-player/desktop-app', listedMilliseconds: 84_000, measuredMilliseconds: 830_000, },);
            expect(warning,).toContain('::warning::package/music-player/desktop-app: listed 84.0 s, measured 830.0 s',);
            expect(MEASURED_TIME_WARNING.ratio,).toBe(2,);
            expect(MEASURED_TIME_WARNING.excessMilliseconds,).toBe(300_000,);
          },
        },),
      ],
    },),
    describe({
      name: reportMeasuredTime.name,
      children: [
        it({
          name: 'prints one measured-time line only for a passed item, and warns on a long one whether it passed or not',
          fn: async () => {
            /**
             The ordinary output lines.
             */
            const printed: string[] = [];
            /**
             The warning lines.
             */
            const errors: string[] = [];
            /**
             The console writer before this test.
             */
            const originalLog = console.log;
            /**
             The console error writer before this test.
             */
            const originalError = console.error;
            console.log = function take(line: string,) {
              printed.push(line,);
            };
            console.error = function take(line: string,) {
              errors.push(line,);
            };
            /**
             Restores both console writers when its block ends.
             */
            const restoreConsole = {
              [Symbol.dispose]: function restore(): void {
                console.log = originalLog;
                console.error = originalError;
              },
            };
            {
              using restore = restoreConsole;
              reportMeasuredTime({ list: MEASURED_TIME_LISTS.rustTests, item: 'package/a/core-rust', milliseconds: 120_000, listedMilliseconds: 100_000, passed: true, },);
              expect(printed,).toStrictEqual(['measured-time rust-tests package/a/core-rust 120000',],);
              expect(errors,).toStrictEqual([],);
              reportMeasuredTime({ list: MEASURED_TIME_LISTS.rustTests, item: 'package/a/core-rust', milliseconds: 120_000, listedMilliseconds: 100_000, passed: false, },);
              expect(printed,).toHaveLength(1,);
              reportMeasuredTime({ list: MEASURED_TIME_LISTS.rustTests, item: 'package/a/core-rust', milliseconds: 830_000, listedMilliseconds: 100_000, passed: true, },);
              expect(errors,).toHaveLength(1,);
              expect(errors[0],).toContain('::warning::package/a/core-rust',);
            }
          },
        },),
      ],
    },),
    describe({
      name: measurementsOfLog.name,
      children: [
        it({
          name: 'reads the measured-time lines and ignores the rest of a recorded log',
          fn: async () => {
            /**
             The times parsed from the recorded log.
             */
            const times = measurementsOfLog({ text: RECORDED_LOG, },);
            expect(times.get(MEASURED_TIME_LISTS.packageTests,),).toStrictEqual(new Map([['package/a/core', 120_000,], ['package/same/core', 120_000,],],),);
            expect(times.get(MEASURED_TIME_LISTS.packageTestFiles,),).toStrictEqual(new Map([['package/mvm/cli/src/a.unit.test.ts', 12_000,],],),);
            expect(times.get(MEASURED_TIME_LISTS.rustTests,),).toStrictEqual(new Map([['package/b/core-rust', 98_765,],],),);
            expect(times.get(MEASURED_TIME_LISTS.rustLint,),).toStrictEqual(new Map([['package/b/core-rust', 5_000,],],),);
            expect(times.get(MEASURED_TIME_LISTS.closurePackages,),).toStrictEqual(new Map([['package/b/core-rust', 30_000,],],),);
            expect(times.size,).toBe(5,);
          },
        },),
      ],
    },),
    describe({
      name: renewedMeasuredTimeFiles.name,
      children: [
        it({
          name: 'moves a number only past the spread, keeps an unmeasured item, drops a gone package, and adds a new item',
          fn: async () => {
            /**
             The paths that still exist in the tree.
             */
            const existing = new Set([
              'package/moved/core',
              'package/same/core',
              'package/stable/core',
              'package/new/core',
              'package/mvm/cli',
              'package/mvm/cli/src/a.unit.test.ts',
              'package/b/core-rust',
            ],);
            /**
             Three recorded log runs, newest first.
             */
            const logs = [
              RECORDED_LOG,
              [
                'measured-time package-tests package/moved/core 200000',
                'measured-time package-tests package/same/core 120000',
                'measured-time package-tests package/new/core 7000',
                'unit test file passed: package/mvm/cli/src/a.unit.test.ts after 12 s',
                'unit test file passed: package/mvm/cli/src/gone.unit.test.ts after 9 s',
                'measured-time rust-tests package/b/core-rust 98765',
                'measured-time rust-lint package/b/core-rust 5000',
                'measured-time closure-packages package/b/core-rust 30000',
              ].join('\n',),
              [
                'measured-time package-tests package/moved/core 200000',
                'measured-time package-tests package/same/core 100000',
                'measured-time package-tests package/new/core 7000',
                'unit test file passed: package/mvm/cli/src/a.unit.test.ts after 12 s',
                'measured-time rust-tests package/b/core-rust 98765',
                'measured-time rust-lint package/b/core-rust 5000',
                'measured-time closure-packages package/b/core-rust 30000',
              ].join('\n',),
            ];
            /**
             The renewed files.
             */
            const files = await renewedMeasuredTimeFiles({
              logs,
              pathExists: async function exists(path: string,) {
                return existing.has(path,);
              },
              readText: async function readText(path: string,) {
                return CURRENT_TEXTS.get(path,) ?? '';
              },
            },);
            /**
             The renewed text by path.
             */
            const byPath = new Map(files.map(function entryOf(file,) {
              return [file.path, file.text,];
            },),);
            /**
             The renewed package test times.
             */
            const packages = JSON.parse(byPath.get(LIST_PATHS.packageTests,) ?? '',) as Record<string, number>;
            expect(packages['package/moved/core'],).toBe(200_000,);
            expect(packages['package/same/core'],).toBe(100_000,);
            expect(packages['package/stable/core'],).toBe(1_000,);
            expect(packages['package/new/core'],).toBe(7_000,);
            expect(packages['package/gone/core'],).toBeUndefined();
            /**
             The renewed nested file times.
             */
            const filesTable = JSON.parse(byPath.get(LIST_PATHS.packageTestFiles,) ?? '',) as Record<string, Record<string, number>>;
            expect(filesTable['package/mvm/cli']?.['src/a.unit.test.ts'],).toBe(12_000,);
            expect(filesTable['package/mvm/cli']?.['src/gone.unit.test.ts'],).toBeUndefined();
            /**
             The three Rust lists' renewed times.
             */
            const rust = JSON.parse(byPath.get(LIST_PATHS.rustTests,) ?? '',) as Record<string, number>;
            const lint = JSON.parse(byPath.get(LIST_PATHS.rustLint,) ?? '',) as Record<string, number>;
            const closure = JSON.parse(byPath.get(LIST_PATHS.closurePackages,) ?? '',) as Record<string, number>;
            expect(rust['package/b/core-rust'],).toBe(98_765,);
            expect(lint['package/b/core-rust'],).toBe(5_000,);
            expect(closure['package/b/core-rust'],).toBe(30_000,);
            expect(byPath.size,).toBe(5,);
            /**
             A log that moves nothing leaves every file out.
             */
            const unchangedTexts = new Map<string, string>([[LIST_PATHS.packageTests, '{"package/a/core": 120000, "package/same/core": 120000}'], [LIST_PATHS.packageTestFiles, '{"package/legacy/cli": {"src/a.unit.test.ts": 7000}, "package/mvm/cli": {"src/a.unit.test.ts": 12000}}'], [LIST_PATHS.rustTests, '{"package/b/core-rust": 98765}'], [LIST_PATHS.rustLint, '{"package/b/core-rust": 5000}'], [LIST_PATHS.closurePackages, '{"package/b/core-rust": 30000}'],],);
            const unchanged = await renewedMeasuredTimeFiles({
              logs: [RECORDED_LOG,],
              pathExists: async function exists() {
                return true;
              },
              readText: async function readText(path: string,) {
                return unchangedTexts.get(path,) ?? '';
              },
            },);
            expect(unchanged,).toStrictEqual([],);
            /**
             The measurements by list and item keep the newest runs' times.
             */
            const series = measurementsByListOf({ logs, },);
            expect(series.get(MEASURED_TIME_LISTS.packageTests,)?.get('package/moved/core',),).toStrictEqual([200_000, 200_000,],);
          },
        },),
        it({
          name: 'keeps the listed time of every test file a run with fewer files did not measure',
          fn: async () => {
            /**
             * A log from a narrowed run that measured only one of two listed files.
             */
            const log = 'measured-time package-test-files package/mvm/cli/src/a.unit.test.ts 7000';
            /**
             * The current list text, holding both files.
             */
            const current = '{"package/mvm/cli":{"src/a.unit.test.ts":5000,"src/kept.unit.test.ts":9000}}';
            /**
             * The renewed list files.
             */
            const renewed = await renewedMeasuredTimeFiles({
              logs: [log,],
              pathExists: async function exists() {
                return true;
              },
              readText: async function readText(path: string,) {
                return path === LIST_PATHS.packageTestFiles ? current : '{}';
              },
            },);
            /**
             * The renewed package test file table.
             */
            const table = JSON.parse(renewed.find(function isFileTimes(file,) {
              return file.path === LIST_PATHS.packageTestFiles;
            },)?.text ?? '{}',) as Record<string, Record<string, number>>;
            expect(table['package/mvm/cli']?.['src/a.unit.test.ts'],).toBe(7_000,);
            expect(table['package/mvm/cli']?.['src/kept.unit.test.ts'],).toBe(9_000,);
          },
        },),
      ],
    },),
    describe({
      name: renewMeasuredTimes.name,
      children: [
        it({
          name: 'reads at most three newest finished scheduled runs, reads only measured-time jobs that ran on a GitHub machine, skips an unreadable log, and skips an unreadable run entry',
          fn: async () => {
            /**
             The run list: cancelled, push and non-schedule entries are passed over.
             */
            const runsAnswer = JSON.stringify({
              workflow_runs: [
                { id: 9, conclusion: 'cancelled', created_at: '2026-12-26T05:00:00Z', event: 'schedule', },
                { id: 8, conclusion: 'success', created_at: '2026-12-26T04:00:00Z', event: 'push', },
                { id: 7, conclusion: 'success', created_at: '2026-12-26T03:00:00Z', event: 'schedule', },
                { id: 6, conclusion: 'failure', created_at: '2026-12-26T02:00:00Z', event: 'schedule', },
                { id: 5, conclusion: 'success', created_at: '2026-12-26T01:00:00Z', event: 'schedule', },
                { id: 4, conclusion: 'success', created_at: '2026-12-26T00:00:00Z', event: 'schedule', },
              ],
            },);
            /**
             Each finished run's jobs answer.
             */
            const jobAnswers = new Map<number, string>([
              [7, jobsAnswerOf({ runId: 7, },),],
              [6, jobsAnswerOf({ runId: 6, },),],
              [5, jobsAnswerOf({ runId: 5, },),],
              [4, jobsAnswerOf({ runId: 4, },),],
            ],);
            /**
             Each measured-time job's log answer; run 6's log is unreadable.
             */
            const logAnswers = new Map<number, FakeAnswer>([
              [71, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],
              [61, { exitCode: 1, stdout: '', stderr: 'the log went away', },],
              [51, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],
              [41, { exitCode: 0, stdout: 'measured-time package-tests package/a/core 999999', stderr: '', },],
            ],);
            /**
             The fake `gh` and its requests.
             */
            const { requests, runGh, } = ghOf({
              runsAnswer,
              jobAnswers,
              logAnswers,
            },);
            /**
             What the renewal decided.
             */
            const result = await renewMeasuredTimes({
              readText: async function read(path: string,) {
                return CURRENT_TEXTS.get(path,) ?? '{}';
              },
              pathExists: async function exists() {
                return true;
              },
              runGh,
            },);
            expect(requests.filter(function isLogRequest(args: readonly string[],): boolean {
              return args.some(function namesJobLog(arg: string,): boolean {
                return arg.includes('/actions/jobs/',);
              },);
            },),).toHaveLength(3,);
            expect(requests.some(function asksOtherJob(args: readonly string[],): boolean {
              return args.some(function namesOtherJob(arg: string,): boolean {
                return arg.endsWith('/jobs/72/logs',) || arg.endsWith('/jobs/62/logs',) || arg.endsWith('/jobs/52/logs',);
              },);
            },),).toBe(false,);
            expect(result.lines,).toStrictEqual(['measured times: read run 7', 'measured times: skipped run 6: the log of job 61 could not be read: the log went away', 'measured times: read run 5',],);
            expect(result.files
              .map(function pathOf(file,) {
                return file.path;
              },),)
              .toContain(LIST_PATHS.packageTests,);
            let caught: unknown;
            try {
              await renewMeasuredTimes({
                readText: async function read() {
                  return '{}';
                },
                pathExists: async function exists() {
                  return true;
                },
                runGh: ghOf({ runsAnswer: 'not json', jobAnswers, logAnswers, },).runGh,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('was not JSON',);
          },
        },),
        it({
          name: 'takes a time only from the job of its own check, not from a sample line a test of another job printed',
          fn: async () => {
            /**
             The fake `gh` with one run: the Rust tests job measured the crate, and a test in the TypeScript job, which
             comes after it, printed a sample line for the same crate.
             */
            const { runGh, } = ghOf({
              runsAnswer: JSON.stringify({ workflow_runs: [{ id: 5, conclusion: 'success', created_at: '2026-12-29T12:26:17Z', event: 'schedule', },], },),
              jobAnswers: new Map([[5, JSON.stringify({ jobs: [{ id: 51, name: 'Rust crate tests (1/1)', }, { id: 52, name: MEASURED_JOB_NAME, },], },),],],),
              logAnswers: new Map<number, FakeAnswer>([
                [51, { exitCode: 0, stdout: 'measured-time rust-tests package/b/core-rust 98765', stderr: '', },],
                [52, { exitCode: 0, stdout: 'measured-time rust-tests package/b/core-rust 0\nmeasured-time package-tests package/moved/core 200000', stderr: '', },],
              ],),
            },);
            /**
             What the renewal decided.
             */
            const result = await renewMeasuredTimes({
              readText: async function read(path: string,) {
                return CURRENT_TEXTS.get(path,) ?? '{}';
              },
              pathExists: async function exists() {
                return true;
              },
              runGh,
            },);
            /**
             The renewed text by path.
             */
            const byPath = new Map(result.files
              .map(function entryOf(file,) {
                return [file.path, file.text,];
              },),);
            expect(JSON.parse(byPath.get(LIST_PATHS.rustTests,) ?? '{}',),).toStrictEqual({ 'package/b/core-rust': 98_765, },);
            expect((JSON.parse(byPath.get(LIST_PATHS.packageTests,) ?? '{}',) as Record<string, number>)['package/moved/core'],).toBe(200_000,);
          },
        },),
      ],
    },),
    describe({
      name: renewMeasuredTimesForUpdate.name,
      children: [
        it({
          name: 'writes changed lists, commits their explicit paths, restores them on a refused commit, and stays quiet when no number moved',
          fn: async () => {
            /**
             A scratch repository holding the package paths of the renewed items.
             */
            await using scratch = await usingTempDirectory({ prefix: 'measured-times-renewal-', },);
            const root = scratch.path;
            await mkdir(join(root, 'package/moved/core',), { recursive: true, },);
            await mkdir(join(root, 'package/same/core',), { recursive: true, },);
            await mkdir(join(root, 'package/stable/core',), { recursive: true, },);
            await mkdir(join(root, 'package/new/core',), { recursive: true, },);
            await mkdir(join(root, 'package/mvm/cli',), { recursive: true, },);
            await mkdir(join(root, 'package/b/core-rust',), { recursive: true, },);
            {
              /**
               The files written by the step.
               */
              const written: { readonly absolutePath: string; readonly text: string; }[] = [];
              /**
               The commits asked for.
               */
              const commits: { readonly message: string; readonly paths: readonly string[]; }[] = [];
              /**
               The lines logged.
               */
              const logged: string[] = [];
              /**
               The step's effects.
               */
              const effects: Pick<DailyUpdateEffects, 'commit' | 'headCommit' | 'log' | 'readText' | 'repository' | 'writeText'> = {
                repository: root,
                headCommit: async function headCommit() { return 'abc123'; },
                log: function log(line: string,) { logged.push(line,); },
                writeText: async function writeText(request,) { written.push(request,); },
                readText: async function readText(path: string,) { return CURRENT_TEXTS.get(path.replace(`${root}/`, '',),) ?? '{}'; },
                commit: async function commit(request,) { commits.push(request,); },
              };
              /**
               The fake `gh` with one run whose log moves the numbers.
               */
              const runAnswers = { runsAnswer: JSON.stringify({ workflow_runs: [{ id: 5, conclusion: 'success', created_at: '2026-12-26T01:00:00Z', event: 'schedule', },], },), jobAnswers: new Map([[5, jobsAnswerOf({ runId: 5, },),],],), logAnswers: new Map([[51, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],],), };
              /**
               The commit made.
               */
              const made = await renewMeasuredTimesForUpdate({ effects, checkEffects: { gh: ghOf(runAnswers,).runGh, } as Pick<CheckEffects, 'gh'>, },);
              expect(made.commit,).toBe('abc123',);
              expect(written.length,).toBeGreaterThan(0,);
              expect(commits,).toHaveLength(1,);
              expect(commits[0]?.message,).toBe(RENEW_MEASURED_TIMES_COMMIT_SUBJECT,);
              expect(commits[0]?.paths,).toStrictEqual(written
                .map(function pathOf(file,) {
                  return file.absolutePath.replace(`${root}/`, '',);
                },),);
              expect(logged
                .some(function namesCommit(line: string,) {
                  return line.includes('measured times: committed');
                },),)
                .toBe(true,);
              /**
               The same step with a refused commit restores every written file.
               */
              const restored: string[] = [];
              let caught: unknown;
              try {
                await renewMeasuredTimesForUpdate({
                  effects: {
                    ...effects,
                    commit: async function refuse() { throw new Error('refused',); },
                    writeText: async function restore(request,) { restored.push(request.text,); },
                  },
                  checkEffects: { gh: ghOf(runAnswers,).runGh, } as Pick<CheckEffects, 'gh'>,
                },);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('could not be committed',);
              expect(restored,).toContain(CURRENT_TEXTS.get(LIST_PATHS.packageTests,),);
              /**
               A run that moves nothing makes no commit.
               */
              const empty = await renewMeasuredTimesForUpdate({
                effects: { ...effects, readText: async function readText() { return '{}'; }, },
                checkEffects: { gh: ghOf({ runsAnswer: runAnswers.runsAnswer, jobAnswers: runAnswers.jobAnswers, logAnswers: new Map([[51, { exitCode: 0, stdout: 'nothing', stderr: '', },],],), },).runGh, } as Pick<CheckEffects, 'gh'>,
              },);
              expect(empty.commit,).toBe('',);
            }
          },
        },),
      ],
    },),
  ],
},);
