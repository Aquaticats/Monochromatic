/**
 Cases for the machine plan: a stopped task and an unmeasured crate that was stopped, the run of 52285001172, and a run
 where nothing is near its limit.

 The selected crates and the stopped line are fixtures copied from the plan's log of run 52285001172 and the job
 `Rust crate tests (1/1)` of that run.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  MEASURED_TIME_STOPPED_WORD,
  PART_LIMIT_MILLISECONDS,
  planMachinesOf,
  reportMeasuredTime,
  RUST_JOB_PREREQUISITES,
  rustTestsEndsOf,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import {
  CHECK_CATALOGUE,
  testCrates,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import {
  renewedMeasuredTimeFiles,
  stoppedMeasurementsOfLog,
} from '../dist/final/node/testing.mjs';

/**
 The 27 crates the plan log of run 52285001172 says `check rust-tests: starts: tests 27 package(s)` for.
 */
const RUN_52285001172_PACKAGES = [
  'package/agent-wall/cli',
  'package/browser-selector/desktop-app',
  'package/chromapm/cli',
  'package/disk-stored-names/core-rust',
  'package/fix-packages-after-copying-a-folder/core-rust',
  'package/forbidden-strings/cli',
  'package/fy/cli-rust',
  'package/git-policy/cli',
  'package/git-policy/cli.bench',
  'package/git-policy/cli.container-tests',
  'package/git-policy/cli.e2e',
  'package/git-policy/cli.fuzz',
  'package/git-policy/cli.mutation',
  'package/ide/app',
  'package/linter/monochromatic-lint',
  'package/music-player/desktop-app',
  'package/mutation-test/cli-cargo-mutants',
  'package/nearest-vectors/core-rust',
  'package/nested-wayland-session/cli',
  'package/nested-wayland-session/starting-a-program-in-a-test-rust',
  'package/podman-shadow/cli',
  'package/search-shadow/cli',
  'package/starting-and-watching-programs/core-rust',
  'package/system-monitor/app',
  'package/system-monitor/core-rust',
  'package/wg/cli-quicker-exempt',
  'package/zfs/request-to-openzfs-kernel-device',
].join(' ',);

/**
 The stopped task line from the job `Rust crate tests (1/1)` of run 52285001172.
 */
const STOPPED_TASK_LOG_LINE = 'package/git-policy/cli is red: its test task was stopped after running for 1200 s';

/**
 The Rust tests check's catalogue entry.
 */
const RUST_TESTS_CHECK = (function findRustTests() {
  const found = CHECK_CATALOGUE.find(function isRustTests(check,) {
    return check.id === 'rust-tests';
  },);
  if (found === undefined) throw new Error('the catalogue has no rust-tests check',);
  return found;
}());

/**
 The Rust lint check's catalogue entry.
 */
const RUST_LINT_CHECK = (function findRustLint() {
  const found = CHECK_CATALOGUE.find(function isRustLint(check,) {
    return check.id === 'rust-lint';
  },);
  if (found === undefined) throw new Error('the catalogue has no rust-lint check',);
  return found;
}());

/**
 The four checks' answers when one task was stopped at its limit.

 `recorded` says whether the stopped task is known, as the list records it after renewal.
 */
function planInputOf({
  packages,
  runnerName = 'nsc-runner-1',
}: {
  readonly packages: string;
  readonly runnerName?: string;
},) {
  return {
    decisions: [{
      id: 'rust-tests',
      run: true,
      start: 'whole-tree',
      reason: 'tests selected crates',
      record: 'never' as const,
      fail: false,
      packages,
    },],
    checks: [RUST_TESTS_CHECK,],
    pending: [{
      decisionIndex: 0,
      checkId: 'rust-tests',
      matrixOf: function matrixOf({ takesNamespaceMachine, }: { readonly takesNamespaceMachine: boolean; },): string {
        return JSON.stringify([{
          shard: 1,
          shards: 1,
          ...(takesNamespaceMachine ? { namespace: true, } : {}),
        },],);
      },
    },],
    runnerName,
    machines: 'github',
  };
}

/**
 One renewed list's value of one item.

 @param item - the item in the renewed Rust tests list

 @param logs - the job logs the renewal reads

 @param currentText - the list's text before renewal

 @returns the renewed value, or nothing when the list did not change

 */
async function renewedRustTestsValueOf({
  item,
  logs,
  currentText,
}: {
  readonly item: string;
  readonly logs: readonly string[];
  readonly currentText: string;
},): Promise<number | 'no-renewed-list'> {
  const files = await renewedMeasuredTimeFiles({
    logs,
    pathExists: async function exists() {
      return true;
    },
    readText: async function read(path: string,) {
      return path.endsWith('ci-push-checks-rust-tests-times.data.json') ? currentText : '{}';
    },
  },);
  const renewed = files.find(function isRustTests(entry,) {
    return entry.path.endsWith('ci-push-checks-rust-tests-times.data.json',);
  },);
  if (renewed === undefined) return 'no-renewed-list';
  const table = JSON.parse(renewed.text,) as Record<string, number>;
  return table[item] ?? 'no-renewed-list';
}

await describe({
  name: 'the push-checks machine plan',
  children: [
    it({
      name: 'moves rust-tests to Namespace for the run 52285001172 crates when the stopped task is recorded',
      fn: async () => {
        const ends = rustTestsEndsOf({
          packages: RUN_52285001172_PACKAGES,
          canTakeNamespace: true,
        },);
        expect(ends.overTaskLimit,).toBe(true,);
        const planned = await planMachinesOf(planInputOf({ packages: RUN_52285001172_PACKAGES, },),);
        expect(planned.log,).toContain('moved: rust-tests',);
        const matrix = JSON.parse(planned.decisions[0]?.matrix ?? '[]',) as readonly { readonly namespace?: boolean; }[];
        expect(matrix[0]?.namespace,).toBe(true,);
      },
    },),
    it({
      name: 'records a stopped task as longer than its limit instead of no time',
      fn: async () => {
        expect(STOPPED_TASK_LOG_LINE,).toContain('stopped after running for 1200 s',);
        const printed: string[] = [];
        const originalLog = console.log;
        {
          using restoreConsole = {
            [Symbol.dispose]: function restore(): void {
              console.log = originalLog;
            },
          };
          console.log = function take(line: string,) {
            printed.push(line,);
          };
          reportMeasuredTime({
            list: 'rust-tests',
            item: 'package/git-policy/cli',
            milliseconds: PART_LIMIT_MILLISECONDS,
            listedMilliseconds: 846_986,
            passed: false,
            stoppedAtMilliseconds: PART_LIMIT_MILLISECONDS,
          },);
        }
        expect(printed,).toStrictEqual([`measured-time rust-tests package/git-policy/cli ${String(PART_LIMIT_MILLISECONDS,)} ${MEASURED_TIME_STOPPED_WORD}`,],);
        const stopped = stoppedMeasurementsOfLog({ text: printed.join('\n',), },);
        expect(stopped.get('rust-tests',)?.get('package/git-policy/cli',),).toBe(PART_LIMIT_MILLISECONDS,);
        const renewed = await renewedRustTestsValueOf({
          item: 'package/git-policy/cli',
          logs: [printed.join('\n',),],
          currentText: '{"package/git-policy/cli": 846986}',
        },);
        expect(renewed,).toBe(PART_LIMIT_MILLISECONDS + 1,);
      },
    },),
    it({
      name: 'records an unmeasured crate stopped at its limit as longer than the limit, not as no time',
      fn: async () => {
        const line = `measured-time rust-tests package/agent-wall/cli ${String(PART_LIMIT_MILLISECONDS,)} ${MEASURED_TIME_STOPPED_WORD}`;
        const renewed = await renewedRustTestsValueOf({
          item: 'package/agent-wall/cli',
          logs: [line,],
          currentText: '{"package/other/core-rust": 1000}',
        },);
        expect(renewed,).toBe(PART_LIMIT_MILLISECONDS + 1,);
      },
    },),
    it({
      name: 'leaves a stopped entry alone for a Namespace leg log and clears it for a GitHub pass inside the limit',
      fn: async () => {
        const printed: string[] = [];
        const originalLog = console.log;
        {
          using restoreConsole = {
            [Symbol.dispose]: function restore(): void {
              console.log = originalLog;
            },
          };
          console.log = function take(line: string,) {
            printed.push(line,);
          };
          reportMeasuredTime({
            list: 'rust-tests',
            item: 'package/git-policy/cli',
            milliseconds: 400_000,
            listedMilliseconds: PART_LIMIT_MILLISECONDS + 1,
            passed: true,
            runnerName: 'nsc-runner-1',
          },);
        }
        const namespaceLog = printed.join('\n',);
        expect(namespaceLog,).toContain(' namespace',);
        const currentText = JSON.stringify({ 'package/git-policy/cli': PART_LIMIT_MILLISECONDS + 1, },);
        const unchanged = await renewedMeasuredTimeFiles({
          logs: [namespaceLog,],
          pathExists: async function exists() {
            return true;
          },
          readText: async function read(path: string,) {
            return path.endsWith('ci-push-checks-rust-tests-times.data.json',) ? currentText : '{}';
          },
        },);
        expect(unchanged,).toStrictEqual([],);
        const renewed = await renewedRustTestsValueOf({
          item: 'package/git-policy/cli',
          logs: ['measured-time rust-tests package/git-policy/cli 400000',],
          currentText,
        },);
        expect(renewed,).toBe(400_000,);
      },
    },),
    it({
      name: 'gives the wrapper a GitHub-only longer task limit where no Namespace machine can be taken',
      fn: async () => {
        const limits: { readonly limitMilliseconds?: number }[] = [];
        async function askLimit(runnerName: string,): Promise<void> {
          await testCrates({
            folders: ['package/git-policy/cli',],
            cwd: '/nowhere',
            runnerName,
            prerequisites: RUST_JOB_PREREQUISITES,
            fetch: async function fetch() {
              return { status: 0, stdout: '', stderr: '', };
            },
            runNeeded: async function runNeeded() {
              return { status: 0, output: '', };
            },
            runTest: async function runTest({ limitMilliseconds, },) {
              limits.push(limitMilliseconds === undefined ? {} : { limitMilliseconds, },);
              return {
                status: 0,
                output: '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped',
              };
            },
            print: function quiet() {},
            printError: function quiet() {},
          },);
        }
        await askLimit('GitHub Actions 1000000001',);
        await askLimit('nsc-runner-1',);
        expect(limits,).toStrictEqual([
          { limitMilliseconds: RUST_JOB_PREREQUISITES['package/git-policy/cli']?.limitMilliseconds, },
          {},
        ],);
        const planned = await planMachinesOf(planInputOf({
          packages: 'package/git-policy/cli',
          runnerName: 'GitHub Actions 1000000001',
        },),);
        expect(planned.log,).not.toContain('moved: rust-tests',);
      },
    },),
    it({
      name: 'moves rust-tests for the real measured time of package/ide/app in run 52367863690 and names its source',
      fn: async () => {
        const packages = 'package/ide/app';
        const planned = await planMachinesOf({
          decisions: [
            { id: 'rust-tests', run: true, start: 'whole-tree', reason: 'tests selected crates', record: 'never', fail: false, packages, },
            { id: 'rust-lint', run: true, start: 'whole-tree', reason: 'lints selected crates', record: 'never', fail: false, packages, },
          ],
          checks: [RUST_TESTS_CHECK, RUST_LINT_CHECK,],
          pending: [0, 1,].map(function pendingAt(decisionIndex: number,) {
            return {
              decisionIndex,
              checkId: decisionIndex === 0 ? 'rust-tests' : 'rust-lint',
              matrixOf: function matrixOf({ takesNamespaceMachine, }: { readonly takesNamespaceMachine: boolean; },): string {
                return JSON.stringify([{
                  shard: 1,
                  shards: 1,
                  ...(takesNamespaceMachine ? { namespace: true, } : {}),
                },],);
              },
            };
          },),
          runnerName: 'nsc-runner-1',
          machines: 'github',
        },);
        expect(planned.log,).toContain('rust-tests',);
        expect(planned.log,).not.toContain('moved: none',);
        expect(planned.log,).toContain('1498.3 s',);
        expect(planned.log,).toContain('52367863690',);
        expect(planned.log,).toContain('GitHub',);
        expect(planned.log,).toContain('Namespace',);
        const rustTestsMatrix = JSON.parse(planned.decisions[0]?.matrix ?? '[]',) as readonly { readonly namespace?: boolean; }[];
        expect(rustTestsMatrix[0]?.namespace,).toBe(true,);
        const rustLintMatrix = JSON.parse(planned.decisions[1]?.matrix ?? '[]',) as readonly { readonly namespace?: boolean; }[];
        expect(rustLintMatrix[0]?.namespace,).toBeUndefined();
        const unmeasured = await planMachinesOf(planInputOf({ packages: 'package/no-measure/core-rust', },),);
        expect(unmeasured.log,).toContain('assumed',);
        expect(unmeasured.log,).toContain('no measured time',);
      },
    },),
    it({
      name: 'leaves a run with nothing near its limit on the machines it has today',
      fn: async () => {
        const ends = rustTestsEndsOf({
          packages: 'package/disk-stored-names/core-rust',
          canTakeNamespace: true,
        },);
        expect(ends.overTaskLimit,).toBe(false,);
        const planned = await planMachinesOf(planInputOf({ packages: 'package/disk-stored-names/core-rust', },),);
        expect(planned.log,).toContain('moved: none',);
        const matrix = JSON.parse(planned.decisions[0]?.matrix ?? '[]',) as readonly { readonly namespace?: boolean; }[];
        expect(matrix[0]?.namespace,).toBeUndefined();
      },
    },),
  ],
},);
