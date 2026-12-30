/**
 Cases for how one shard of the Rust tests check tests its crates and judges what a test task left, with stand-ins for
 cargo, Pants and the removal of a build folder.

 The output texts are captured from cargo-nextest 0.9.154 on 2026-12-24, run on a crate of one test, with the arguments the
 line before each names.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { summaryLinesOf, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CRATE_TEST_MILLISECONDS,
  CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST,
  crateFailingLinesOf,
  crateLegNeedsOf,
  crateRedReasonOf,
  PANTS_LOST_DIGEST_ANSWER,
  pantsLostADigestBeforeProgramBegan,
  prerequisiteTasksOf,
  startOrderOf,
  testCrates,
  testsRunOf,
  withoutColorCodes,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 Bytes in one GiB, as the machines' memory is counted in these cases.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Whole processors a hosted GitHub machine has.
 */
const HOSTED_RUNNER_PROCESSORS = 4;

/**
 Memory bytes a hosted GitHub machine has.
 */
const HOSTED_RUNNER_MEMORY_BYTES = 16 * BYTES_PER_GIBIBYTE;

/**
 Whole processors a Namespace machine has.
 */
const NAMESPACE_RUNNER_PROCESSORS = 16;

/**
 Memory bytes a Namespace machine has.
 */
const NAMESPACE_RUNNER_MEMORY_BYTES = 32 * BYTES_PER_GIBIBYTE;

/**
 The hosted runner's share, which runs one crate after another.
 */
const ONE_AT_A_TIME = {
  processors: HOSTED_RUNNER_PROCESSORS,
  totalMemoryBytes: HOSTED_RUNNER_MEMORY_BYTES,
} as const;

//region Captured output

/**
 `cargo nextest run` of the passing crate, which ended with status 0.
 */
const PASSING = [
  '    Finished `test` profile [unoptimized + partial debuginfo] target(s) in 0.33s',
  '────────────',
  ' Nextest run ID 5c31d91c-012a-4744-941d-830b110f60cd with nextest profile: default',
  '    Starting 1 test across 1 binary',
  '        PASS [   0.011s] (1/1) nextest-fixture tests::holds',
  '────────────',
  '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped',
].join('\n',);

/**
 Recorded `memory.events` of a cgroup v2 scope, captured from the cgroup of the development session's command scope on
 2026-12-30. Cases raise its `oom_kill` count for the state after a red crate.
 */
const RECORDED_MEMORY_EVENTS = `${[
  'low 0',
  'high 0',
  'max 0',
  'oom 0',
  'oom_kill 0',
  'oom_group_kill 0',
  'sock_throttled 0',
].join('\n',)}\n`;

/**
 Recorded `memory.peak` of the same cgroup v2 scope, captured with its `memory.events` on 2026-12-30, in bytes.
 */
const RECORDED_MEMORY_PEAK = '459038720\n';

/**
 The `oom_kill` line captured from `/proc/vmstat` on 2026-12-30; the file's other lines are not read.
 */
const RECORDED_VMSTAT_OOM_KILL = 'oom_kill 0\n';

/**
 The recorded `memory.events` with its `oom_kill` counter set to one state.

 @param kills - value of the `oom_kill` counter

 @returns the file text

 @example
 ```ts
 recordedMemoryEventsWithKills(1);
 ```
 */
function recordedMemoryEventsWithKills(kills: number,): string {
  return RECORDED_MEMORY_EVENTS.replace('oom_kill 0', `oom_kill ${String(kills,)}`,);
}

/**
 The recorded `/proc/vmstat` excerpt with its `oom_kill` counter set to one state.

 @param kills - value of the `oom_kill` counter

 @returns the file text

 @example
 ```ts
 recordedVmstatWithKills(2);
 ```
 */
function recordedVmstatWithKills(kills: number,): string {
  return RECORDED_VMSTAT_OOM_KILL.replace('oom_kill 0', `oom_kill ${String(kills,)}`,);
}

/**
 Writes recorded control-group files with the given `oom_kill` count.

 @param directory - control-group directory to write

 @param kills - value of the `oom_kill` counter

 @example
 ```ts
 await writeRecordedControlGroup({ directory, kills: 0 });
 ```
 */
async function writeRecordedControlGroup({
  directory,
  kills,
}: {
  readonly directory: string;
  readonly kills: number;
},): Promise<void> {
  await writeFile(
    join(
      directory,
      'memory.events',
    ),
    recordedMemoryEventsWithKills(kills,),
    'utf8',
  );
  await writeFile(
    join(
      directory,
      'memory.peak',
    ),
    RECORDED_MEMORY_PEAK,
    'utf8',
  );
}

/**
 `cargo nextest run --filter-expr 'test(matches_nothing_at_all)'`, which ended with status 4.
 */
const NOTHING_MATCHED = [
  '────────────',
  ' Nextest run ID 5dd98cd5-a22f-4028-831e-ecd67a1d030b with nextest profile: default',
  '    Starting 0 tests across 1 binary (1 test skipped)',
  '────────────',
  '     Summary [   0.000s] 0 tests run: 0 passed, 1 skipped',
  'error: no tests to run',
  '(hint: use `--no-tests` to customize)',
].join('\n',);

/**
 The same filter with `--no-tests=pass`, which ended with status 0.
 */
const NOTHING_MATCHED_AND_PASSED = [
  '────────────',
  ' Nextest run ID 96a28bce-fd0f-40fa-8d42-ab433ccb2f9b with nextest profile: default',
  '    Starting 0 tests across 1 binary (1 test skipped)',
  '────────────',
  '     Summary [   0.029s] 0 tests run: 0 passed, 1 skipped',
].join('\n',);

/**
 The summary line of `cargo nextest run --color=always` on the passing crate.
 */
const COLORED_SUMMARY = '\u001B[32;1m     Summary\u001B[0m [   0.021s] \u001B[1m1\u001B[0m test run: \u001B[1m1\u001B[0m \u001B[32;1mpassed\u001B[0m, \u001B[1m0\u001B[0m \u001B[33;1mskipped\u001B[0m';

/**
 The output of Pants 2.34.0 when a 64 KiB task input was rewritten during its snapshot, captured on 2026-12-27 from
 the reproduction under `doc/troubleshooting/pants-loses-a-digest-when-a-file-changes-while-a-task-starts.md`.
 */
const LOST_DIGEST_OUTPUT = [
  '12:43:22.68 [INFO] Starting: Running the `adhoc_tool` at //:test',
  '12:43:22.68 [INFO] Completed: Running the `adhoc_tool` at //:test (0.0s)',
  '12:43:22.68 [ERROR] 1 Exception encountered:',
  '',
  'Engine traceback:',
  '  in `export-codegen` goal',
  '',
  'IntrinsicError: Could not identify a process to backtrack to for: Missing digest: An error occurred when attempting to materialize a working directory at "/tmp/pants-sandbox-nvg6eH": Was not present in the local store: Digest { hash: Fingerprint<911031dff5f913a8d9f20f54b81010c8fb5cc8e59fb580b2f51dc2edb2fb9d70>, size_bytes: 65541 }, with workunit: Workunit { name: "process", level: Debug, span_id: SpanId(3519822964855279031), parent_ids: [SpanId(3436121691985040283)], state: Started { start_time: SystemTime { tv_sec: 1798375402, tv_nsec: 680532804 }, blocked: false }, metadata: Some(WorkunitMetadata { desc: Some("Scheduling: Running the `adhoc_tool` at //:test"), message: None, stdout: None, stderr: None, local_command: None, local_action: None, remote_command: None, remote_action: None, artifacts: [], user_metadata: [] }) }',
  '',
  '12:43:22.69 [INFO] Waiting for shutdown of: ["pants_run_2026_12_27_12_43_22_347_bdda16852cf947be90183905be997558", "streaming_workunit_handler_session"]',
].join('\n',);

/**
 The failing lines of `cargo nextest run` on the crate with its test broken, which ended with status 100.
 */
const FAILING = [
  '    Starting 1 test across 1 binary',
  '        FAIL [   0.015s] (1/1) nextest-fixture tests::holds',
  '  stderr ───',
  '',
  '    thread \'tests::holds\' (2206799) panicked at src/lib.rs:5:9:',
  '    assertion `left == right` failed: broken on purpose',
  '      left: 1',
  '     right: 2',
  '  Cancelling due to test failure',
  '────────────',
  '     Summary [   0.025s] 1 test run: 0 passed, 1 failed, 0 skipped',
  '        FAIL [   0.015s] (1/1) nextest-fixture tests::holds',
  'error: test run failed',
].join('\n',);

//endregion Captured output

await describe({
  name: '',
  children: [
    describe({
      name: crateRedReasonOf.name,
      children: [
        it({
          name: 'passes a run that ended well and ran a test',
          fn: async () => {
            expect(crateRedReasonOf({ run: {
              status: 0,
              output: PASSING,
            }, },),).toBe('',);
          },
        },),
        it({
          name: 'is red for a filter that matches nothing, also where nextest is told to pass it',
          fn: async () => {
            expect(crateRedReasonOf({ run: {
              status: 4,
              output: NOTHING_MATCHED,
            }, },),).toBe('its test task ended with exit status 4',);
            expect(crateRedReasonOf({ run: {
              status: 0,
              output: NOTHING_MATCHED_AND_PASSED,
            }, },),).toBe('a nextest run of its test task ran no test',);
          },
        },),
        it({
          name: 'is red for a run of several nextest runs of which one ran nothing',
          fn: async () => {
            expect(crateRedReasonOf({ run: {
              status: 0,
              output: `${PASSING}\n${NOTHING_MATCHED_AND_PASSED}`,
            }, },),).toBe('a nextest run of its test task ran no test',);
          },
        },),
        it({
          name: 'is red for a task that printed no nextest summary, and for one Pants ran no target for',
          fn: async () => {
            expect(crateRedReasonOf({ run: {
              status: 0,
              output: '',
            }, },),).toContain('no nextest summary',);
            expect(crateRedReasonOf({ run: {
              status: 0,
              output: 'No codegen files/targets matched. All codegen target types: none',
            }, },),).toBe('its test task ran no target',);
          },
        },),
        it({
          name: 'reads a summary that carries color codes, and a run cut short',
          fn: async () => {
            expect(withoutColorCodes(COLORED_SUMMARY,).trim(),).toBe('Summary [   0.021s] 1 test run: 1 passed, 0 skipped',);
            expect(testsRunOf({ output: COLORED_SUMMARY, },),).toEqual([1,],);
            expect(testsRunOf({ output: '     Summary [   0.025s] 5/10 tests run: 4 passed, 1 failed, 0 skipped', },),)
              .toEqual([5,],);
          },
        },),
      ],
    },),
    describe({
      name: crateFailingLinesOf.name,
      children: [
        it({
          name: 'names the failing test and where it panicked',
          fn: async () => {
            /**
             The lines a red crate reports.
             */
            const lines = crateFailingLinesOf({ output: FAILING, },);
            expect(lines[0],).toBe('        FAIL [   0.015s] (1/1) nextest-fixture tests::holds',);
            expect(lines,).toContain('    thread \'tests::holds\' (2206799) panicked at src/lib.rs:5:9:',);
          },
        },),
      ],
    },),
    describe({
      name: pantsLostADigestBeforeProgramBegan.name,
      children: [
        it({
          name: 'is true for Pants lost-digest answer before any program output, and false once the program printed',
          fn: async () => {
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 1,
              output: LOST_DIGEST_OUTPUT,
            }, },),).toBe(true,);
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 1,
              output: `${PASSING}\n${LOST_DIGEST_OUTPUT}`,
            }, },),).toBe(false,);
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 1,
              output: `${LOST_DIGEST_OUTPUT}\n${PASSING}`,
            }, },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for another answer, a green run, or a lost-digest answer that does not name the local store',
          fn: async () => {
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 1,
              output: LOST_DIGEST_OUTPUT.replace(PANTS_LOST_DIGEST_ANSWER, 'Missing digest:',),
            }, },),).toBe(false,);
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 0,
              output: PASSING,
            }, },),).toBe(false,);
            expect(pantsLostADigestBeforeProgramBegan({ run: {
              status: 1,
              output: LOST_DIGEST_OUTPUT.replace('Was not present in the local store', 'Stored elsewhere',),
            }, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: testCrates.name,
      children: [
        it({
          name: 'prints a red crate\'s memory kill count, job peak and machine memory from recorded control group files',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'rust-tests-memory-kill-', },);
            await writeRecordedControlGroup({
              directory: directory.path,
              kills: 0,
            },);
            /**
             The lines printed on standard error.
             */
            const errors: string[] = [];
            /**
             What became of the crate.
             */
            const outcomes = await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              controlGroupDirectory: directory.path,
              machineOomCounterPath: join(
                directory.path,
                'vmstat',
              ),
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest() {
                await writeRecordedControlGroup({
                  directory: directory.path,
                  kills: 1,
                },);
                return {
                  status: 100,
                  output: FAILING,
                };
              },
              print: function quiet() {},
              printError: function record(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(outcomes[0]?.verdict,).toBe('failed',);
            expect(errors,).toHaveLength(2,);
            expect(errors[0],).toContain('::error::package/a/core-rust is red:',);
            expect(errors[1],).toBe([
              'package/a/core-rust: the kernel killed 1 process for lack of memory while the crates ran;',
              'the job\'s peak memory was 437.8 MiB (459038720 bytes) of the machine\'s 32.0 GiB (34359738368 bytes)',
            ].join(' ',),);
          },
        },),
        it({
          name: 'says no process was killed for lack of memory when the counter did not move',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'rust-tests-memory-none-', },);
            await writeRecordedControlGroup({
              directory: directory.path,
              kills: 0,
            },);
            /**
             The lines printed on standard error.
             */
            const errors: string[] = [];
            await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              controlGroupDirectory: directory.path,
              machineOomCounterPath: join(
                directory.path,
                'vmstat',
              ),
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest() {
                return {
                  status: 100,
                  output: FAILING,
                };
              },
              print: function quiet() {},
              printError: function record(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(errors,).toHaveLength(2,);
            expect(errors[1],).toBe('package/a/core-rust: no process was killed for lack of memory while the crates ran',);
          },
        },),
        it({
          name: 'says the machine does not tell when neither control group nor machine counter can be read',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'rust-tests-memory-unknown-', },);
            /**
             The lines printed on standard error.
             */
            const errors: string[] = [];
            await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              controlGroupDirectory: join(
                directory.path,
                'absent-control-group',
              ),
              machineOomCounterPath: join(
                directory.path,
                'absent-vmstat',
              ),
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest() {
                return {
                  status: 100,
                  output: FAILING,
                };
              },
              print: function quiet() {},
              printError: function record(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(errors,).toHaveLength(2,);
            expect(errors[1],).toBe(
              'package/a/core-rust: the machine does not tell how many processes were killed for lack of memory while the crates ran',
            );
          },
        },),
        it({
          name: 'reads the machine\'s vmstat oom_kill counter when the job control group is absent',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'rust-tests-memory-vmstat-', },);
            /**
             The machine counter file.
             */
            const vmstatPath = join(
              directory.path,
              'vmstat',
            );
            await writeFile(
              vmstatPath,
              recordedVmstatWithKills(0,),
              'utf8',
            );
            /**
             The lines printed on standard error.
             */
            const errors: string[] = [];
            await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              controlGroupDirectory: join(
                directory.path,
                'absent-control-group',
              ),
              machineOomCounterPath: vmstatPath,
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest() {
                await writeFile(
                  vmstatPath,
                  recordedVmstatWithKills(2,),
                  'utf8',
                );
                return {
                  status: 100,
                  output: FAILING,
                };
              },
              print: function quiet() {},
              printError: function record(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(errors,).toHaveLength(2,);
            expect(errors[1],).toBe([
              'package/a/core-rust: the kernel killed 2 processes for lack of memory while the crates ran;',
              'this machine does not tell the job\'s peak memory;',
              'the machine\'s memory was 32.0 GiB (34359738368 bytes)',
            ].join(' ',),);
          },
        },),
        it({
          name: 'starts a crate test task once more after Pants lost a digest before its program began, and prints that it did',
          fn: async () => {
            /**
             How many times the stand-in test task ran.
             */
            let calls = 0;
            /**
             The lines the crate group printed.
             */
            const printed: string[] = [];
            /**
             What became of the crate.
             */
            const outcomes = await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest() {
                calls += 1;
                return calls === 1
                  ? {
                    status: 1,
                    output: LOST_DIGEST_OUTPUT,
                  }
                  : {
                    status: 0,
                    output: PASSING,
                  };
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
              printError: function quiet() {},
            },);
            expect(calls,).toBe(2,);
            expect(outcomes[0]?.verdict,).toBe('passed',);
            expect(printed.filter(function isRestart(line: string,): boolean {
              return line === CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST;
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'starts no crate test task again when Pants lost a digest after its program began, for another answer, or when the second start is red too',
          fn: async () => {
            /**
             How many times the stand-in test task ran for each case.
             */
            const calls: number[] = [];
            /**
             What became of one crate whose task always leaves the given output.

             @param output - the task output

             @returns its verdict, or `missing` for no outcome
             */
            async function outcomeOf(output: string,): Promise<string> {
              const index = calls.length;
              calls.push(0,);
              const outcomes = await testCrates({
                folders: ['package/a/core-rust',],
                cwd: '/nowhere',
                ...ONE_AT_A_TIME,
                fetch: async function fetch() {
                  return {
                    status: 0,
                    stdout: '',
                    stderr: '',
                  };
                },
                runTest: async function runTest() {
                  calls[index] = (calls[index] ?? 0) + 1;
                  return {
                    status: 1,
                    output,
                  };
                },
                print: function quiet() {},
                printError: function quiet() {},
              },);
              return outcomes[0]?.verdict ?? 'missing';
            }
            expect(await outcomeOf(`${PASSING}\n${LOST_DIGEST_OUTPUT}`,),).toBe('failed',);
            /**
             Another answer with the lost-process clause removed.
             */
            const otherAnswer = LOST_DIGEST_OUTPUT.replace(PANTS_LOST_DIGEST_ANSWER, 'Missing digest:',);
            expect(await outcomeOf(otherAnswer,),).toBe('failed',);
            expect(await outcomeOf(LOST_DIGEST_OUTPUT,),).toBe('failed',);
            expect(calls,).toEqual([
              1,
              1,
              2,
            ],);
          },
        },),
        it({
          name: 'fetches and tests each crate in order, removes what each built, and leaves a crate whose fetch failed untested',
          fn: async () => {
            /**
             What was asked of the stand-ins, in order.
             */
            const asked: string[] = [];
            /**
             What the first crate needs before its tests.
             */
            const needs = [
              {
                folder: 'package/a/core-rust',
                needs: ['task://package/c/core:build',],
                reason: 'fixture',
              },
            ];
            /**
             What became of each crate.
             */
            const outcomes = await testCrates({
              folders: [
                'package/a/core-rust',
                'package/b/core-rust',
              ],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              fetch: async function fetch({ folder, },) {
                asked.push(`fetch ${folder}`,);
                return {
                  status: folder === 'package/b/core-rust' ? 101 : 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest({ folder, },) {
                asked.push(`test ${folder}`,);
                return {
                  status: 0,
                  output: PASSING,
                };
              },
              needs,
              runNeeded: async function runNeeded({ step, },) {
                asked.push(`before ${step.target}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(asked,).toEqual([
              'fetch package/a/core-rust',
              'before //package/c/core:build',
              'test package/a/core-rust',
              'fetch package/b/core-rust',
            ],);
            expect(outcomes.map(function verdictOf(outcome,) {
              return [
                outcome.folder,
                outcome.verdict,
              ];
            },),).toEqual([
              [
                'package/a/core-rust',
                'passed',
              ],
              [
                'package/b/core-rust',
                'failed',
              ],
            ],);
          },
        },),
        it({
          name: 'fetches the other crates a crate names before its tests, and runs no test when one of those fetches fails',
          fn: async () => {
            /**
             What was asked of the stand-ins, in order.
             */
            const asked: string[] = [];
            /**
             What became of a crate that names two others, the second of which cannot be fetched.
             */
            const outcomes = await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              needs: [
                {
                  folder: 'package/a/core-rust',
                  needs: [
                    'crates:package/b/core-rust',
                    'crates:package/c/core-rust',
                  ],
                  reason: 'fixture',
                },
              ],
              fetch: async function fetch({ folder, },) {
                asked.push(`fetch ${folder}`,);
                return {
                  status: folder === 'package/c/core-rust' ? 101 : 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function never() {
                throw new Error('a crate whose tests miss dependencies was tested',);
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(asked,).toEqual([
              'fetch package/a/core-rust',
              'fetch package/b/core-rust',
              'fetch package/c/core-rust',
            ],);
            expect(outcomes[0]?.reason,)
              .toBe('the locked dependencies of package/c/core-rust could not be fetched: cargo ended with exit status 101',);
          },
        },),
        it({
          name: 'fetches a fixture crate whose manifest has no tracked lock file without --locked, and names its failure without calling it locked',
          fn: async () => {
            /**
             What was asked of the stand-ins, in order.
             */
            const asked: string[] = [];
            /**
             What became of a crate whose fixture manifest cannot be fetched.
             */
            const outcomes = await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              needs: [
                {
                  folder: 'package/a/core-rust',
                  needs: ['crates-without-lock:package/a/fixture',],
                  reason: 'fixture',
                },
              ],
              fetch: async function fetch({ folder, locked, },) {
                asked.push(`${folder} ${String(locked,)}`,);
                return {
                  status: folder === 'package/a/core-rust' ? 0 : 101,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function never() {
                throw new Error('a crate whose fixture manifest could not be fetched was tested',);
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(asked,).toEqual([
              'package/a/core-rust true',
              'package/a/fixture false',
            ],);
            expect(outcomes[0]?.reason,)
              .toBe('the dependencies of package/a/fixture could not be fetched: cargo ended with exit status 101',);
          },
        },),
        it({
          name: 'runs a crate\'s prerequisite tasks before what its needs name, and gives them and its test the longer limit',
          fn: async () => {
            /**
             What was asked of the stand-ins, in order.
             */
            const asked: string[] = [];
            await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              needs: [
                {
                  folder: 'package/a/core-rust',
                  needs: ['task://package/c/core:build',],
                  reason: 'fixture',
                },
              ],
              prerequisites: {
                'package/a/core-rust': {
                  tasks: ['//package/d/app:image',],
                  limitMilliseconds: 7,
                },
              },
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function runNeeded({ step, limitMilliseconds, },) {
                asked.push(`before ${step.target} ${String(limitMilliseconds,)}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              runTest: async function runTest({ folder, limitMilliseconds, },) {
                asked.push(`test ${folder} ${String(limitMilliseconds,)}`,);
                return {
                  status: 0,
                  output: PASSING,
                };
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(asked,).toEqual([
              'before //package/d/app:image 7',
              'before //package/c/core:build 7',
              'test package/a/core-rust 7',
            ],);
          },
        },),
        it({
          name: 'is red for each crate whose earlier task failed, runs that task once and runs no test of them',
          fn: async () => {
            /**
             The tasks asked for.
             */
            const built: string[] = [];
            /**
             What became of two crates that need one task, which fails.
             */
            const outcomes = await testCrates({
              folders: [
                'package/a/core-rust',
                'package/b/core-rust',
              ],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              needs: [
                'package/a/core-rust',
                'package/b/core-rust',
              ].map(function needOfCrate(folder,) {
                return {
                  folder,
                  needs: ['task://package/c/core:build',],
                  reason: 'fixture',
                };
              },),
              runNeeded: async function runNeeded({ step, },) {
                built.push(step.target,);
                return {
                  status: 101,
                  output: 'error: could not compile',
                };
              },
              runTest: async function never() {
                throw new Error('a crate whose earlier task failed was tested',);
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(built,).toEqual(['//package/c/core:build',],);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toEqual([
              'failed',
              'failed',
            ],);
            expect(outcomes[0]?.reason,)
              .toBe('//package/c/core:build, which its tests need, failed: its test task ended with exit status 101',);
          },
        },),
        it({
          name: 'starts no crate after the deadline and names each it left, red',
          fn: async () => {
            /**
             What became of a crate the leg had no time for.
             */
            const outcomes = await testCrates({
              folders: ['package/a/core-rust',],
              cwd: '/nowhere',
              ...ONE_AT_A_TIME,
              deadline: 0,
              fetch: async function never() {
                throw new Error('a crate past the deadline was fetched',);
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(outcomes[0]?.verdict,).toBe('not-looked-at',);
          },
        },),
        it({
          name: 'tests several crates at once, keeps their outcome and summary order when they finish out of order, and runs a green crate beside red ones',
          fn: async () => {
            /**
             The shard's crate folders.
             */
            const folders = [
              'package/a/core-rust',
              'package/b/core-rust',
              'package/c/core-rust',
            ];
            /**
             How many crates run at once now.
             */
            let active = 0;
            /**
             The most crates running at once.
             */
            let mostActive = 0;
            /**
             Resolves when all three crates have started.
             */
            const allStarted = Promise.withResolvers<void>();
            /**
             The order the crates finished in.
             */
            const finished: string[] = [];
            /**
             What became of each crate.
             */
            const outcomes = await testCrates({
              folders,
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest({ folder, },) {
                active += 1;
                mostActive = Math.max(mostActive, active,);
                if (active === folders.length) allStarted.resolve();
                await Promise.race([
                  allStarted.promise,
                  new Promise<void>(function afterWait(resolve) {
                    setTimeout(resolve, 500,);
                  },),
                ],);
                // The first crate finishes last, though its outcome stays first.
                if (folder === folders[0]) {
                  await new Promise<void>(function wait(resolve) {
                    setTimeout(resolve, 30,);
                  },);
                }
                active -= 1;
                finished.push(folder,);
                return folder === folders[0]
                  ? {
                    status: 0,
                    output: PASSING,
                  }
                  : {
                    status: 100,
                    output: FAILING,
                  };
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(mostActive,).toBe(folders.length,);
            expect(finished.at(-1,),).toBe(folders[0],);
            expect(outcomes.map(function folderOf(outcome,) {
              return outcome.folder;
            },),).toEqual(folders,);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toEqual([
              'passed',
              'failed',
              'failed',
            ],);
            /**
             The run's last lines for the same outcomes.
             */
            const summary = summaryLinesOf({ outcomes: outcomes.map(function withTasks(outcome,) {
              return {
                ...outcome,
                redTasks: [],
              };
            },), },);
            expect(summary[0],).toBe('1 package(s) passed, 2 red',);
            expect(summary.filter(function isRedLine(line: string,): boolean {
              return line.startsWith('red ',);
            },),).toEqual([
              'red package/b/core-rust: its test task ended with exit status 100',
              'red package/c/core-rust: its test task ended with exit status 100',
            ],);
          },
        },),
        it({
          name: 'starts no crate once the deadline passes while two crates beside each other are still running',
          fn: async () => {
            /**
             The shard's crate folders.
             */
            const folders = [
              'package/a/core-rust',
              'package/b/core-rust',
              'package/c/core-rust',
            ];
            /**
             The moment the test reads as now.
             */
            let clock = 0;
            /**
             How many crates run at once now.
             */
            let active = 0;
            /**
             Resolves when the two crates the pool may start together have started.
             */
            const bothStarted = Promise.withResolvers<void>();
            /**
             The crates fetched, in order.
             */
            const fetched: string[] = [];
            /**
             The crates tested, in order.
             */
            const tested: string[] = [];
            /**
             The error lines printed.
             */
            const errors: string[] = [];
            /**
             What became of each crate.
             */
            const outcomes = await testCrates({
              folders,
              cwd: '/nowhere',
              processors: 5,
              totalMemoryBytes: HOSTED_RUNNER_MEMORY_BYTES,
              deadline: 10,
              now: function moment(): number {
                return clock;
              },
              fetch: async function fetch({ folder, },) {
                fetched.push(folder,);
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runTest: async function runTest({ folder, },) {
                active += 1;
                tested.push(folder,);
                if (active === 2) {
                  // Time moves past the deadline while both crates still run.
                  clock = 100;
                  bothStarted.resolve();
                }
                await bothStarted.promise;
                active -= 1;
                return {
                  status: 0,
                  output: PASSING,
                };
              },
              print: function quiet() {},
              printError: function recordError(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(tested,).toEqual(folders.slice(0, 2,),);
            expect(fetched,).toEqual(folders.slice(0, 2,),);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toEqual([
              'passed',
              'passed',
              'not-looked-at',
            ],);
            expect(errors,).toEqual([`::error::${folders[2]} was not looked at: the shard's time ran out before it started`,],);
          },
        },),
        it({
          name: 'runs a build two crates share once, and starts neither crate test before it finishes',
          fn: async () => {
            /**
             The shard's crate folders.
             */
            const folders = [
              'package/a/core-rust',
              'package/b/core-rust',
            ];
            /**
             The target both crates need built first.
             */
            const sharedTarget = '//package/c/core:build';
            /**
             How many times the shared build ran.
             */
            const buildCalls: string[] = [];
            /**
             How many crates fetched their dependencies.
             */
            let fetchedCount = 0;
            /**
             Resolves when both crates have fetched.
             */
            const bothFetched = Promise.withResolvers<void>();
            /**
             Whether the shared build has finished.
             */
            let buildFinished = false;
            /**
             The crates whose tests started after the build finished.
             */
            const testStarts: string[] = [];
            /**
             What became of each crate.
             */
            const outcomes = await testCrates({
              folders,
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              fetch: async function fetch() {
                fetchedCount += 1;
                if (fetchedCount === folders.length) bothFetched.resolve();
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              needs: folders.map(function needOfCrate(folder,) {
                return {
                  folder,
                  needs: [`task:${sharedTarget}`,],
                  reason: 'fixture',
                };
              },),
              runNeeded: async function runNeeded({ step, },) {
                buildCalls.push(step.target,);
                await bothFetched.promise;
                // Let the other crate reach the same shared step while this build is in flight.
                await new Promise<void>(function wait(resolve) {
                  setTimeout(resolve, 20,);
                },);
                buildFinished = true;
                return {
                  status: 0,
                  output: '',
                };
              },
              runTest: async function runTest({ folder, },) {
                if (!buildFinished) throw new Error(`${folder}'s test started before the shared build finished`,);
                testStarts.push(folder,);
                return {
                  status: 0,
                  output: PASSING,
                };
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(buildCalls,).toEqual([sharedTarget,],);
            expect(testStarts.toSorted(),).toEqual(folders.toSorted(),);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toEqual([
              'passed',
              'passed',
            ],);
          },
        },),
        it({
          name: 'runs a crate whose needs name runs-alone after every other crate ended, and answers in the order it was given',
          fn: async () => {
            /**
             The shard's crate folders.
             */
            /**
             The alone crate's folder.
             */
            const aloneFolder = 'package/b/core-rust';
            /**
             The shard's crate folders.
             */
            const folders = [
              'package/a/core-rust',
              aloneFolder,
              'package/c/core-rust',
            ];
            /**
             What started and ended, in order.
             */
            const events: string[] = [];
            /**
             How many crates run at once now.
             */
            let active = 0;
            /**
             The most crates running at once.
             */
            let mostActive = 0;
            /**
             What became of each crate.
             */
            const outcomes = await testCrates({
              folders,
              cwd: '/nowhere',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              fetch: async function fetch() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              needs: [
                {
                  folder: aloneFolder,
                  needs: ['runs-alone',],
                  reason: 'fixture',
                },
              ],
              runTest: async function runTest({ folder, },) {
                active += 1;
                mostActive = Math.max(mostActive, active,);
                events.push(`start ${folder}`,);
                if ((folder === aloneFolder) && (active !== 1)) {
                  throw new Error(`${folder} ran beside ${String(active - 1,)} crate(s)`,);
                }
                await new Promise<void>(function wait(resolve) {
                  setTimeout(resolve, folder === folders[0] ? 30 : 10,);
                },);
                active -= 1;
                events.push(`end ${folder}`,);
                return {
                  status: 0,
                  output: PASSING,
                };
              },
              print: function quiet() {},
              printError: function quiet() {},
            },);
            expect(mostActive,).toBe(2,);
            expect(events,).toEqual([
              `start ${folders[0]}`,
              `start ${folders[2]}`,
              `end ${folders[2]}`,
              `end ${folders[0]}`,
              `start ${aloneFolder}`,
              `end ${aloneFolder}`,
            ],);
            expect(outcomes.map(function folderOf(outcome,) {
              return outcome.folder;
            },),).toEqual(folders,);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toEqual([
              'passed',
              'passed',
              'passed',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: startOrderOf.name,
      children: [
        it({
          name: 'starts the crate with the longest listed time first and the crates that run alone last',
          fn: async () => {
            /**
             Every crate with a listed time, the shortest first.
             */
            const byTime = Object.entries(CRATE_TEST_MILLISECONDS,)
              .toSorted(function shorterFirst(
                [, left,],
                [, right,],
              ) {
                return left - right;
              },)
              .map(function folderOf([folder,],) {
                return folder;
              },);
            /**
             The crate with the longest listed time, which runs alone here.
             */
            const longest = byTime.at(-1,) ?? '';
            /**
             The needs data that makes it run alone.
             */
            const needs = [
              {
                folder: longest,
                needs: ['runs-alone',],
                reason: 'fixture',
              },
            ];
            /**
             The listed times in the order the crates start.
             */
            const startedTimes = startOrderOf({
              folders: byTime,
              needs: [],
            },)
              .map(function timeOf(folder,) {
                return CRATE_TEST_MILLISECONDS[folder];
              },);
            /**
             Every listed time, the longest first.
             */
            const longestFirst = Object.values(CRATE_TEST_MILLISECONDS,)
              .toSorted(function longerFirst(
                left,
                right,
              ) {
                return right - left;
              },);
            expect(startedTimes,).toEqual(longestFirst,);
            /**
             The crate that starts last when the longest one runs alone.
             */
            const last = startOrderOf({
              folders: byTime,
              needs,
            },)
              .at(-1,);
            expect(last,).toBe(longest,);
          },
        },),
      ],
    },),
    describe({
      name: prerequisiteTasksOf.name,
      children: [
        it({
          name: 'leaves the tasks out in the job that builds the crate on the runner, and nowhere else',
          fn: async () => {
            /**
             A task that only prepares a container image.
             */
            const tasks = ['//package/a/core-rust:image',];
            /**
             A crate one job builds on the runner itself.
             */
            const prerequisite = {
              present: true,
              value: {
                tasks,
                limitMilliseconds: 1,
                hostBuildJobs: ['rust-lint', 'rust-tests',],
              },
            } as const;
            expect(prerequisiteTasksOf({
              prerequisite,
              job: 'rust-tests',
            },),).toEqual([],);
            expect(prerequisiteTasksOf({
              prerequisite,
              job: 'rust-lint',
            },),).toEqual([],);
            expect(prerequisiteTasksOf({
              prerequisite,
              job: 'tests',
            },),).toEqual(tasks,);
            expect(prerequisiteTasksOf({
              prerequisite: {
                present: true,
                value: {
                  tasks,
                  limitMilliseconds: 1,
                },
              },
              job: '',
            },),).toEqual(tasks,);
            expect(prerequisiteTasksOf({
              prerequisite: { present: false, },
              job: 'rust-tests',
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: crateLegNeedsOf.name,
      children: [
        it({
          name: 'gives a leg the test runner, the Ubuntu packages of its crates\' compile and what their tests need beyond that',
          fn: async () => {
            /**
             The needs of a leg holding a crate of the compile list and a crate with a need of its own.
             */
            const needs = crateLegNeedsOf({
              folders: [
                'package/ide/app',
                'package/music-player/desktop-app',
              ],
              needs: [
                {
                  folder: 'package/ide/app',
                  needs: [
                    'tool:zig',
                    'apt:libwayland-dev',
                    'crates:package/a/core-rust',
                  ],
                  reason: 'fixture',
                },
              ],
            },);
            expect(needs.tools,).toEqual([
              'nextest',
              'zig',
            ],);
            expect(needs.libraries,).toContain('libpipewire-0.3-dev',);
            expect(needs.libraries,).toContain('libfontconfig-dev',);
            expect(needs.libraries,).toContain('libwayland-dev',);
            expect(needs.userManager,).toBe(false,);
            expect(needs.firefox,).toBe(false,);
          },
        },),
        it({
          name: 'names Firefox as a need of a leg whose crate needs it',
          fn: async () => {
            /**
             What a leg of the crate that starts Firefox needs.
             */
            const needs = crateLegNeedsOf({ folders: ['package/nested-wayland-session/cli',], },);
            expect(needs.firefox,).toBe(true,);
            expect(needs.libraries,).toContain('orca',);
            expect(needs.libraries,).toContain('wl-clipboard',);
          },
        },),
      ],
    },),
  ],
},);
