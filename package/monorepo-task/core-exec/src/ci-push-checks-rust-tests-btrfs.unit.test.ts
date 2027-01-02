/**
 Cases for the tests the Rust tests check runs again on a mounted Btrfs image: which passing tests it picks out of a
 nextest log, the filter that runs just those, and what a red one or a missing image leaves.

 The passing log is the transcript of `cargo nextest run --success-output=final` in
 `doc/troubleshooting/nextest-hides-a-passing-tests-output.md`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  btrfsControlFilterOf,
  btrfsSkippedTestsOf,
  withBtrfsControlsOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

//region Captured output

/**
 The transcript of a two-test probe crate under `cargo nextest run --success-output=final`, from
 `doc/troubleshooting/nextest-hides-a-passing-tests-output.md`.
 */
const SKIPPED_AND_PLAIN = [
  '        PASS [   0.006s] (1/2) probe prints_and_passes',
  '  stdout ───',
  '',
  '    running 1 test',
  '    test prints_and_passes ... ok',
  '',
  '    test result: ok. 1 passed; 0 failed; 0 ignored; 1 measured; 1 filtered out; finished in 0.00s',
  '',
  '  stderr ───',
  '    BTRFS CONTROL NOT RUN: probe-control (fixture root /x is on Overlayfs)',
  '        PASS [   0.006s] (2/2) probe says_nothing',
  '     Summary [   0.012s] 2 tests run: 2 passed, 0 skipped',
].join('\n',);

/**
 The line the wrapper's fault-trace control prints where its fixture root shares no data blocks between files, built as
 `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fault_trace_tests.rs:2349`
 prints it.
 */
const NO_SHARED_DATA_BLOCKS =
  '    skipped: the fixture root /x is on a file system that shares no data blocks between files, so the copy flow clones nothing and makes no ioctl';

/**
 A passing test that printed the fault-trace control's skip line, in the captured status-line layout above.
 */
const FAULT_TRACE_SKIPPED = [
  '        PASS [   0.010s] (1/1) monochromatic-git-policy-cli fault_trace::a_copy_control',
  '  stderr ───',
  NO_SHARED_DATA_BLOCKS,
  '     Summary [   0.011s] 1 test run: 1 passed, 0 skipped',
].join('\n',);

/**
 The passing summary line of a green nextest run, from the captured output of
 `package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-run.unit.test.ts`.
 */
const ONE_TEST_RUN = '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped';

/**
 The passing summary line of a green nextest run of two tests, in the same captured form.
 */
const TWO_TESTS_RUN = '     Summary [   0.012s] 2 tests run: 2 passed, 0 skipped';

/**
 The passing summary line of a nextest run that ran no test, from the captured output of
 `package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-run.unit.test.ts`.
 */
const NO_TEST_RUN = '     Summary [   0.000s] 0 tests run: 0 passed, 1 skipped';

/**
 A failing nextest status line of a test that panicked, from the captured output of
 `package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-run.unit.test.ts`.
 */
const FAILING_TEST = [
  '        FAIL [   0.015s] (1/1) nextest-fixture tests::holds',
  '  stderr ───',
  '',
  '    thread \'tests::holds\' (2206799) panicked at src/lib.rs:5:9:',
  '    assertion `left == right` failed: broken on purpose',
].join('\n',);

//endregion Captured output

//region Stand-ins

/**
 A call one of the stand-ins recorded.
 */
type RecordedCall = string;

/**
 The stand-ins for the Btrfs image and the filtered run.
 */
function standInsOf({
  root = '/btrfs-fixture',
  reason = 'mkfs.btrfs ended with exit status 1: no such device',
  second = {
    status: 0,
    output: TWO_TESTS_RUN,
  },
  calls = [],
}: {
  readonly root?: string;
  readonly reason?: string;
  readonly second?: {
    readonly status: number;
    readonly output: string;
  };
  readonly calls?: RecordedCall[];
}): {
  readonly calls: RecordedCall[];
  readonly prepare: (request: { readonly cwd: string; }) => Promise<{ readonly root: string; } | { readonly reason: string; }>;
  readonly run: (request: {
    readonly folder: string;
    readonly cwd: string;
    readonly root: string;
    readonly names: readonly string[];
    readonly write?: (text: string,) => void;
  },) => Promise<{ readonly status: number; readonly output: string; }>;
} {
  return {
    calls,
    prepare: async function prepare({ cwd, }: { readonly cwd: string; },) {
      calls.push(`prepare ${cwd}`,);
      return reason === '' ? { root, } : { reason, };
    },
    run: async function run({
      folder,
      cwd,
      root: mounted,
      names,
    }: {
      readonly folder: string;
      readonly cwd: string;
      readonly root: string;
      readonly names: readonly string[];
      readonly write?: (text: string,) => void;
    },) {
      calls.push(`run ${folder} ${cwd} ${mounted} ${names.join(',')}`,);
      return second;
    },
  };
}

//endregion Stand-ins

await describe({
  name: '',
  children: [
    describe({
      name: btrfsSkippedTestsOf.name,
      children: [
        it({
          name: 'picks the passing test whose output printed BTRFS CONTROL NOT RUN',
          fn: async () => {
            expect(btrfsSkippedTestsOf({ output: SKIPPED_AND_PLAIN, },),).toEqual(['prints_and_passes',],);
          },
        },),
        it({
          name: 'picks the passing test whose output printed the fault-trace control\'s skip line',
          fn: async () => {
            expect(btrfsSkippedTestsOf({ output: FAULT_TRACE_SKIPPED, },),).toEqual(['fault_trace::a_copy_control',],);
          },
        },),
        it({
          name: 'picks nothing from a run that skipped none, or from a skip line no test status line precedes',
          fn: async () => {
            expect(btrfsSkippedTestsOf({ output: '        PASS [   0.006s] (1/1) probe plain\n     Summary [   0.012s] 1 test run: 1 passed, 0 skipped', },),).toEqual([],);
            expect(btrfsSkippedTestsOf({
              output: [
                '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped',
                '    BTRFS CONTROL NOT RUN: a-probe-at-the-boundary (fixture root /x is on Overlayfs)',
              ].join('\n',),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'picks a test once when its status line and its output appear twice, and again after another test',
          fn: async () => {
            expect(btrfsSkippedTestsOf({
              output: [
                '        PASS [   0.006s] (1/2) probe first',
                '        PASS [   0.006s] (2/2) probe second',
                '  stderr ───',
                '    BTRFS CONTROL NOT RUN: second-control (fixture root /x is on Overlayfs)',
                '     Summary [   0.012s] 2 tests run: 2 passed, 0 skipped',
                '        PASS [   0.006s] (1/2) probe first',
                '  stderr ───',
                '    BTRFS CONTROL NOT RUN: first-control (fixture root /x is on Overlayfs)',
              ].join('\n',),
            },),).toEqual([
              'second',
              'first',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: btrfsControlFilterOf.name,
      children: [
        it({
          name: 'selects exactly the named tests, as the rented try\'s guest script does',
          fn: async () => {
            expect(btrfsControlFilterOf({ names: ['a::b', 'c::d',], },),).toBe('test(/^(a::b|c::d)$/)',);
          },
        },),
      ],
    },),
    describe({
      name: withBtrfsControlsOf.name,
      children: [
        it({
          name: 'leaves a green run with no skipped test alone and mounts nothing',
          fn: async () => {
            const { calls, prepare, run, } = standInsOf({},);
            const firstRun = {
              status: 0,
              output: '        PASS [   0.006s] (1/1) probe plain\n     Summary [   0.012s] 1 test run: 1 passed, 0 skipped',
            };
            const result = await withBtrfsControlsOf({
              folder: 'package/a/core-rust',
              cwd: '/checkout',
              firstRun,
              write: function quiet() {},
              prepare,
              run,
            },);
            expect(result,).toBe(firstRun,);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'leaves a red first run alone and mounts nothing',
          fn: async () => {
            const { calls, prepare, run, } = standInsOf({},);
            const firstRun = {
              status: 100,
              output: `${SKIPPED_AND_PLAIN}\n${FAILING_TEST}`,
            };
            const result = await withBtrfsControlsOf({
              folder: 'package/a/core-rust',
              cwd: '/checkout',
              firstRun,
              write: function quiet() {},
              prepare,
              run,
            },);
            expect(result,).toBe(firstRun,);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'is red and names the count when the btrfs image cannot be made',
          fn: async () => {
            const { prepare, run, } = standInsOf({
              reason: 'mkfs.btrfs ended with exit status 1: no such device',
            },);
            const result = await withBtrfsControlsOf({
              folder: 'package/a/core-rust',
              cwd: '/checkout',
              firstRun: {
                status: 0,
                output: SKIPPED_AND_PLAIN,
              },
              write: function quiet() {},
              prepare,
              run,
            },);
            expect(result.status,).toBe(1,);
            expect(result.output,).toContain('Error: 1 tests skipped for want of Btrfs were left out: mkfs.btrfs ended with exit status 1: no such device',);
            expect(result.output,).toContain(SKIPPED_AND_PLAIN,);
          },
        },),
        it({
          name: 'runs the skipped tests again on the image and passes when their count agrees',
          fn: async () => {
            const { calls, prepare, run, } = standInsOf({
              root: '/btrfs-fixture',
              reason: '',
              second: {
                status: 0,
                output: [
                  '        PASS [   8.367s] (1/1) monochromatic-git-policy-cli prints_and_passes',
                  ONE_TEST_RUN,
                ].join('\n',),
              },
            },);
            const printed: string[] = [];
            const result = await withBtrfsControlsOf({
              folder: 'package/git-policy/cli',
              cwd: '/checkout',
              firstRun: {
                status: 0,
                output: SKIPPED_AND_PLAIN,
              },
              write: function record(text: string,): void {
                printed.push(text,);
              },
              prepare,
              run: async function runWithCount(request,) {
                return {
                  ...await run(request,),
                  output: [
                    '        PASS [   8.367s] (1/1) monochromatic-git-policy-cli prints_and_passes',
                    ONE_TEST_RUN,
                  ].join('\n',),
                };
              },
            },);
            expect(result.status,).toBe(0,);
            expect(result.output,).toContain(SKIPPED_AND_PLAIN,);
            expect(result.output,).toContain('        PASS [   8.367s] (1/1) monochromatic-git-policy-cli prints_and_passes',);
            expect(calls,).toEqual([
              'prepare /checkout',
              'run package/git-policy/cli /checkout /btrfs-fixture prints_and_passes',
            ],);
            expect(printed.join('',),).toContain('Running 1 tests that skipped for want of Btrfs again on /btrfs-fixture',);
          },
        },),
        it({
          name: 'is red with the second run\'s status when a control fails on Btrfs',
          fn: async () => {
            const { prepare, run, } = standInsOf({
              reason: '',
              second: {
                status: 100,
                output: `${FAILING_TEST}\n${ONE_TEST_RUN}`,
              },
            },);
            const result = await withBtrfsControlsOf({
              folder: 'package/git-policy/cli',
              cwd: '/checkout',
              firstRun: {
                status: 0,
                output: SKIPPED_AND_PLAIN,
              },
              write: function quiet() {},
              prepare,
              run,
            },);
            expect(result.status,).toBe(100,);
            expect(result.output,).toContain(FAILING_TEST,);
            expect(result.output,).toContain(SKIPPED_AND_PLAIN,);
          },
        },),
        it({
          name: 'is red when the filtered run passes but runs another count than was skipped, or no test at all',
          fn: async () => {
            const { prepare, run, } = standInsOf({
              reason: '',
              second: {
                status: 0,
                output: TWO_TESTS_RUN,
              },
            },);
            const fewer = await withBtrfsControlsOf({
              folder: 'package/git-policy/cli',
              cwd: '/checkout',
              firstRun: {
                status: 0,
                output: SKIPPED_AND_PLAIN,
              },
              write: function quiet() {},
              prepare,
              run,
            },);
            expect(fewer.status,).toBe(1,);
            expect(fewer.output,).toContain('Error: 1 tests skipped for want of Btrfs and 2 ran on it',);
            const none = await withBtrfsControlsOf({
              folder: 'package/git-policy/cli',
              cwd: '/checkout',
              firstRun: {
                status: 0,
                output: SKIPPED_AND_PLAIN,
              },
              write: function quiet() {},
              prepare,
              run: async function runNothing() {
                return {
                  status: 0,
                  output: NO_TEST_RUN,
                };
              },
            },);
            expect(none.status,).toBe(1,);
            expect(none.output,).toContain('Error: a nextest run of its test task ran no test',);
          },
        },),
      ],
    },),
  ],
},);
