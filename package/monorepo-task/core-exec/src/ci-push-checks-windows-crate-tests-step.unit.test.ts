/**
 Cases for running the Windows crate tests: what is read out of nextest's report, and the job's test step run as a
 subprocess with stand-ins for `cargo`, `netsh.exe`, `sc.exe` and `powershell.exe`.

 The two nextest reports below were captured on 2026-12-24 from `cargo nextest run --color=never --no-fail-fast
 --no-tests=fail` of cargo-nextest 0.9.154 on a crate made for the capture, which holds one passing, one failing and one
 ignored test: the first from the whole crate, the second with a filter no test matches.

 @module
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  crateOutcomeOf,
  MEASURED_TIMES_NEXTEST_CONFIG,
  NEXTEST_ARGUMENTS,
  nextestSummaryOf,
  notPassedTestsOf,
} from '../dist/final/node/ci-push-checks-windows-crate-tests-testing.mjs';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The captured report of a run with one passing, one failing and one ignored test, which ended with status 100.
 */
const ONE_FAILED_REPORT = `    Finished \`test\` profile [unoptimized + partial debuginfo] target(s) in 0.03s
────────────
 Nextest run ID 2cae5556-0d0f-47b1-adac-c3e14fb87bf2 with nextest profile: default
    Starting 2 tests across 1 binary (1 test skipped)
        PASS [   0.006s] (1/2) nextest-output-probe tests::passes_and_prints
  stdout ───

    running 1 test
    folder_removal_266_rules_by_name total_ms=12.345
    test tests::passes_and_prints ... ok

    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s


        FAIL [   0.013s] (2/2) nextest-output-probe tests::fails_on_purpose
  stdout ───

    running 1 test
    test tests::fails_on_purpose ... FAILED

    failures:

    failures:
        tests::fails_on_purpose

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s

  stderr ───

    thread 'tests::fails_on_purpose' (2392390) panicked at src/lib.rs:10:9:
    assertion \`left == right\` failed: a failure made for the capture
      left: 1
     right: 2
    note: run with \`RUST_BACKTRACE=1\` environment variable to display a backtrace

────────────
     Summary [   0.015s] 2 tests run: 1 passed, 1 failed, 1 skipped
        FAIL [   0.013s] (2/2) nextest-output-probe tests::fails_on_purpose
error: test run failed
`;

/**
 The captured report of a run that found no test, which ended with status 4.
 */
const NO_TEST_REPORT = `    Finished \`test\` profile [unoptimized + partial debuginfo] target(s) in 0.01s
────────────
 Nextest run ID f4ba433a-00c4-49b4-866e-57acfcb7fbab with nextest profile: default
    Starting 0 tests across 1 binary (3 tests skipped)
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 3 skipped
error: no tests to run
`;

/**
 A stand-in for the report of a run whose every test passed, in the form of the captured ones.
 */
const ALL_PASSED_REPORT = `────────────
     Summary [   0.020s] 3 tests run: 3 passed, 0 skipped
`;

/**
 The job's test step program.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-windows-crate-tests-changed.ts',
);

/**
 The first stand-in crate folder.
 */
const FIRST = 'package/windows-firewall/first';
/**
 The second stand-in crate folder.
 */
const SECOND = 'package/windows-firewall/second';

/**
 One stand-in program that records how it was started, then runs a body.

 @param name - the name it records itself under

 @param body - Node source run after the record

 @returns the program's source

 @example
 ```ts
 standIn({ name: 'sc.exe', body: '' });
 ```
 */
function standIn({
  name,
  body,
}: {
  readonly name: string;
  readonly body: string;
},): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'calls.jsonl'), JSON.stringify({
  program: '${name}',
  args,
  folder: path.basename(process.cwd()),
  target: process.env.CARGO_TARGET_DIR ?? '',
  incremental: process.env.CARGO_INCREMENTAL ?? '',
  debug: process.env.CARGO_PROFILE_DEV_DEBUG ?? '',
  modules: process.env.PSModulePath ?? '',
}) + '\\n');
${body}
`;
}

/**
 The stand-in `cargo`: a fetch succeeds, and a test run prints the report and ends with the status the case gave the
 crate folder it runs in.
 */
const STAND_IN_CARGO = standIn({
  name: 'cargo',
  body: `
if (args[0] === 'fetch') process.exit(0);
const answer = JSON.parse(process.env.STAND_IN_NEXTEST)[path.basename(process.cwd())];
process.stderr.write(answer.report);
process.exitCode = answer.status;
`,
},);

/**
 One call a stand-in recorded.
 */
type Call = {
  readonly program: string;
  readonly args: readonly string[];
  readonly folder: string;
  readonly target: string;
  readonly incremental: string;
  readonly debug: string;
  readonly modules: string;
};

/**
 The job's test step run over some crates, with what each crate's test run answers.

 @param packages - the plan's crate list

 @param answers - each crate folder's name with the report and status of its test run

 @returns what the step left, the calls its programs got and the settings file it gave nextest

 @example
 ```ts
 await runStep({ packages: FIRST, answers: { first: { report: ALL_PASSED_REPORT, status: 0 } } });
 ```
 */
async function runStep({
  packages,
  answers,
  switchesFirewallOn = true,
}: {
  readonly packages: string;
  readonly answers: Readonly<Record<string, {
    readonly report: string;
    readonly status: number;
  }>>;
  readonly switchesFirewallOn?: boolean;
},): Promise<{
  readonly run: StepRun;
  readonly calls: readonly Call[];
  readonly config: string;
}> {
  await using fixture = await createStepFixture();
  await Promise.all([
    FIRST,
    SECOND,
  ].map(async function make(folder: string,) {
    await mkdir(
      join(
        fixture.checkout,
        folder,
      ),
      { recursive: true, },
    );
  },),);
  await Promise.all([
    fixture.writeProgram({
      name: 'cargo',
      source: STAND_IN_CARGO,
    },),
    ...[
      'netsh.exe',
      'sc.exe',
      'powershell.exe',
    ].map(async function write(name: string,) {
      await fixture.writeProgram({
        name,
        source: standIn({
          name,
          body: '',
        },),
      },);
    },),
  ],);
  /**
   What the step left.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      PACKAGES: packages,
      STAND_IN_NEXTEST: JSON.stringify(answers,),
      // What a `pwsh` step would hand on.
      PSModulePath: String.raw`C:\program files\powershell\7\Modules`,
      ...(switchesFirewallOn ? { SWITCH_FIREWALL_ON: 'true', } : {}),
    },
  },);
  /**
   The record of the calls, one line each, or nothing when no program ran.
   */
  const recorded = await readOrEmpty(join(
    fixture.records,
    'calls.jsonl',
  ),);
  return {
    run,
    calls: recorded.split('\n',)
      .filter(function isLine(line: string,): boolean {
        return line !== '';
      },)
      .map(function parse(line: string,): Call {
        return JSON.parse(line,) as Call;
      },),
    config: await readOrEmpty(join(
      fixture.runnerTemp,
      'windows-crate-tests-nextest.toml',
    ),),
  };
}

/**
 A file's text, or an empty string when there is no such file.

 @param path - the file

 @returns its text

 @example
 ```ts
 await readOrEmpty('/nowhere');
 ```
 */
async function readOrEmpty(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return '';
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: nextestSummaryOf.name,
      children: [
        it({
          name: 'reads the summary line and how many tests ran, also of a run cut short and of one test',
          fn: async () => {
            expect(nextestSummaryOf(ONE_FAILED_REPORT,),).toStrictEqual({
              present: true,
              value: {
                line: 'Summary [   0.015s] 2 tests run: 1 passed, 1 failed, 1 skipped',
                ran: 2,
              },
            },);
            expect(nextestSummaryOf('     Summary [1s] 2/5 tests run: 1 passed, 1 failed',),).toStrictEqual({
              present: true,
              value: {
                line: 'Summary [1s] 2/5 tests run: 1 passed, 1 failed',
                ran: 2,
              },
            },);
            expect(nextestSummaryOf('     Summary [1s] 1 test run: 1 passed',),).toStrictEqual({
              present: true,
              value: {
                line: 'Summary [1s] 1 test run: 1 passed',
                ran: 1,
              },
            },);
            expect(nextestSummaryOf('error: could not compile `x`',),).toStrictEqual({ present: false, },);
          },
        },),
      ],
    },),
    describe({
      name: notPassedTestsOf.name,
      children: [
        it({
          name: 'names the tests listed after the summary, and no line that lists none',
          fn: async () => {
            expect(notPassedTestsOf(ONE_FAILED_REPORT,),)
              .toStrictEqual(['FAIL nextest-output-probe tests::fails_on_purpose',],);
            expect(notPassedTestsOf(NO_TEST_REPORT,),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: crateOutcomeOf.name,
      children: [
        it({
          name: 'is red for a run that found no test, whatever status it ended with',
          fn: async () => {
            expect(crateOutcomeOf({
              folder: FIRST,
              answer: {
                status: 0,
                stdout: '',
                stderr: NO_TEST_REPORT,
              },
            },).problem,).toBe('cargo nextest ran no test (status 0)',);
            expect(crateOutcomeOf({
              folder: FIRST,
              answer: {
                status: 4,
                stdout: '',
                stderr: NO_TEST_REPORT,
              },
            },).problem,).toBe('cargo nextest ran no test (status 4)',);
          },
        },),
        it({
          name: 'is red for a run that printed no summary, whatever status it ended with',
          fn: async () => {
            expect(crateOutcomeOf({
              folder: FIRST,
              answer: {
                status: 101,
                stdout: '',
                stderr: 'error: could not compile `x`',
              },
            },).problem,).toContain('printed no summary, so the tests did not build or start',);
            expect(crateOutcomeOf({
              folder: FIRST,
              answer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },).problem,).toBe('cargo nextest printed no summary line, so nothing says that a test ran',);
          },
        },),
        it({
          name: 'is green for a run of tests that ended with status 0, with its summary line',
          fn: async () => {
            expect(crateOutcomeOf({
              folder: FIRST,
              answer: {
                status: 0,
                stdout: '',
                stderr: ALL_PASSED_REPORT,
              },
            },),).toStrictEqual({
              folder: FIRST,
              summary: 'Summary [   0.020s] 3 tests run: 3 passed, 0 skipped',
              notPassed: [],
              problem: '',
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the test step program',
      children: [
        it({
          name: 'switches the firewall on between two prints of its state, then fetches and tests one crate after another',
          fn: async () => {
            const { run, calls, config, } = await runStep({
              packages: `${FIRST} ${SECOND}`,
              answers: {
                first: {
                  report: ALL_PASSED_REPORT,
                  status: 0,
                },
                second: {
                  report: ALL_PASSED_REPORT,
                  status: 0,
                },
              },
            },);
            expect(run.status,).toBe(0,);
            expect(calls.find(function isSwitch(call: Call,): boolean {
              return call.program === 'powershell.exe';
            },)?.args.at(-1,),).toBe('Set-NetFirewallProfile -All -Enabled True',);
            expect(run.githubOutput,).toBe('record-state=state=0\n',);
            expect(calls.map(function nameOf(call: Call,): string {
              return `${call.program} ${call.args[0] ?? ''} ${call.folder}`;
            },),).toStrictEqual([
              'netsh.exe advfirewall checkout',
              'netsh.exe advfirewall checkout',
              'sc.exe query checkout',
              'powershell.exe -NoProfile checkout',
              'netsh.exe advfirewall checkout',
              'netsh.exe advfirewall checkout',
              'sc.exe query checkout',
              'cargo fetch checkout',
              'cargo nextest first',
              'cargo fetch checkout',
              'cargo nextest second',
            ],);
            /**
             The first test run.
             */
            const tested = calls.find(function isTest(call: Call,): boolean {
              return call.args[0] === 'nextest';
            },);
            expect(tested?.args.slice(
              0,
              NEXTEST_ARGUMENTS.length,
            ),).toStrictEqual([...NEXTEST_ARGUMENTS,],);
            expect(tested?.args,).not.toContain('--run-ignored',);
            expect([tested?.incremental, tested?.debug,],).toStrictEqual(['0', '0',],);
            expect(tested?.target,).toContain('windows-crate-tests-target',);
            expect(config,).toBe(MEASURED_TIMES_NEXTEST_CONFIG,);
            expect(calls.filter(function inheritsModules(call: Call,): boolean {
              return call.modules !== '';
            },),).toStrictEqual([],);
            expect(run.stdout,).toContain(`${SECOND}: Summary [   0.020s] 3 tests run: 3 passed, 0 skipped`,);
            expect(run.githubSummary,).toContain(`- ${FIRST}: Summary [`,);
          },
        },),
        it({
          name: 'leaves the firewall alone when SWITCH_FIREWALL_ON is unset, and still fetches and tests each crate',
          fn: async () => {
            const { run, calls, config, } = await runStep({
              packages: `${FIRST} ${SECOND}`,
              answers: {
                first: {
                  report: ALL_PASSED_REPORT,
                  status: 0,
                },
                second: {
                  report: ALL_PASSED_REPORT,
                  status: 0,
                },
              },
              switchesFirewallOn: false,
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('record-state=state=0\n',);
            expect(calls.map(function nameOf(call: Call,): string {
              return `${call.program} ${call.args[0] ?? ''} ${call.folder}`;
            },),).toStrictEqual([
              'cargo fetch checkout',
              'cargo nextest first',
              'cargo fetch checkout',
              'cargo nextest second',
            ],);
            expect(config,).toBe(MEASURED_TIMES_NEXTEST_CONFIG,);
          },
        },),
        it({
          name: 'names a red crate and its failed test, still tests the next one, and records the red one',
          fn: async () => {
            const { run, calls, } = await runStep({
              packages: `${FIRST} ${SECOND}`,
              answers: {
                first: {
                  report: ONE_FAILED_REPORT,
                  status: 100,
                },
                second: {
                  report: ALL_PASSED_REPORT,
                  status: 0,
                },
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(
              `::error::${FIRST} is red: cargo nextest ended with status 100; not passed: FAIL nextest-output-probe tests::fails_on_purpose`,
            );
            expect(calls.filter(function isTest(call: Call,): boolean {
              return call.args[0] === 'nextest';
            },)
              .map(function folderOf(call: Call,): string {
                return call.folder;
              },),).toStrictEqual(['first', 'second',],);
            expect(run.githubOutput,).toBe(`record-state=state=1:${FIRST}\n`,);
          },
        },),
        it({
          name: 'fails a suite that runs zero tests',
          fn: async () => {
            const { run, } = await runStep({
              packages: FIRST,
              answers: {
                first: {
                  report: NO_TEST_REPORT,
                  status: 4,
                },
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`::error::${FIRST} is red: cargo nextest ran no test (status 4)`,);
            expect(run.githubOutput,).toBe(`record-state=state=1:${FIRST}\n`,);
          },
        },),
        it({
          name: 'fails and records nothing when the check chooser selected no crate',
          fn: async () => {
            const { run, calls, } = await runStep({
              packages: ' ',
              answers: {},
            },);
            expect(run.status,).toBe(1,);
            expect(run.githubOutput,).toBe('',);
            expect(calls,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
