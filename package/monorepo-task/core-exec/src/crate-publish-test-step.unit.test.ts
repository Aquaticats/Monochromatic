/**
 Shows that a failing suite stops a crate's upload and its release, and that one crate's failure stops no other crate.

 The publish workflow's step programs run as subprocesses in the order its jobs run them, for two crates of one run: the
 test job's program writes a record only for a suite that passed, the publish job's and the release job's programs refuse
 a crate without one. Stand-ins answer for `cargo`, `pants` and `gh`, so nothing is compiled, uploaded or released.

 What these programs cannot show is how GitHub runs the jobs; `release-workflow.unit.test.ts` of
 `package/crate-release/cli` holds the workflow to that.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  copyFile,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { CRATE_TEST_EXEMPTIONS, } from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';

//region The programs and their stand-ins

/**
 The test job's step program.
 */
const TEST_PROGRAM = join(
  import.meta.dirname,
  'crate-publish-test-step.ts',
);

/**
 The publish job's step program.
 */
const PUBLISH_PROGRAM = join(
  import.meta.dirname,
  'crate-publish-step.ts',
);

/**
 The release job's step program.
 */
const RELEASE_PROGRAM = join(
  import.meta.dirname,
  'crate-github-release-step.ts',
);

/**
 The commit the run of these tests publishes.
 */
const COMMIT = 'the-published-commit';

/**
 Longest any one of these tests may run: each starts a handful of step programs.
 */
const TEST_TIMEOUT_MILLISECONDS = 120_000;

/**
 What a passing suite prints last. The summary line is nextest's, copied from the log of run 51689012866 (job "Rust crate
 tests (6/7)", package/zfs/request-to-openzfs-kernel-device).
 */
const PASSING_OUTPUT = '     Summary [   0.795s] 235 tests run: 235 passed, 31 skipped\n';

/**
 What a failing suite prints. Both lines are nextest's, copied from the log of the same run (job "Rust crate tests
 (5/7)", package/pnpm-shadow/cli).
 */
const FAILING_OUTPUT = [
  '        FAIL [   0.020s] (189/234) monochromatic-pnpm-shadow::shim a_violation_warns_on_stderr_and_pnpm_runs_with_its_own_output_and_status',
  '     Summary [   1.299s] 192/234 tests run: 191 passed, 1 failed, 1 skipped',
  '',
].join('\n',);

/**
 A stand-in for the summary of a run that ran no test, built as the summary lines above are.
 */
const NO_TEST_OUTPUT = '     Summary [   0.000s] 0 tests run: 0 passed, 1 skipped\n';

/**
 How the stand-in `pants` ends for one crate's test task.
 */
type Answer = {
  readonly output: string;
  readonly status: number;
};

/**
 A suite that passed.
 */
const PASSES: Answer = {
  output: PASSING_OUTPUT,
  status: 0,
};

/**
 A suite that failed, with the status Pants ends with for a failed task.
 */
const FAILS: Answer = {
  output: FAILING_OUTPUT,
  status: 1,
};

/**
 Source of a stand-in that records its arguments in a file of its own and answers by the last argument.

 @param name - The record file's name

 @param answers - Each answer by the text the last argument holds; the status is 0 when none matches

 @returns The script source

 @example
 ```ts
 recordingProgram({ name: 'cargo', answers: {}, },);
 ```
 */
function recordingProgram(
  {
    name,
    answers,
  }: {
    readonly name: string;
    readonly answers: Readonly<Record<string, Answer>>;
  },
): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${name}.jsonl'), JSON.stringify(args) + '\\n');
const found = Object.entries(${JSON.stringify(answers,)}).find(([text]) => args.at(-1).includes(text));
if (found !== undefined) {
  process.stdout.write(found[1].output);
  process.exit(found[1].status);
}
`;
}

/**
 Gives a runner the stand-ins and the folders of the crates.

 @param options - The runner, how each crate's test task ends, and how `cargo` ends for each manifest

 @example
 ```ts
 await prepareRunner({ fixture, tests: { '//package/a/cli:test': PASSES, }, },);
 ```
 */
async function prepareRunner(
  {
    fixture,
    tests,
    cargo = {},
  }: {
    readonly fixture: StepFixture;
    readonly tests: Readonly<Record<string, Answer>>;
    readonly cargo?: Readonly<Record<string, Answer>>;
  },
): Promise<void> {
  await fixture.writeProgram({
    name: 'pants',
    source: recordingProgram({
      name: 'pants',
      answers: tests,
    },),
  },);
  await fixture.writeProgram({
    name: 'cargo',
    source: recordingProgram({
      name: 'cargo',
      answers: cargo,
    },),
  },);
  await fixture.writeProgram({
    name: 'gh',
    source: recordingProgram({
      name: 'gh',
      answers: {},
    },),
  },);
  await Promise.all(['a', 'b',].map(async function makeCrate(crate,) {
    await mkdir(
      join(
        fixture.checkout,
        `package/${crate}/cli`,
      ),
      { recursive: true, },
    );
  },),);
}

/**
 The argument lists one stand-in was run with.

 @param fixture - The disposable runner

 @param name - The stand-in

 @returns One list per run, none when it never ran

 @example
 ```ts
 await runsOf({ fixture, name: 'cargo', },);
 ```
 */
async function runsOf(
  {
    fixture,
    name,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
  },
): Promise<readonly (readonly string[])[]> {
  return (await readIfPresent(join(
    fixture.records,
    `${name}.jsonl`,
  ),))
    .split('\n',)
    .filter(function isLine(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The matrix entry of a crate, with the fields each job's program reads.

 @param crate - Crate name, also its folder's name

 @param changes - Fields a test sets differently

 @returns The entry

 @example
 ```ts
 legOf({ crate: 'a', },);
 ```
 */
function legOf(
  {
    crate,
    changes = {},
  }: {
    readonly crate: string;
    readonly changes?: Readonly<Record<string, unknown>>;
  },
): Readonly<Record<string, unknown>> {
  return {
    crate,
    version: '1.0.0',
    directory: `package/${crate}/cli`,
    locked: false,
    alpha: false,
    requiresTestPass: true,
    notTestedBecause: '',
    // As forbidden-strings and monochromatic-lint: the release does not wait for the publish job.
    requiresPublishPass: false,
    speedCheck: '',
    ...changes,
  };
}

/**
 Writes a crate's `BUILD` file with the named targets.

 @param options - The runner, the crate's folder and its target names

 @example
 ```ts
 await writeBuild({ fixture, folder: 'package/a/cli', names: ['test', 'test.speed'], },);
 ```
 */
async function writeBuild({
  fixture,
  folder,
  names,
}: {
  readonly fixture: StepFixture;
  readonly folder: string;
  readonly names: readonly string[];
}): Promise<void> {
  await mkdir(
    join(
      fixture.checkout,
      folder,
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.checkout,
      folder,
      'BUILD',
    ),
    names.map(function block(name,) {
      return `adhoc_tool(\n    name="${name}",\n    runnable="//:cargo",\n    args=${name.includes('bench',) ? '["run", "--release"]' : '["nextest", "run", "--release"]'},\n)\n`;
    },)
      .join('',),
  );
}

/**
 Runs one step program with a crate's matrix entry.

 @param options - The runner, the program, its subcommand and the entry

 @returns What the step left

 @example
 ```ts
 await runStepOf({ fixture, program: TEST_PROGRAM, step: 'test', leg: legOf({ crate: 'a', },), },);
 ```
 */
async function runStepOf(
  {
    fixture,
    program,
    step,
    leg,
    commit = COMMIT,
  }: {
    readonly fixture: StepFixture;
    readonly program: string;
    readonly step: string;
    readonly leg: Readonly<Record<string, unknown>>;
    readonly commit?: string;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      program,
      step,
    ],
    env: {
      LEG: JSON.stringify(leg,),
      GITHUB_SHA: commit,
      TESTED: join(
        fixture.runnerTemp,
        'tested-record',
      ),
    },
  },);
}

/**
 Carries the record of one crate from the test job to the jobs after it, as the upload and download of its artifact do:
 nothing is there when the test job wrote nothing.

 @param fixture - The disposable runner

 @param crate - Crate name

 @returns The record's text, empty when the test job wrote none

 @example
 ```ts
 await carryRecord({ fixture, crate: 'a', },);
 ```
 */
async function carryRecord(
  {
    fixture,
    crate,
  }: {
    readonly fixture: StepFixture;
    readonly crate: string;
  },
): Promise<string> {
  /**
   Where the test job writes it.
   */
  const written = join(
    fixture.runnerTemp,
    'tested',
    crate,
  );
  /**
   What it holds.
   */
  const text = await readIfPresent(written,);
  if (text === '') return '';
  await mkdir(
    join(
      fixture.runnerTemp,
      'tested-record',
    ),
    { recursive: true, },
  );
  await copyFile(
    written,
    join(
      fixture.runnerTemp,
      'tested-record',
      crate,
    ),
  );
  return text;
}

//endregion The programs and their stand-ins

await describe({
  name: 'the tests of a crate before its upload and release',
  timeout: TEST_TIMEOUT_MILLISECONDS,
  children: [
    describe({
      name: 'two crates of one run, one of them with a failing suite',
      children: [
        it({
          name: 'refuses the upload and the release of the failing one, and lets the other through both',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {
                '//package/a/cli:test': FAILS,
                '//package/b/cli:test': PASSES,
              },
            },);

            //region The test job, one entry per crate

            const testedA = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            const testedB = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'b', },),
            },);
            expect(testedA.status,).toBe(1,);
            expect(testedA.stderr,).toContain('::error::package/a/cli is red',);
            expect(testedA.stderr,).toContain('nothing of it is attested, uploaded or released',);
            expect(testedB.status,).toBe(0,);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe('',);
            expect(await carryRecord({
              fixture,
              crate: 'b',
            },),).toBe(`${COMMIT}\npassed\n`,);

            //endregion The test job, one entry per crate

            //region The publish job's first step, which every later step of the job waits for

            const uploadA = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({ crate: 'a', },),
            },);
            const uploadB = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({ crate: 'b', },),
            },);
            expect(uploadA.status,).toBe(1,);
            expect(uploadA.stderr,).toContain('a 1.0.0 is uploaded only after its tests passed in this run',);
            expect(uploadB.status,).toBe(0,);

            //endregion The publish job's first step, which every later step of the job waits for

            //region The release job's refusal, before the step that creates the release

            const releaseA = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg: legOf({ crate: 'a', },),
            },);
            const releaseB = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg: legOf({ crate: 'b', },),
            },);
            expect(releaseA.status,).toBe(1,);
            expect(releaseA.stderr,).toContain('a 1.0.0 is released only after its tests passed in this run',);
            expect(releaseB.status,).toBe(0,);
            expect(await runsOf({
              fixture,
              name: 'gh',
            },),).toEqual([],);

            //endregion The release job's refusal, before the step that creates the release
          },
        },),
      ],
    },),
    describe({
      name: 'test',
      children: [
        ...[
          {
            name: 'refuses a test task that Pants matched no target for, which ends with status 0',
            answer: {
              // The words `redReasonOf` of `ci-push-checks-package-tests-task.ts` looks for.
              output: 'No codegen files/targets matched.\n',
              status: 0,
            },
            says: 'ran no target',
          },
          {
            name: 'refuses a test task that printed no test summary',
            answer: {
              output: '     Running tests\n',
              status: 0,
            },
            says: 'printed no nextest summary',
          },
          {
            name: 'refuses a suite that ran no test',
            answer: {
              output: NO_TEST_OUTPUT,
              status: 0,
            },
            says: 'ran no test',
          },
          {
            name: 'refuses a test task that ends with a failure after its tests passed',
            answer: {
              output: PASSING_OUTPUT,
              status: 1,
            },
            says: 'ended with exit status 1',
          },
        ].map(function redCase({
          name,
          answer,
          says,
        },) {
          return it({
            name,
            fn: async () => {
              await using fixture = await createStepFixture();
              await prepareRunner({
                fixture,
                tests: { '//package/a/cli:test': answer, },
              },);
              const run = await runStepOf({
                fixture,
                program: TEST_PROGRAM,
                step: 'test',
                leg: legOf({ crate: 'a', },),
              },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(says,);
              expect(await carryRecord({
                fixture,
                crate: 'a',
              },),).toBe('',);
            },
          },);
        },),
        it({
          name: 'refuses a crate whose locked dependencies cannot be fetched, without running its test task',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {},
              cargo: {
                'package/a/cli/Cargo.toml': {
                  output: 'error: the lock file needs to be updated\n',
                  status: 101,
                },
              },
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(1,);
            expect(await runsOf({
              fixture,
              name: 'pants',
            },),).toEqual([],);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe('',);
          },
        },),
        it({
          name: 'runs every speed task after the crate\'s test task and writes the record when each passes',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {
                '//package/a/cli:test.speed': PASSES,
                '//package/a/cli:bench': {
                  output: '100 MB/s\n',
                  status: 0,
                },
                '//package/a/cli:test': PASSES,
              },
            },);
            await writeBuild({
              fixture,
              folder: 'package/a/cli',
              names: ['test', 'test.speed', 'bench',],
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(0,);
            expect(await runsOf({
              fixture,
              name: 'pants',
            },),).toEqual([
              ['--no-pantsd', 'export-codegen', '//package/a/cli:test',],
              ['--no-pantsd', 'export-codegen', '//package/a/cli:test.speed',],
              ['--no-pantsd', 'export-codegen', '//package/a/cli:bench',],
            ],);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe(`${COMMIT}\npassed\n`,);
          },
        },),
        it({
          name: 'refuses a failing speed task and writes no record, so neither upload nor release passes',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {
                '//package/a/cli:test.speed': FAILS,
                '//package/a/cli:test': PASSES,
              },
            },);
            await writeBuild({
              fixture,
              folder: 'package/a/cli',
              names: ['test', 'test.speed',],
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('The speed task //package/a/cli:test.speed of a did not pass',);
            expect(run.stderr,).toContain('nothing of it is attested, uploaded or released',);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe('',);
            const upload = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({ crate: 'a', },),
            },);
            expect(upload.status,).toBe(1,);
            expect(upload.stderr,).toContain('a 1.0.0 is uploaded only after its tests passed in this run',);
            const release = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg: legOf({ crate: 'a', },),
            },);
            expect(release.status,).toBe(1,);
            expect(release.stderr,).toContain('a 1.0.0 is released only after its tests passed in this run',);
          },
        },),
        it({
          name: 'refuses a speed test task that printed no nextest summary',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {
                '//package/a/cli:test.speed': {
                  output: '     Running tests\n',
                  status: 0,
                },
                '//package/a/cli:test': PASSES,
              },
            },);
            await writeBuild({
              fixture,
              folder: 'package/a/cli',
              names: ['test', 'test.speed',],
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('The speed task //package/a/cli:test.speed of a did not pass',);
            expect(run.stderr,).toContain('printed no nextest summary',);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe('',);
          },
        },),
        it({
          name: 'runs none of the crate\'s speed tasks when its own speed check job covers them',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: {
                '//package/a/cli:test.speed': PASSES,
                '//package/a/cli:test': PASSES,
              },
            },);
            await writeBuild({
              fixture,
              folder: 'package/a/cli',
              names: ['test', 'test.speed',],
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({
                crate: 'a',
                changes: { speedCheck: 'async-prompt-speed', },
              },),
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('async-prompt-speed',);
            expect(await runsOf({
              fixture,
              name: 'pants',
            },),).toEqual([['--no-pantsd', 'export-codegen', '//package/a/cli:test',],],);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe(`${COMMIT}\npassed\n`,);
          },
        },),
        it({
          name: 'runs the crate\'s own test target through export-codegen after fetching its locked dependencies',
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: { '//package/a/cli:test': PASSES, },
            },);
            await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'test',
              leg: legOf({ crate: 'a', },),
            },);
            expect(await runsOf({
              fixture,
              name: 'cargo',
            },),).toEqual([['fetch', '--locked', '--manifest-path', 'package/a/cli/Cargo.toml',],],);
            expect(await runsOf({
              fixture,
              name: 'pants',
            },),).toEqual([['--no-pantsd', 'export-codegen', '//package/a/cli:test',],],);
          },
        },),
      ],
    },),
    describe({
      name: 'the settings a runner compiles a crate\'s tests with',
      children: [
        {
          name: 'builds a crate of the Rust tests check below Cargo\'s home, as that check does',
          directory: 'package/a/cli',
          task: '//package/a/cli:test',
          outsideCheckout: true,
        },
        {
          name: 'leaves the build folder of a crate another check covers where that check has it',
          directory: 'package/cargo-shadow/cli',
          task: '//package/cargo-shadow/cli:test.push-check',
          outsideCheckout: false,
        },
      ].map(function settingsCase({
        name,
        directory,
        task,
        outsideCheckout,
      },) {
        return it({
          name,
          fn: async () => {
            await using fixture = await createStepFixture();
            await prepareRunner({
              fixture,
              tests: { [task]: PASSES, },
            },);
            await Promise.all(['rustup', 'rustc',].map(async function standIn(program,) {
              await fixture.writeProgram({
                name: program,
                source: recordingProgram({
                  name: program,
                  answers: {},
                },),
              },);
            },),);
            await mkdir(
              join(
                fixture.checkout,
                directory,
              ),
              { recursive: true, },
            );
            const run = await fixture.run({
              command: [
                process.execPath,
                TEST_PROGRAM,
                'test',
              ],
              env: {
                LEG: JSON.stringify(legOf({
                  crate: 'a',
                  changes: { directory, },
                },),),
                GITHUB_SHA: COMMIT,
                GITHUB_ACTIONS: 'true',
                RUSTUP_TOOLCHAIN: 'the-locked-toolchain',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(await runsOf({
              fixture,
              name: 'rustup',
            },),).toEqual([['default', 'the-locked-toolchain',],],);
            /**
             The settings the step wrote into the runner's Cargo home.
             */
            const settings = await readIfPresent(join(
              fixture.root,
              '.cargo/config.toml',
            ),);
            expect(settings,).toContain('incremental = false',);
            expect(settings.includes('build-dir',),).toBe(outsideCheckout,);
            expect(await runsOf({
              fixture,
              name: 'pants',
            },),).toEqual([['--no-pantsd', 'export-codegen', task,],],);
          },
        },);
      },),
    },),
    describe({
      name: 'plan',
      children: [
        it({
          name: 'tells the next steps to run for a crate a hosted runner can test, and writes no record for it',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'plan',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('runs=true\n',);
            expect(await carryRecord({
              fixture,
              crate: 'a',
            },),).toBe('',);
          },
        },),
        it({
          name: 'says a crate no hosted runner can test is published NOT TESTED, and records that, so it is not held back',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The first crate the Rust tests check leaves out because no hosted runner can test it, read from its table, so
             this test follows the table when a crate leaves it.
             */
            const exemption = CRATE_TEST_EXEMPTIONS.find(function hasNoCover(entry,) {
              return entry.coveredBy === undefined;
            },);
            /**
             That crate's folder: its test task without the address's slashes and the target's name.
             */
            const directory = (exemption?.task ?? '').slice(
              '//'.length,
              -':test'.length,
            );
            expect(directory,).not.toBe('',);
            const leg = legOf({
              crate: 'left-out',
              changes: { directory, },
            },);
            const run = await runStepOf({
              fixture,
              program: TEST_PROGRAM,
              step: 'plan',
              leg,
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('runs=false\n',);
            expect(run.stdout,).toContain('::warning::left-out is published NOT TESTED by this run',);
            await carryRecord({
              fixture,
              crate: 'left-out',
            },);
            const upload = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg,
            },);
            expect(upload.status,).toBe(0,);
            expect(upload.stdout,).toContain('::warning::left-out 1.0.0 is uploaded NOT TESTED by this run',);
          },
        },),
      ],
    },),
    describe({
      name: 'require-tested',
      children: [
        it({
          name: 'refuses a record of another commit than the one that is published',
          fn: async () => {
            await using fixture = await createStepFixture();
            await mkdir(
              join(
                fixture.runnerTemp,
                'tested-record',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'tested-record',
                'a',
              ),
              'another-commit\npassed\n',
            );
            const run = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('another-commit',);
          },
        },),
        it({
          name: 'refuses a record that does not say the tests passed',
          fn: async () => {
            await using fixture = await createStepFixture();
            await mkdir(
              join(
                fixture.runnerTemp,
                'tested-record',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'tested-record',
                'a',
              ),
              `${COMMIT}\n`,
            );
            const run = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({ crate: 'a', },),
            },);
            expect(run.status,).toBe(1,);
          },
        },),
        it({
          name: 'lets an alpha upload and release without a record, saying in one line each that it waits for no extra work',
          fn: async () => {
            await using fixture = await createStepFixture();
            // The registry names this crate untested too: an alpha of it says it is an alpha, and warns of nothing.
            const leg = legOf({
              crate: 'a',
              changes: {
                alpha: true,
                requiresTestPass: false,
                version: '1.0.0-alpha.1',
                notTestedBecause: 'its suite runs elsewhere',
              },
            },);
            const upload = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg,
            },);
            const release = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg,
            },);
            for (const run of [upload, release,]) {
              expect(run.status,).toBe(0,);
              expect(run.stdout,).toContain('a 1.0.0-alpha.1 is not tested here, because an alpha waits for no extra work; the push checks test the crate on main when its version changes.\n',);
              expect(run.stdout.includes('::warning::',),).toBe(false,);
            }
          },
        },),
        it({
          name: 'refuses a tested alpha\'s release without a passed record, while its publish job needs none',
          fn: async () => {
            await using fixture = await createStepFixture();
            const leg = legOf({
              crate: 'a',
              changes: {
                alpha: true,
                requiresTestPass: true,
                version: '1.0.0-alpha.1',
              },
            },);
            const publish = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg: legOf({
                crate: 'a',
                changes: {
                  alpha: true,
                  requiresTestPass: false,
                  version: '1.0.0-alpha.1',
                },
              },),
            },);
            expect(publish.status,).toBe(0,);
            const missing = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg,
            },);
            expect(missing.status,).toBe(1,);
            expect(missing.stderr,).toContain('a 1.0.0-alpha.1 is released only after its tests passed in this run',);
            await mkdir(
              join(
                fixture.runnerTemp,
                'tested-record',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'tested-record',
                'a',
              ),
              `${COMMIT}\n`,
            );
            const red = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg,
            },);
            expect(red.status,).toBe(1,);
            expect(red.stderr,).toContain('only after its tests passed',);
            await writeFile(
              join(
                fixture.runnerTemp,
                'tested-record',
                'a',
              ),
              `${COMMIT}\npassed\n`,
            );
            const passed = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg,
            },);
            expect(passed.status,).toBe(0,);
          },
        },),
        it({
          name: 'lets nothing past without a record but a leg the plan marked as an alpha',
          fn: async () => {
            await using fixture = await createStepFixture();
            // Not marked, whatever its version looks like; no mark at all; and a mark that is only a text.
            for (const changes of [{ version: '1.0.0-alpha.1', }, { alpha: undefined, }, { alpha: 'true', }, { alpha: true, requiresTestPass: 'true', },]) {
              for (const [program, step,] of [[PUBLISH_PROGRAM, 'require-tested',], [RELEASE_PROGRAM, 'refuse-unready',],] as const) {
                // oxlint-disable-next-line eslint/no-await-in-loop -- one step at a time keeps a failure's leg named.
                const run = await runStepOf({
                  fixture,
                  program,
                  step,
                  leg: legOf({
                    crate: 'a',
                    changes,
                  },),
                },);
                expect([changes, step, run.status,],).toEqual([changes, step, 1,],);
              }
            }
          },
        },),
        it({
          name: 'says a crate the registry names untested is uploaded and released NOT TESTED, and asks for no record',
          fn: async () => {
            await using fixture = await createStepFixture();
            const leg = legOf({
              crate: 'a',
              changes: { notTestedBecause: 'its suite runs elsewhere', },
            },);
            const upload = await runStepOf({
              fixture,
              program: PUBLISH_PROGRAM,
              step: 'require-tested',
              leg,
            },);
            const release = await runStepOf({
              fixture,
              program: RELEASE_PROGRAM,
              step: 'refuse-unready',
              leg,
            },);
            expect(upload.status,).toBe(0,);
            expect(upload.stdout,).toContain('::warning::a 1.0.0 is uploaded NOT TESTED by this run: its suite runs elsewhere',);
            expect(release.status,).toBe(0,);
            expect(release.stdout,).toContain('::warning::a 1.0.0 is released NOT TESTED by this run: its suite runs elsewhere',);
          },
        },),
      ],
    },),
  ],
},);
