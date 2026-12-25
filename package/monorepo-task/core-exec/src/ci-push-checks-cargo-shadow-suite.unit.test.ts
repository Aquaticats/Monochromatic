/**
 Exercises the cargo-shadow suite step wrapper through subprocesses with stand-in `systemd-run`, `systemctl` and `pants`
 programs: the transient service's arguments and variables, the pass-through of output and exit status, the direct start
 where no user service can be started, and the end of the service on a termination signal.

 The step runs from source, as the workflow runs it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import { dirname, join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The step program under test, which the workflow runs from source.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-cargo-shadow-suite.ts',
);

/**
 The suite arguments the wrapper starts in its transient service.
 */
const SUITE_ARGUMENTS: readonly string[] = [
  '--no-pantsd',
  'export-codegen',
  '//package/cargo-shadow/cli:test.push-check',
];

/**
 The location line the wrapper prints when the suite runs as a transient service of the user manager.
 */
const SERVICE_LOCATION_LINE = 'cargo-shadow suite: the suite runs as a transient service of the user manager in app.slice';

/**
 The six environment variables the suite's target names and the wrapper copies.
 */
const SUITE_ENVIRONMENT_NAMES: readonly string[] = [
  'CARGO_HOME',
  'DBUS_SESSION_BUS_ADDRESS',
  'HOME',
  'PATH',
  'RUSTUP_HOME',
  'XDG_RUNTIME_DIR',
];

/**
 How long the cancellation test waits for the stand-in pants to record its start, in milliseconds.
 */
const START_WAIT_MILLISECONDS = 5_000;

/**
 How long the cancellation test waits between looks for that record, in milliseconds.
 */
const START_POLL_MILLISECONDS = 10;

/**
 Stand-in `systemd-run`: records every call, answers the probe with success, and otherwise runs the service command with
 only its `--setenv=` environment, forwarding a termination signal to that child.

 The stand-in reads `FAKE_SYSTEMD_RUN_FAIL` to refuse every start and `FAKE_RECORD_DIRECTORY` for where its records go.
 */
const FAKE_SYSTEMD_RUN_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');
const args = process.argv.slice(2);
const records = process.env.FAKE_RECORD_DIRECTORY;
fs.appendFileSync(path.join(records, 'systemd-run-calls.jsonl'), JSON.stringify(args) + '\\n');
let unit = '';
let cwd = process.cwd();
const serviceEnvironment = {};
let command = [];
for (let index = 0; index < args.length; index += 1) {
  const word = args[index];
  if (word === '--') {
    command = args.slice(index + 1);
    break;
  }
  if (word.startsWith('--unit=')) {
    unit = word.slice(7);
    continue;
  }
  if (word.startsWith('--working-directory=')) {
    cwd = word.slice(20);
    continue;
  }
  if (word.startsWith('--setenv=')) {
    const assignment = word.slice(9);
    const equals = assignment.indexOf('=');
    if (equals > 0) {
      serviceEnvironment[assignment.slice(0, equals)] = assignment.slice(equals + 1);
    }
    continue;
  }
}
if (process.env.FAKE_SYSTEMD_RUN_FAIL === '1') {
  process.stderr.write('fake manager unavailable\\n');
  process.exit(1);
}
if (unit.includes('-probe-')) {
  process.exit(0);
}
const program = path.join(path.dirname(records), 'programs', command[0]);
const child = spawn(program, command.slice(1), { cwd, env: serviceEnvironment, stdio: 'inherit' });
process.on('SIGTERM', function stop() {
  child.kill('SIGKILL');
});
child.on('close', function ended(code, signal) {
  process.exit(signal !== null ? 0 : (code === null ? 1 : code));
});
`;

/**
 Stand-in `systemctl`: records every call and answers success.
 */
const FAKE_SYSTEMCTL_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, 'systemctl-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
process.exit(0);
`;

/**
 Builds a stand-in `pants` that records its arguments, selected environment names and all environment keys, prints
 chosen output, and either exits with a chosen status or stays until it is killed.

 @param recordPath - absolute file where it writes what it saw

 @param exitStatus - exit status when it does not stay

 @param stdoutText - text it writes on standard output

 @param stderrText - text it writes on standard error

 @param stay - whether it keeps running instead of exiting

 @returns the stand-in program source
 */
function fakePantsSource({
  recordPath,
  exitStatus,
  stdoutText,
  stderrText,
  stay,
}: {
  readonly recordPath: string;
  readonly exitStatus: number;
  readonly stdoutText: string;
  readonly stderrText: string;
  readonly stay: boolean;
},): string {
  return `
const fs = require('node:fs');
const record = ${JSON.stringify(recordPath,)};
fs.writeFileSync(record, JSON.stringify({
  argv: process.argv.slice(2),
  environment: {
    CARGO_HOME: process.env.CARGO_HOME === undefined ? 'unset' : process.env.CARGO_HOME,
    DBUS_SESSION_BUS_ADDRESS: process.env.DBUS_SESSION_BUS_ADDRESS === undefined ? 'unset' : process.env.DBUS_SESSION_BUS_ADDRESS,
    HOME: process.env.HOME === undefined ? 'unset' : process.env.HOME,
    PATH: process.env.PATH === undefined ? 'unset' : process.env.PATH,
    RUSTUP_HOME: process.env.RUSTUP_HOME === undefined ? 'unset' : process.env.RUSTUP_HOME,
    XDG_RUNTIME_DIR: process.env.XDG_RUNTIME_DIR === undefined ? 'unset' : process.env.XDG_RUNTIME_DIR,
  },
  environmentNames: Object.keys(process.env).sort(),
}));
process.stdout.write(${JSON.stringify(stdoutText,)});
process.stderr.write(${JSON.stringify(stderrText,)});
${stay ? 'setInterval(function stay() {}, 1000);' : `process.exit(${String(exitStatus,)});`}
`;
}

/**
 Waits until one file exists or a deadline passes, looking again after a short delay.

 @param params - the path and the deadline

 @returns whether the file existed before the deadline
 */
async function waitForPath({
  path,
  deadline,
}: {
  readonly path: string;
  readonly deadline: number;
},): Promise<boolean> {
  if (existsSync(path,))
    return true;
  if (Date.now() >= deadline)
    return false;
  await delay(START_POLL_MILLISECONDS,);
  return waitForPath({
    path,
    deadline,
  },);
}

/**
 Reads one line per JSON value from a fixture record file.

 @param fixture - the fixture whose record folder is read

 @param fileName - the file's name

 @returns the parsed lines
 */
async function recordedLinesOf(
  { fixture, fileName, }: { readonly fixture: StepFixture; readonly fileName: string; },
): Promise<readonly unknown[]> {
  /**
   The record's text, empty when absent.
   */
  const text = await readIfPresent(join(
    fixture.records,
    fileName,
  ),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,);
    },);
}

/**
 Makes a disposable runner whose stand-ins are ready.

 @returns the fixture
 */
async function fixtureWithStandIns(): Promise<StepFixture> {
  /**
   The disposable runner.
   */
  const fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'systemd-run',
    source: FAKE_SYSTEMD_RUN_SOURCE,
  },);
  await fixture.writeProgram({
    name: 'systemctl',
    source: FAKE_SYSTEMCTL_SOURCE,
  },);
  return fixture;
}

/**
 The fixture's stand-in programs folder, which comes first on `PATH`.
 */
function programsOf({ fixture, }: { readonly fixture: StepFixture; },): string {
  return join(dirname(fixture.records,), 'programs',);
}

/**
 Runs the wrapper in a fixture and answers what it printed and its status.

 @param fixture - the fixture

 @param environment - variables added to the fixture's own

 @returns what the run answered
 */
async function runWrapper(
  { fixture, environment, }: {
    readonly fixture: StepFixture;
    readonly environment: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: {
      HOME: '/fixture/home',
      CARGO_HOME: '/fixture/cargo',
      RUSTUP_HOME: '/fixture/rustup',
      XDG_RUNTIME_DIR: '/run/user/1001',
      DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1001/bus',
      ...environment,
    },
  },);
}

/**
 Runs the wrapper in its own child and answers the child, with output collected.

 @param fixture - the fixture

 @param environment - variables for the child

 @returns the child and the collected output arrays
 */
function spawnWrapper(
  { fixture, environment, }: {
    readonly fixture: StepFixture;
    readonly environment: Readonly<Record<string, string>>;
  },
): { readonly child: ChildProcess; readonly stdout: string[]; readonly stderr: string[] } {
  /**
   The wrapper process.
   */
  const child = spawn(
    process.execPath,
    [PROGRAM,],
    {
      cwd: fixture.checkout,
      env: {
        PATH: `${programsOf({ fixture, },)}:/usr/bin:/bin`,
        HOME: fixture.root,
        RUNNER_TEMP: fixture.runnerTemp,
        FAKE_RECORD_DIRECTORY: fixture.records,
        ...environment,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   Collected standard output pieces.
   */
  const stdout: string[] = [];
  /**
   Collected standard error pieces.
   */
  const stderr: string[] = [];
  child.stdout
    ?.setEncoding('utf8',)
    .on('data', function out(chunk: string,): void {
      stdout.push(chunk,);
    },);
  child.stderr
    ?.setEncoding('utf8',)
    .on('data', function err(chunk: string,): void {
      stderr.push(chunk,);
    },);
  return { child, stdout, stderr, };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the cargo-shadow suite step wrapper',
      children: [
        it({
          name: 'starts the suite in a transient user service with its arguments and named variables, and says where it runs',
          fn: async function startsInService() {
            await using fixture = await fixtureWithStandIns();
            /**
             Where the stand-in pants records what it saw.
             */
            const recordPath = join(fixture.records, 'pants-run.json',);
            await fixture.writeProgram({
              name: 'pants',
              source: fakePantsSource({
                recordPath,
                exitStatus: 0,
                stdoutText: '',
                stderrText: '',
                stay: false,
              },),
            },);
            /**
             What the wrapper printed and its status.
             */
            const run = await runWrapper({
              fixture,
              environment: {},
            },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            expect(run.stdout,).toBe(`${SERVICE_LOCATION_LINE}\n`,);
            /**
             Every recorded `systemd-run` call.
             */
            const calls = (await recordedLinesOf({ fixture, fileName: 'systemd-run-calls.jsonl', },) as readonly (readonly string[])[]);
            expect(calls,).toHaveLength(2,);
            expect(calls.filter(function isProbeCall(call: readonly string[],): boolean {
              return call.some(function probeUnit(word: string,): boolean {
                return word.startsWith('--unit=cargo-shadow-suite-probe-',);
              },);
            },),).toHaveLength(1,);
            /**
             The suite call, which names the run unit.
             */
            const suiteCall = calls.find(function isSuiteCall(call: readonly string[],): boolean {
              return call.some(function unitName(word: string,): boolean {
                return word.startsWith('--unit=cargo-shadow-suite-run-',);
              },);
            },);
            expect(suiteCall,).toBeDefined();
            const argumentsOfSuite = suiteCall ?? [];
            expect(argumentsOfSuite,).toContain('--user',);
            expect(argumentsOfSuite,).toContain('--slice=app.slice',);
            expect(argumentsOfSuite,).toContain('--wait',);
            expect(argumentsOfSuite,).toContain('--pipe',);
            expect(argumentsOfSuite,).toContain('--collect',);
            expect(argumentsOfSuite,).toContain('--quiet',);
            expect(argumentsOfSuite,).toContain('--expand-environment=no',);
            expect(argumentsOfSuite,).toContain(`--working-directory=${fixture.checkout}`,);
            expect(argumentsOfSuite.filter(function isSetenv(word: string,): boolean {
              return word.startsWith('--setenv=',);
            },),).toStrictEqual([
              `--setenv=PATH=${programsOf({ fixture, },)}:/usr/bin:/bin`,
              '--setenv=HOME=/fixture/home',
              '--setenv=CARGO_HOME=/fixture/cargo',
              '--setenv=RUSTUP_HOME=/fixture/rustup',
              '--setenv=XDG_RUNTIME_DIR=/run/user/1001',
              '--setenv=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1001/bus',
            ],);
            expect(argumentsOfSuite.slice(argumentsOfSuite.indexOf('--',) + 1,),).toStrictEqual([
              'pants',
              ...SUITE_ARGUMENTS,
            ],);
            /**
             What the stand-in pants saw.
             */
            const pantsRecord = JSON.parse(await readIfPresent(recordPath,),) as {
              readonly argv: readonly string[];
              readonly environment: Readonly<Record<string, string>>;
              readonly environmentNames: readonly string[];
            };
            expect(pantsRecord.argv,).toStrictEqual(SUITE_ARGUMENTS,);
            expect(pantsRecord.environmentNames,).toStrictEqual(SUITE_ENVIRONMENT_NAMES,);
            expect(pantsRecord.environment,).toStrictEqual({
              PATH: `${programsOf({ fixture, },)}:/usr/bin:/bin`,
              HOME: '/fixture/home',
              CARGO_HOME: '/fixture/cargo',
              RUSTUP_HOME: '/fixture/rustup',
              XDG_RUNTIME_DIR: '/run/user/1001',
              DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1001/bus',
            },);
          },
        },),
        it({
          name: 'passes the suite\'s output and exit status through',
          fn: async function passesOutputAndStatus() {
            await using fixture = await fixtureWithStandIns();
            /**
             Where the stand-in pants records what it saw.
             */
            const recordPath = join(fixture.records, 'pants-run.json',);
            await fixture.writeProgram({
              name: 'pants',
              source: fakePantsSource({
                recordPath,
                exitStatus: 42,
                stdoutText: 'suite stdout line\n',
                stderrText: 'suite stderr line\n',
                stay: false,
              },),
            },);
            /**
             What the wrapper printed and its status.
             */
            const run = await runWrapper({
              fixture,
              environment: {},
            },);
            expect(run.status,).toBe(42,);
            expect(run.stdout,).toContain('suite stdout line',);
            expect(run.stderr,).toContain('suite stderr line',);
          },
        },),
        it({
          name: 'runs the suite directly with its status when no transient user service can be started, saying so in one line',
          fn: async function fallsBack() {
            await using fixture = await fixtureWithStandIns();
            /**
             Where the stand-in pants records what it saw.
             */
            const recordPath = join(fixture.records, 'pants-run.json',);
            await fixture.writeProgram({
              name: 'pants',
              source: fakePantsSource({
                recordPath,
                exitStatus: 69,
                stdoutText: 'degraded suite stdout\n',
                stderrText: 'degraded suite stderr\n',
                stay: false,
              },),
            },);
            /**
             What the wrapper printed and its status.
             */
            const run = await runWrapper({
              fixture,
              environment: { FAKE_SYSTEMD_RUN_FAIL: '1', },
            },);
            expect(run.status,).toBe(69,);
            expect(run.stdout,).toContain('degraded suite stdout',);
            expect(run.stderr,).toContain('degraded suite stderr',);
            /**
             The wrapper's own location lines on standard error.
             */
            const locationLines = run.stderr.split('\n',)
              .filter(function isWrapperLine(line: string,): boolean {
                return line.startsWith('cargo-shadow suite:',);
              },);
            expect(locationLines,).toHaveLength(1,);
            expect(locationLines[0],).toContain('a transient user service could not be started',);
            expect(locationLines[0],).toContain('fake manager unavailable',);
            expect(locationLines[0],).toContain('so the suite runs directly',);
            expect(run.stdout,).not.toContain('the suite runs as a transient service');
            expect(await recordedLinesOf({ fixture, fileName: 'systemd-run-calls.jsonl', },),).toHaveLength(1,);
            /**
             What the stand-in pants saw.
             */
            const pantsRecord = JSON.parse(await readIfPresent(recordPath,),) as {
              readonly argv: readonly string[];
            };
            expect(pantsRecord.argv,).toStrictEqual(SUITE_ARGUMENTS,);
          },
        },),
        it({
          name: 'kills the transient service and ends with the shell\'s signal status when the step receives SIGTERM',
          fn: async function endsOnSignal() {
            await using fixture = await fixtureWithStandIns();
            /**
             Where the stand-in pants records that it started.
             */
            const recordPath = join(fixture.records, 'pants-start.json',);
            await fixture.writeProgram({
              name: 'pants',
              source: fakePantsSource({
                recordPath,
                exitStatus: 0,
                stdoutText: 'suite waiting\n',
                stderrText: '',
                stay: true,
              },),
            },);
            /**
             The wrapper child and its collected output.
             */
            const { child, stderr, stdout, } = spawnWrapper({
              fixture,
              environment: {
                HOME: '/fixture/home',
                CARGO_HOME: '/fixture/cargo',
                RUSTUP_HOME: '/fixture/rustup',
                XDG_RUNTIME_DIR: '/run/user/1001',
                DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1001/bus',
              },
            },);
            expect(await waitForPath({
              path: recordPath,
              deadline: Date.now() + START_WAIT_MILLISECONDS,
            },),).toBe(true,);
            child.kill('SIGTERM',);
            /**
             How the wrapper ended.
             */
            const closed: readonly unknown[] = await once(child, 'close',);
            expect(closed[0],).toBe(143,);
            expect(stdout.join('',),).toContain('suite waiting',);
            expect(stderr.join('',),).not.toContain('could not be killed',);
            /**
             Every recorded `systemd-run` call, whose run unit the manager's kill names.
             */
            const calls = (await recordedLinesOf({ fixture, fileName: 'systemd-run-calls.jsonl', },) as readonly (readonly string[])[]);
            /**
             The suite unit name without `.service`.
             */
            const unitWord = calls.flat()
              .find(function isSuiteUnit(word: string,): boolean {
                return word.startsWith('--unit=cargo-shadow-suite-run-',);
              },);
            expect(unitWord,).toBeDefined();
            /**
             The unit name the suite call gave.
             */
            const unit = (unitWord ?? '').slice('--unit='.length,);
            expect(await recordedLinesOf({ fixture, fileName: 'systemctl-calls.jsonl', },),).toStrictEqual([
              [
                '--user',
                '--no-ask-password',
                'kill',
                '--kill-whom=all',
                '--signal=SIGKILL',
                `${unit}.service`,
              ],
            ],);
          },
        },),
      ],
    },),
  ],
},);
