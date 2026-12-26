/**
 Controls for the one measured-time line, its warning, the renewal of the measured-time lists from a recorded job log,
 the zip log reader and the daily update step that commits the renewed lists.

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
import { crc32, deflateRawSync, } from 'node:zlib';

import {
  farLongerThanListedWarning,
  logTextOfZip,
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
 A recorded job log, as GitHub's log archive writes the lines the producers print: the lines are built the way
 `ci-push-checks-measured-time.ts` builds the measured-time line and `root-unit-test-discovery.ts:541` builds the passed
 file line, with GitHub's timestamp in front. The captured shape of the timestamp and group prefix is
 `ci-push-checks-package-test-parts.unit.test.ts` line 723 from run 51901013856.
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
 Builds a zip archive of stored or deflated text files, as GitHub's run log archive is.

 @param entries - each file name and text
 @param method - the zip compression method, 0 stored or 8 deflated

 @returns the archive bytes
 */
function zipOf({ entries, method, }: { readonly entries: readonly (readonly [string, string])[]; readonly method: number; },): Uint8Array {
  /**
   The local headers and data of each entry.
   */
  const locals: Buffer[] = [];
  /**
   The central directory headers of each entry.
   */
  const centrals: Buffer[] = [];
  /**
   Where the next local entry starts.
   */
  const zipState = { offset: 0, };
  for (const [name, text,] of entries) {
    /**
     The entry name's bytes.
     */
    const nameBytes = Buffer.from(name,);
    /**
     The entry's uncompressed bytes.
     */
    const content = Buffer.from(text,);
    /**
     The entry's stored or deflated bytes.
     */
    const data = method === 0 ? content : deflateRawSync(content,);
    const checksum = crc32(content,);
    /**
     The entry's local header.
     */
    const local = Buffer.alloc(30 + nameBytes.length,);
    local.writeUInt32LE(0x04_03_4B_50, 0,);
    local.writeUInt16LE(20, 4,);
    local.writeUInt16LE(method, 8,);
    local.writeUInt32LE(checksum, 14,);
    local.writeUInt32LE(data.length, 18,);
    local.writeUInt32LE(content.length, 22,);
    local.writeUInt16LE(nameBytes.length, 26,);
    nameBytes.copy(local, 30,);
    /**
     The entry's central directory header.
     */
    const central = Buffer.alloc(46 + nameBytes.length,);
    central.writeUInt32LE(0x02_01_4B_50, 0,);
    central.writeUInt16LE(20, 4,);
    central.writeUInt16LE(20, 6,);
    central.writeUInt16LE(method, 10,);
    central.writeUInt32LE(checksum, 16,);
    central.writeUInt32LE(data.length, 20,);
    central.writeUInt32LE(content.length, 24,);
    central.writeUInt16LE(nameBytes.length, 28,);
    central.writeUInt32LE(zipState.offset, 42,);
    nameBytes.copy(central, 46,);
    locals.push(local, data,);
    centrals.push(central,);
    zipState.offset += local.length + data.length;
  }
  /**
   The central directory's bytes together.
   */
  const centralBytes = Buffer.concat(centrals,);
  /**
   The end-of-central-directory record.
   */
  const end = Buffer.alloc(22,);
  end.writeUInt32LE(0x06_05_4B_50, 0,);
  end.writeUInt16LE(entries.length, 8,);
  end.writeUInt16LE(entries.length, 10,);
  end.writeUInt32LE(centralBytes.length, 12,);
  end.writeUInt32LE(zipState.offset, 16,);
  return new Uint8Array(Buffer.concat([...locals, centralBytes, end,],),);
}

/**
 A fake `gh` that answers the run list and each run's log.

 @param runsAnswer - the JSON text the run-list request answers
 @param logsById - each run's log answer
 @returns the runner and the requests it received
 */
function ghOf({ runsAnswer, logsById, }: { readonly runsAnswer: string; readonly logsById: ReadonlyMap<number, { readonly exitCode: number; readonly stdout: string; readonly stderr: string; }>; },): { readonly runGh: MeasuredTimesGhRunner; readonly requests: (readonly string[])[]; } {
  /**
   The requests the fake `gh` received.
   */
  const requests: (readonly string[])[] = [];
  return {
    requests,
    runGh: async function answer(request,) {
      requests.push(request.args,);
      /**
       The run identifier the log request names, empty for the list request.
       */
      const runId = request.args.at(1,)
        ?.split('/runs/',)[1]
        ?.split('/',)[0];
      if (runId === undefined) return { exitCode: 0, stdout: runsAnswer, stderr: '', };
      /**
       The log answer for that run.
       */
      const log = logsById.get(Number(runId,),);
      if (log === undefined) return { exitCode: 1, stdout: '', stderr: 'no such run log', };
      return log;
    },
  };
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
      name: logTextOfZip.name,
      children: [
        it({
          name: 'reads stored and deflated job files, strips a byte-order mark and reports a corrupt archive',
          fn: async () => {
            /**
             A deflated archive of one job log and one nested setup file.
             */
            const archive = zipOf({ method: 8, entries: [['0_package_tests.txt', '\uFEFFmeasured-time package-tests package/a/core 120000\n',], ['0_package_tests/system.txt', 'runner setup\n',],], },);
            expect(await logTextOfZip({ archive, },),).toContain('measured-time package-tests package/a/core 120000',);
            /**
             A stored archive of one job log.
             */
            const stored = zipOf({ method: 0, entries: [['1_rust_tests.txt', 'measured-time rust-tests package/b/core-rust 1\n',],], },);
            expect(await logTextOfZip({ archive: stored, },),).toContain('measured-time rust-tests package/b/core-rust 1',);
            let caught: unknown;
            try {
              await logTextOfZip({ archive: new Uint8Array([1, 2, 3,],), },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('no zip central directory',);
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
              pathExists: async function exists() { return true; },
              readText: async function readText(path: string,) { return unchangedTexts.get(path,) ?? ''; },
            },);
            expect(unchanged,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: renewMeasuredTimes.name,
      children: [
        it({
          name: 'reads at most three newest finished scheduled runs, skips an unreadable log, and skips an unreadable run entry',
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
             Each finished run's log answer; run 6's is unreadable.
             */
            const logsById = new Map<number, { readonly exitCode: number; readonly stdout: string; readonly stderr: string; }>([
              [7, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],
              [6, { exitCode: 1, stdout: '', stderr: 'the log went away', },],
              [5, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],
              [4, { exitCode: 0, stdout: 'measured-time package-tests package/a/core 999999', stderr: '', },],
            ],);
            /**
             The fake `gh` and its requests.
             */
            const { requests, runGh, } = ghOf({ runsAnswer, logsById, },);
            /**
             What the renewal decided.
             */
            const result = await renewMeasuredTimes({
              readText: async function read(path: string,) { return CURRENT_TEXTS.get(path,) ?? '{}'; },
              pathExists: async function exists() { return true; },
              runGh,
            },);
            expect(requests,).toHaveLength(4,);
            expect(result.lines,).toStrictEqual(['measured times: read run 7', 'measured times: skipped run 6: the log went away', 'measured times: read run 5',],);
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
                runGh: ghOf({ runsAnswer: 'not json', logsById, },).runGh,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('was not JSON',);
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
              const { runGh, } = ghOf({ runsAnswer: JSON.stringify({ workflow_runs: [{ id: 5, conclusion: 'success', created_at: '2026-12-26T01:00:00Z', event: 'schedule', },], },), logsById: new Map([[5, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],],), },);
              /**
               The commit made.
               */
              const made = await renewMeasuredTimesForUpdate({ effects, checkEffects: { gh: runGh, } as Pick<CheckEffects, 'gh'>, },);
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
                  checkEffects: { gh: ghOf({ runsAnswer: JSON.stringify({ workflow_runs: [{ id: 5, conclusion: 'success', created_at: '2026-12-26T01:00:00Z', event: 'schedule', },], },), logsById: new Map([[5, { exitCode: 0, stdout: RECORDED_LOG, stderr: '', },],],), },).runGh, } as Pick<CheckEffects, 'gh'>,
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
                checkEffects: { gh: ghOf({ runsAnswer: JSON.stringify({ workflow_runs: [{ id: 5, conclusion: 'success', created_at: '2026-12-26T01:00:00Z', event: 'schedule', },], },), logsById: new Map([[5, { exitCode: 0, stdout: 'nothing', stderr: '', },],],), },).runGh, } as Pick<CheckEffects, 'gh'>,
              },);
              expect(empty.commit,).toBe('',);
            }
          },
        },),
      ],
    },),
  ],
},);
