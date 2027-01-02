/**
 Cases for how one shard of the package tests check builds and tests its packages, with stand-ins for Pants and for the
 builds.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  boundedLinesWriter,
  buildLayoutOf,
  failingLinesOf,
  packageTestsOutputLinesOf,
  partRedReasonOf,
  redReasonOf,
  runStreamed,
  TASK_ENDS_ITSELF,
  shardCountOfWork,
  summaryLinesOf,
  testPackages,
  typeCheckRedReasonOf,
  PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS,
  TIME_JUDGING_READ_FAILED,
  type PackageNeeds,
  type PackageNeedsReader,
  targetsIn,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 How many bytes one gibibyte holds.
 */
const GIBIBYTE = 1_024 ** 3;

/**
 Longest two stand-in runs are given to be running at the same moment. Runs beside each other meet at once however slow the
 machine is, so only a runner that takes one package at a time waits this out, and then the check fails.
 */
const LONGEST_WAIT_TO_MEET_MILLISECONDS = 20_000;

/**
 What stands before the number of the process that a program under test started.
 */
const HOLDER_MARK = 'holder ';

/**
 A program's first lines: it starts a process that never ends, in a group of its own and with the program's own output,
 and names its number.
 */
const STARTS_A_HOLDER = 'const holder = require("node:child_process").spawn(process.execPath, ["--eval", "setInterval(() => {}, 1000)"], '
  + `{ stdio: "inherit", detached: true }); console.log("${HOLDER_MARK}" + holder.pid);`;

/**
 What the runner says when it gives up on output.
 */
const STILL_HELD_MARK = 'still holds its output after ';

/**
 How long the runner under test waits for output that a left process holds.
 */
const SHORT_HELD_OUTPUT_MILLISECONDS = 1_000;

/**
 The limits a program that never ends is run under, until one was long enough for it to start another process.
 */
const GROWING_LIMITS_MILLISECONDS = [
  1_000,
  10_000,
  60_000,
] as const;

/**
 Runs a program that starts a process in a group of its own and ends for neither, under one limit after another.

 @returns what each run left

 @example
 ```ts
 for await (const run of runsUnderGrowingLimits()) console.log(run.output);
 ```
 */
async function* runsUnderGrowingLimits(): AsyncGenerator<Awaited<ReturnType<typeof runStreamed>>> {
  for (const limitMilliseconds of GROWING_LIMITS_MILLISECONDS) {
    yield runStreamed({
      file: process.execPath,
      args: [
        '--eval',
        `${STARTS_A_HOLDER} setInterval(() => {}, 1000);`,
      ],
      cwd: process.cwd(),
      limitMilliseconds,
    },);
  }
}

/**
 Needs that build nothing.
 */
const NOTHING: PackageNeeds = {
  ownOutput: false,
  generatedSource: false,
  dependencyFolders: [],
};

/**
 A stand-in reader of what each package imports.

 @param needs - the needs of the packages that need anything

 @returns the reader

 @example
 ```ts
 needsFrom({ 'package/a/core': { ownOutput: true, generatedSource: false, dependencyFolders: [] } });
 ```
 */
function needsFrom(needs: Readonly<Record<string, PackageNeeds>>,): PackageNeedsReader {
  return async function needsOf({ folder, }: { readonly folder: string; readonly cwd: string; },): Promise<PackageNeeds> {
    return needs[folder] ?? NOTHING;
  };
}

/**
 Needs in which `package/app/core` imports the built output of `package/lib/core`, which imports that of
 `package/base/core`, which imports the app's again.
 */
const CHAIN: Readonly<Record<string, PackageNeeds>> = {
  'package/app/core': {
    ownOutput: true,
    generatedSource: false,
    dependencyFolders: ['package/lib/core',],
  },
  'package/lib/core': {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: ['package/base/core',],
  },
  'package/base/core': {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: ['package/app/core',],
  },
};

/**
 A unit test target of a generated `BUILD` file.
 */
const TEST_TARGET = 'adhoc_tool(\n    name="test.unit",\n)\n';

/**
 A type check target of a generated `BUILD` file, which names the compiler's wrapper as the generated script does.
 */
const TYPE_CHECK_TARGET = 'adhoc_tool(\n    name="lint.types",\n    runnable="//:tsrs",\n    args=["--build"],\n)\n';

/**
 The step program as the workflow runs it, from source.
 */
const STEP_PROGRAM = fileURLToPath(new URL('ci-push-checks-package-tests-changed.ts', import.meta.url,),);

await describe({
  name: '',
  children: [
    describe({
      name: 'the step',
      children: [
        it({
          name: 'ends red and writes no record when its package list names nothing, so a lost list cannot clear the red packages',
          fn: async () => {
            /**
             A folder for the step's output file.
             */
            const folder = await mkdtemp(join(
              scratchRoot(),
              'package-tests-step-',
            ),);
            /**
             The file the step appends its record state to.
             */
            const output = join(
              folder,
              'output',
            );
            await writeFile(
              output,
              '',
            );
            /**
             The step with a list that names no package.
             */
            const child = spawn(
              process.execPath,
              [STEP_PROGRAM,],
              {
                env: {
                  ...process.env,
                  PACKAGES: ' ',
                  SHARD: '1/1',
                  GITHUB_OUTPUT: output,
                },
                stdio: 'ignore',
              },
            );
            /**
             How it ended.
             */
            const ended: readonly unknown[] = await once(
              child,
              'close',
            );
            /**
             The exit status.
             */
            const [status,] = ended;
            expect(status,).toBe(1,);
            expect(await readFile(
              output,
              'utf8',
            ),).toBe('',);
            await rm(
              folder,
              { recursive: true, },
            );
          },
        },),
      ],
    },),
    describe({
      name: packageTestsOutputLinesOf.name,
      children: [
        it({
          name: 'writes each output name once, with a command for a failed type check and for failed tests',
          fn: async () => {
            /**
             The lines for a leg whose one package failed both checks and whose other passed.
             */
            const lines = packageTestsOutputLinesOf({
              outcomes: [
                {
                  folder: 'package/both/core',
                  verdict: 'failed',
                  reason: 'its type check and its tests failed',
                  failingLines: [],
                  redTasks: [
                    '//package/both/core:lint:types',
                    '//package/both/core:test:unit',
                  ],
                  milliseconds: 1,
                },
                {
                  folder: 'package/green/core',
                  verdict: 'passed',
                  reason: '',
                  failingLines: [],
                  redTasks: [],
                  milliseconds: 1,
                },
              ],
              shardToken: 'part=1/2',
            },);
            expect(lines,).toStrictEqual([
              'record-state=state=1:package/both/core part=1/2',
              'repeat=["pants --no-pantsd export-codegen //package/both/core:lint.types",'
                + '"pants --no-pantsd export-codegen //package/both/core:test.unit"]',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: shardCountOfWork.name,
      children: [
        it({
          name: 'starts no more shards than there are packages, so no leg is left without one for its step to refuse',
          fn: async () => {
            expect(shardCountOfWork({
              estimatedMilliseconds: 5_000_000,
              targetMilliseconds: 600_000,
              setupMilliseconds: 100_000,
              packageCount: 1,
            },),).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: buildLayoutOf.name,
      children: [
        it({
          name: 'builds each imported package before the one that imports it, ends on packages that import each other, and leaves out a package nothing imports the output of',
          fn: async () => {
            expect(await buildLayoutOf({
              folder: 'package/app/core',
              cwd: '/nowhere',
              needsOf: needsFrom(CHAIN,),
            },),).toStrictEqual([
              'package/base/core',
              'package/lib/core',
              'package/app/core',
            ],);
            expect(await buildLayoutOf({
              folder: 'package/leaf/core',
              cwd: '/nowhere',
              needsOf: needsFrom({},),
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: testPackages.name,
      children: [
        it({
          name: 'leaves a task the container tests job runs out of the package tests job',
          fn: async () => {
            /**
             The other test tasks run.
             */
            const ran: string[] = [];
            await testPackages({
              folders: ['package/one/core',],
              cwd: '/nowhere',
              needsOf: needsFrom({},),
              targetsOf: async function targets() {
                return targetsIn('adhoc_tool(\n    name="test.unit",\n)\nadhoc_tool(\n    name="test.scripts",\n)\nadhoc_tool(\n    name="test.container",\n)\n',);
              },
              runTest: async function test() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTask: async function testTask({ task, },) {
                ran.push(task,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(ran,).toStrictEqual(['//package/one/core:test:scripts',],);
          },
        },),
        it({
          name: 'gives a package\'s stated variables to its own tests and to no other package\'s',
          fn: async () => {
            /**
             What each package's tests were given.
             */
            const given: string[] = [];
            await testPackages({
              folders: [
                'package/states/core',
                'package/plain/core',
              ],
              cwd: '/nowhere',
              needsOf: needsFrom({},),
              needs: [
                {
                  folder: 'package/states/core',
                  needs: ['env:STATED_ABSENCE=1',],
                  reason: 'its runner lacks something its tests may be told about',
                },
              ],
              targetsOf: async function noTargets() {
                return targetsIn('',);
              },
              runTest: async function test({
                folder,
                environment,
              },) {
                given.push(`${folder} ${JSON.stringify(environment,)}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function quiet() {
                // The lines go to the step's log in the job.
              },
              printError: function quiet() {
                // The lines go to the step's log in the job.
              },
            },);
            expect(given,).toStrictEqual([
              'package/states/core {"STATED_ABSENCE":"1"}',
              'package/plain/core {}',
            ],);
          },
        },),
        it({
          name: 'builds a shared dependency once, keeps a package whose build failed out of its tests, and runs the tests of the others',
          fn: async () => {
            /**
             The folders built, in order.
             */
            const built: string[] = [];
            /**
             The folders tested, in order.
             */
            const tested: string[] = [];
            /**
             What became of each package.
             */
            const outcomes = await testPackages({
              folders: [
                'package/one/core',
                'package/two/core',
                'package/broken/core',
              ],
              cwd: '/nowhere',
              needsOf: needsFrom({
                'package/one/core': {
                  ownOutput: false,
                  generatedSource: false,
                  dependencyFolders: ['package/shared/core',],
                },
                'package/two/core': {
                  ownOutput: false,
                  generatedSource: false,
                  dependencyFolders: ['package/shared/core',],
                },
                'package/broken/core': {
                  ownOutput: true,
                  generatedSource: false,
                  dependencyFolders: [],
                },
              },),
              runBuild: async function build({ folder, },) {
                built.push(folder,);
                return {
                  status: folder === 'package/broken/core' ? 1 : 0,
                  stdout: folder === 'package/broken/core' ? 'Error: no such export\n' : '',
                };
              },
              targetsOf: async function targets({ folder, },) {
                return targetsIn(folder === 'package/broken/core' ? 'adhoc_tool(\n    name="build",\n)\n' : '',);
              },
              runTest: async function test({ folder, },) {
                tested.push(folder,);
                return {
                  status: folder === 'package/two/core' ? 1 : 0,
                  output: folder === 'package/two/core' ? ' AssertionError: expected 1 to equal 2\n' : '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(built,).toStrictEqual([
              'package/shared/core',
              'package/broken/core',
            ],);
            expect(tested,).toStrictEqual([
              'package/one/core',
              'package/two/core',
            ],);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toStrictEqual([
              'passed',
              'failed',
              'failed',
            ],);
            expect(summaryLinesOf({ outcomes, },),).toContain('red package/broken/core: its build failed with exit status 1',);
            expect(outcomes[1]?.failingLines,).toStrictEqual([' AssertionError: expected 1 to equal 2',],);
          },
        },),
        it({
          name: 'builds a package as its own build target does, by its exception where one is named, after the tasks it needs, each run once',
          fn: async () => {
            /**
             What was built, run and tested, in order.
             */
            const done: string[] = [];
            /**
             What became of each package.
             */
            const outcomes = await testPackages({
              folders: [
                'package/whole/core',
                'package/apart/core',
                'package/script/core',
                'package/unbuilt/core',
                'package/plain/core',
                'package/first/core',
                'package/second/core',
                'package/refused/core',
              ],
              cwd: '/nowhere',
              needsOf: needsFrom({},),
              targetsOf: async function targets({ folder, },) {
                if (folder === 'package/plain/core') return targetsIn('',);
                // Most packages' whole build runs their JavaScript build; one here builds something else beside it.
                return targetsIn(folder === 'package/apart/core'
                  ? 'adhoc_tool(\n    name="build",\n)\nadhoc_tool(\n    name="build.js",\n)\n'
                  : 'adhoc_tool(\n    name="build",\n    execution_dependencies=[":build.js"],\n)\nadhoc_tool(\n    name="build.js",\n)\n',);
              },
              ownBuilds: [
                {
                  folder: 'package/script/core',
                  build: 'build.js',
                  reason: 'its whole build also makes an image',
                },
                {
                  folder: 'package/unbuilt/core',
                  build: 'none',
                  reason: 'its build needs a phone',
                },
              ],
              needs: [
                {
                  folder: 'package/first/core',
                  needs: ['task://package/tool/cli:build',],
                  reason: 'its tests run the tool',
                },
                {
                  folder: 'package/second/core',
                  needs: [
                    'task://package/tool/cli:build',
                    'image:registry.test/library/thing:1',
                  ],
                  reason: 'its tests run the tool in a container',
                },
                {
                  folder: 'package/refused/core',
                  needs: ['task://package/broken/cli:build',],
                  reason: 'its tests run a tool that does not build',
                },
              ],
              runNeeded: async function needed({ step, },) {
                done.push(`${step.kind} ${step.target}`,);
                return {
                  status: step.target.includes('broken',) ? 1 : 0,
                  output: '',
                };
              },
              runBuild: async function build({
                folder,
                useFullBuild,
              },) {
                done.push(`built ${folder} ${String(useFullBuild,)}`,);
                return {
                  status: 0,
                  stdout: '',
                };
              },
              runTest: async function test({ folder, },) {
                done.push(`tested ${folder}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(done,).toStrictEqual([
              'built package/whole/core true',
              'tested package/whole/core',
              'built package/apart/core false',
              'built package/apart/core true',
              'tested package/apart/core',
              'built package/script/core false',
              'tested package/script/core',
              'tested package/unbuilt/core',
              'tested package/plain/core',
              'task //package/tool/cli:build',
              'built package/first/core true',
              'tested package/first/core',
              'image registry.test/library/thing:1',
              'built package/second/core true',
              'tested package/second/core',
              'task //package/broken/cli:build',
            ],);
            expect(outcomes.at(-1,)?.reason,).toBe(
              '//package/broken/cli:build, which its tests need, failed with exit status 1',
            );
          },
        },),
        it({
          name: 'leaves the build to a test task that runs it, and type checks after that task',
          fn: async () => {
            /**
             What was built, type checked and tested, in order.
             */
            const done: string[] = [];
            await testPackages({
              folders: [
                'package/builds-first/core',
                'package/builds-half/core',
                'package/builds-apart/core',
              ],
              cwd: '/nowhere',
              needsOf: needsFrom({},),
              targetsOf: async function targets({ folder, },) {
                /**
                 What the test task runs after: the whole build, the JavaScript one alone, or none.
                 */
                const [after, needsBoth,] = folder === 'package/builds-first/core'
                  ? ['":build"', false,]
                  : folder === 'package/builds-half/core'
                    ? ['":build.js"', true,]
                    : ['', false,];
                return targetsIn([
                  `adhoc_tool(\n    name="build",\n${needsBoth ? '' : '    execution_dependencies=[":build.js"],\n'})\n`,
                  'adhoc_tool(\n    name="build.js",\n)\n',
                  `adhoc_tool(\n    name="test.unit",\n    execution_dependencies=[${after}],\n)\n`,
                  TYPE_CHECK_TARGET,
                ].join('',),);
              },
              runTypeCheck: async function typeCheck({ step, },) {
                done.push(`type checked ${step.target}`,);
                return {
                  status: 0,
                  output: 'TSFILE: /checkout/.cache/typescript/tsconfig.tsbuildinfo\n',
                };
              },
              runBuild: async function build({
                folder,
                useFullBuild,
              },) {
                done.push(`built ${folder} ${String(useFullBuild,)}`,);
                return {
                  status: 0,
                  stdout: '',
                };
              },
              runTest: async function test({ folder, },) {
                done.push(`tested ${folder}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(done,).toStrictEqual([
              'tested package/builds-first/core',
              'type checked //package/builds-first/core:lint:types',
              // A test task that runs one of two builds leaves both to the loop.
              'built package/builds-half/core false',
              'built package/builds-half/core true',
              'type checked //package/builds-half/core:lint:types',
              'tested package/builds-half/core',
              'built package/builds-apart/core true',
              'type checked //package/builds-apart/core:lint:types',
              'tested package/builds-apart/core',
            ],);
          },
        },),
        it({
          name: 'type checks a package before its tests, names it red for a type error or a silent check, and builds a package with no tests only for what it imports',
          fn: async () => {
            /**
             What was built, type checked and tested, in order.
             */
            const done: string[] = [];
            /**
             What became of each package.
             */
            const outcomes = await testPackages({
              folders: [
                'package/broken-types/core',
                'package/silent-types/core',
                'package/types-only/core',
                'package/imports-itself/core',
              ],
              cwd: '/nowhere',
              needsOf: needsFrom({
                'package/imports-itself/core': {
                  ownOutput: true,
                  generatedSource: false,
                  dependencyFolders: [],
                },
              },),
              targetsOf: async function targets({ folder, },) {
                /**
                 Whether the package declares unit tests as well.
                 */
                const tested = (folder === 'package/broken-types/core') || (folder === 'package/silent-types/core');
                return targetsIn(`adhoc_tool(\n    name="build",\n)\n${TYPE_CHECK_TARGET}${tested ? TEST_TARGET : ''}`,);
              },
              runTypeCheck: async function typeCheck({ step, },) {
                done.push(`type checked ${step.target}`,);
                if (step.target.includes('broken-types',)) return {
                  status: 1,
                  output: 'src/a.ts(1,14): error TS2322: Type \'string\' is not assignable to type \'number\'.\n',
                };
                return {
                  status: 0,
                  output: step.target.includes('silent-types',) ? '' : 'TSFILE: /checkout/.cache/typescript/tsconfig.tsbuildinfo\n',
                };
              },
              runBuild: async function build({
                folder,
                useFullBuild,
              },) {
                done.push(`built ${folder} ${String(useFullBuild,)}`,);
                return {
                  status: 0,
                  stdout: '',
                };
              },
              runTest: async function test({ folder, },) {
                done.push(`tested ${folder}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(done,).toStrictEqual([
              'built package/broken-types/core true',
              'type checked //package/broken-types/core:lint:types',
              'tested package/broken-types/core',
              'built package/silent-types/core true',
              'type checked //package/silent-types/core:lint:types',
              'tested package/silent-types/core',
              'type checked //package/types-only/core:lint:types',
              'built package/imports-itself/core undefined',
              'type checked //package/imports-itself/core:lint:types',
            ],);
            expect(outcomes.map(function reasonOf(outcome,) {
              return outcome.reason;
            },),).toStrictEqual([
              'its type check ended with exit status 1; the end of its output: src/a.ts(1,14): error TS2322: Type \'string\' is not assignable to type \'number\'.',
              'its type check printed no line of the TypeScript compiler',
              '',
              '',
            ],);
            expect(outcomes[0]?.failingLines,).toStrictEqual([
              'src/a.ts(1,14): error TS2322: Type \'string\' is not assignable to type \'number\'.',
            ],);
            // What the job's last step prints runs the check that failed, not the tests that passed.
            expect(outcomes.map(function redTasksOf(outcome,) {
              return outcome.redTasks;
            },),).toStrictEqual([
              ['//package/broken-types/core:lint:types',],
              ['//package/silent-types/core:lint:types',],
              [],
              [],
            ],);
            // A check the leg stopped is named as stopped, whatever status the stopping left.
            expect(typeCheckRedReasonOf({
              run: {
                status: 1,
                output: '',
                stoppedAfterMilliseconds: 2_000,
              },
              prints: true,
            },),).toBe('its type check was stopped after running for 2 s',);
            // The compiler run by itself prints nothing on a pass, so its status alone answers.
            expect(typeCheckRedReasonOf({
              run: {
                status: 0,
                output: '',
              },
              prints: false,
            },),).toBe('',);
            // A run a signal ended is named by its signal, with the end of its output.
            expect(typeCheckRedReasonOf({
              run: {
                status: 1,
                signal: 'SIGKILL',
                output: 'a line before the end\nlast line of the output\n',
              },
              prints: true,
            },),).toBe('its type check ended with signal SIGKILL; the end of its output: a line before the end | last line of the output',);
            // A silent check whose workspace step Pants retried after a filesystem change during the run passed: the
            // lines are the pi-plugin type check of GitHub run 53217084860 (job 164802252100), whose compiler step
            // Pants started twice and completed twice while printing no TSFILE line on the accepted attempt.
            expect(typeCheckRedReasonOf({
              run: {
                status: 0,
                output: [
                  '23:48:14.82 [INFO] Starting: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:_lint.types_step_0',
                  '23:48:15.41 [INFO] Completed: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:_lint.types_step_0 (0.6s)',
                  '23:48:15.47 [INFO] Filesystem changed during run: retrying `@rule(pants.core.util_rules.adhoc_process_support.run_prepared_adhoc_process(environment:workspace))` in 500ms...',
                  '23:48:15.97 [INFO] Starting: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:_lint.types_step_0',
                  '23:48:16.13 [INFO] Completed: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:_lint.types_step_0 (0.2s)',
                  '23:48:16.18 [INFO] Starting: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:lint.types',
                  '23:48:16.60 [INFO] Completed: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:lint.types (0.4s)',
                  '',
                ].join('\n',),
              },
              prints: true,
            },),).toBe('',);
            // A silent check with no such retry stays red, and the sentence carries the end of its output.
            expect(typeCheckRedReasonOf({
              run: {
                status: 0,
                output: '23:48:16.60 [INFO] Completed: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:lint.types (0.4s)\n',
              },
              prints: true,
            },),).toBe('its type check printed no line of the TypeScript compiler; the end of its output: 23:48:16.60 [INFO] Completed: Running the `adhoc_tool` at package/pi-plugin/qwen-token-plan-individual:lint.types (0.4s)',);
          },
        },),
        it({
          name: 'starts no package after its time ran out and names each one it did not look at as red',
          fn: async () => {
            /**
             The moment the stand-in clock reads, which each test run moves on.
             */
            const clock = { at: 0, };
            /**
             What became of each package.
             */
            const outcomes = await testPackages({
              folders: [
                'package/slow/core',
                'package/next/core',
              ],
              cwd: '/nowhere',
              deadline: 10,
              now: function now() {
                return clock.at;
              },
              needsOf: needsFrom({},),
              runTest: async function test() {
                clock.at = 20;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toStrictEqual([
              'passed',
              'not-looked-at',
            ],);
          },
        },),
        it({
          name: 'runs big packages one after another before any small package starts',
          fn: async () => {
            /**
             What happened, in order.
             */
            const events: string[] = [];
            /**
             How many packages are running now.
             */
            let active = 0;
            /**
             How many big packages have ended.
             */
            let bigEnded = 0;
            /**
             Whether a big package ran beside another package.
             */
            let bigBesideOther = false;
            /**
             Whether a small package started before both big packages ended.
             */
            let smallBeforeBigEnded = false;
            /**
             The folders whose measured time is over the border.
             */
            const bigFolders = new Set([
              'package/no-measure/first',
              'package/no-measure/second',
            ],);
            await testPackages({
              folders: [
                'package/fs-path/core',
                'package/no-measure/first',
                'package/no-measure/second',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function noTimeJudging() {
                return [];
              },
              runTest: async function test({ folder, },) {
                active += 1;
                events.push(`start ${folder}`,);
                if (bigFolders.has(folder,)) {
                  if (active > 1) bigBesideOther = true;
                  await new Promise(function wait(resolve) {
                    setTimeout(resolve, 1,);
                  },);
                  events.push(`end ${folder}`,);
                  bigEnded += 1;
                }
                else if (bigEnded < bigFolders.size) smallBeforeBigEnded = true;
                active -= 1;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(events.filter(function isBigStart(event: string,) {
              return bigFolders.has(event.slice('start '.length,),);
            },),).toStrictEqual([
              'start package/no-measure/first',
              'start package/no-measure/second',
            ],);
            expect(events.filter(function isBigEnd(event: string,) {
              return bigFolders.has(event.slice('end '.length,),);
            },),).toStrictEqual([
              'end package/no-measure/first',
              'end package/no-measure/second',
            ],);
            expect(bigBesideOther,).toBe(false,);
            expect(smallBeforeBigEnded,).toBe(false,);
          },
        },),
        it({
          name: 'runs small packages beside each other',
          fn: async () => {
            /**
             How many packages are running now.
             */
            let active = 0;
            /**
             Whether both small packages ran at the same moment.
             */
            let overlapped = false;
            /**
             Releases both stand-in runs.
             */
            const gate = Promise.withResolvers<void>();
            // A machine that runs one package at a time starts only one, so a bound ends the wait and the checks fail.
            const bound = setTimeout(
              gate.resolve,
              LONGEST_WAIT_TO_MEET_MILLISECONDS,
            );
            await testPackages({
              folders: [
                'package/fs-path/core',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function noTimeJudging() {
                return [];
              },
              runTest: async function test() {
                active += 1;
                if (active === 2) {
                  overlapped = true;
                  gate.resolve();
                }
                await gate.promise;
                active -= 1;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            clearTimeout(bound,);
            expect(overlapped,).toBe(true,);
          },
        },),
        it({
          name: 'prints each package\'s output as one group when it ends, with a red package beside a green one',
          fn: async () => {
            /**
             Lines the step printed to standard output.
             */
            const printed: string[] = [];
            /**
             Lines the step printed to standard error.
             */
            const printedErrors: string[] = [];
            /**
             How many packages are running now.
             */
            let active = 0;
            /**
             Whether both packages ran at the same moment.
             */
            let overlapped = false;
            /**
             How many groups were printed while both packages were still running.
             */
            let groupsWhileRunning = -1;
            /**
             Releases both stand-in test runs.
             */
            const gate = Promise.withResolvers<void>();
            // A machine that runs one package at a time starts only one, so a bound ends the wait and the checks fail.
            const bound = setTimeout(
              gate.resolve,
              LONGEST_WAIT_TO_MEET_MILLISECONDS,
            );
            /**
             What became of each package.
             */
            const outcomes = await testPackages({
              folders: [
                'package/fs-path/core',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function noTimeJudging() {
                return [];
              },
              runTest: async function test(request) {
                const { folder, } = request;
                /**
                 Where the stand-in run writes its output.
                 */
                const { write, } = request as {
                  readonly write?: (text: string,) => void;
                };
                active += 1;
                if (active === 2) {
                  overlapped = true;
                  groupsWhileRunning = printed.filter(function isGroup(line: string,): boolean {
                    return line.startsWith('::group::',);
                  },).length;
                }
                write?.(`${folder} first line\n`,);
                write?.(`${folder} second line`,);
                await gate.promise;
                write?.(`\n${folder} tail\n`,);
                active -= 1;
                if (folder === 'package/pipe/core') {
                  return {
                    status: 1,
                    output: `${folder} AssertionError: expected 1 to equal 2\n`,
                  };
                }
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function keep(line: string,) {
                printed.push(line,);
              },
              printError: function keepError(line: string,) {
                printedErrors.push(line,);
              },
            },);
            clearTimeout(bound,);
            expect(overlapped,).toBe(true,);
            expect(groupsWhileRunning,).toBe(0,);
            expect(outcomes.map(function verdictOf(outcome,) {
              return outcome.verdict;
            },),).toStrictEqual([
              'passed',
              'failed',
            ],);
            for (const [folder,] of [
              ['package/fs-path/core',],
              ['package/pipe/core',],
            ] as const) {
              /**
               Where this package's group starts.
               */
              const start = printed.findIndex(function isStart(line: string,): boolean {
                return line.startsWith(`::group::${folder} `,);
              },);
              /**
               Where this package's group ends.
               */
              const end = printed.indexOf('::endgroup::', start,);
              expect(start,).toBeGreaterThanOrEqual(0,);
              expect(end,).toBeGreaterThan(start,);
              expect(printed.slice(
                end + 1,
              ),).not.toContainEqual(expect.stringContaining(`${folder} `,),);
              expect(printed.slice(
                start + 1,
                end,
              ),).toStrictEqual([
                `${folder} first line`,
                `${folder} second line`,
                `${folder} tail`,
              ],);
            }
            expect(printedErrors.some(function namesRed(line: string,): boolean {
              return line.includes('::error::package/pipe/core is red: its test task ended with exit status 1',);
            },),).toBe(true,);
            expect(summaryLinesOf({ outcomes, },),).toContain('1 package(s) passed, 1 red',);
          },
        },),
        it({
          name: 'counts a package without a measured time as big',
          fn: async () => {
            /**
             What happened, in order.
             */
            const events: string[] = [];
            await testPackages({
              folders: [
                'package/fs-path/core',
                'package/no-measure/core',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function noTimeJudging() {
                return [];
              },
              runTest: async function test({ folder, },) {
                events.push(`start ${folder}`, `end ${folder}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(events[0],).toBe('start package/no-measure/core',);
            expect(events.indexOf('end package/no-measure/core',),).toBeLessThan(events.indexOf('start package/fs-path/core',),);
          },
        },),
        it({
          name: 'reports a measured time only when no package ran beside it',
          fn: async () => {
            /**
             Packages whose measured time was reported.
             */
            const reported: string[] = [];
            /**
             A clock that moves on by `step` each time it is read.
             */
            const clock = {
              at: 0,
              step: 0,
            };
            /**
             Keeps each reported package.
             */
            function reportMeasuredTime(request: { readonly item: string; },): void {
              reported.push(request.item,);
            }
            /**
             Runs the given folders with no real tests.
             */
            async function reportOf(folders: readonly string[],): Promise<void> {
              await testPackages({
                folders,
                cwd: '/nowhere',
                processors: 4,
                totalMemoryBytes: 16 * GIBIBYTE,
                needsOf: needsFrom({},),
                needs: [],
                ownBuilds: [],
                timeJudgingTestPackagesOf: async function noTimeJudging() {
                  return [];
                },
                runTest: async function test() {
                  return {
                    status: 0,
                    output: '',
                  };
                },
                now: function read() {
                  clock.at += clock.step;
                  return clock.at;
                },
                reportMeasuredTime,
                print: function ignore() {},
                printError: function ignore() {},
              },);
            }
            await reportOf([
              'package/fs-path/core',
              'package/no-measure/core',
              'package/pipe/core',
            ],);
            expect(reported,).toStrictEqual(['package/no-measure/core',],);
            reported.length = 0;
            await reportOf(['package/fs-path/core',],);
            expect(reported,).toStrictEqual(['package/fs-path/core',],);
            reported.length = 0;
            await reportOf([
              'package/fs-path/core',
              'package/pipe/core',
            ],);
            expect(reported,).toStrictEqual([],);
            clock.step = 2 * PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS;
            await reportOf([
              'package/fs-path/core',
              'package/pipe/core',
            ],);
            expect(reported,).toHaveLength(2,);
          },
        },),
        it({
          name: 'runs a small package with a time-judging test alone, before other small packages',
          fn: async () => {
            /**
             What happened, in order.
             */
            const events: string[] = [];
            /**
             How many packages are running now.
             */
            let active = 0;
            /**
             Whether the time-judging package ran beside another package.
             */
            let speedBesideOthers = false;
            /**
             How many times the checkout's time-judging packages were read.
             */
            let reads = 0;
            await testPackages({
              folders: [
                'package/fs-path/core',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function speedPackages() {
                reads += 1;
                return ['package/pipe/core',];
              },
              runTest: async function test({ folder, },) {
                active += 1;
                if ((folder === 'package/pipe/core') && (active > 1)) speedBesideOthers = true;
                events.push(`start ${folder}`,);
                await new Promise(function wait(resolve) {
                  setTimeout(resolve, 10,);
                },);
                events.push(`end ${folder}`,);
                active -= 1;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },);
            expect(reads,).toBe(1,);
            expect(speedBesideOthers,).toBe(false,);
            expect(events,).toStrictEqual([
              'start package/pipe/core',
              'end package/pipe/core',
              'start package/fs-path/core',
              'end package/fs-path/core',
            ],);
          },
        },),
        it({
          name: 'runs every package alone and says so when the time-judging test read fails',
          fn: async () => {
            /**
             What happened, in order.
             */
            const events: string[] = [];
            /**
             How many packages are running now.
             */
            let active = 0;
            /**
             Whether two packages ran at once.
             */
            let overlapped = false;
            /**
             Lines the step printed.
             */
            const printed: string[] = [];
            await testPackages({
              folders: [
                'package/fs-path/core',
                'package/pipe/core',
              ],
              cwd: '/nowhere',
              processors: 4,
              totalMemoryBytes: 16 * GIBIBYTE,
              needsOf: needsFrom({},),
              needs: [],
              ownBuilds: [],
              timeJudgingTestPackagesOf: async function failedRead() {
                return TIME_JUDGING_READ_FAILED;
              },
              runTest: async function test({ folder, },) {
                active += 1;
                if (active > 1) overlapped = true;
                events.push(`start ${folder}`,);
                await new Promise(function wait(resolve) {
                  setTimeout(resolve, 10,);
                },);
                events.push(`end ${folder}`,);
                active -= 1;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function keep(line: string,) {
                printed.push(line,);
              },
              printError: function keepError(line: string,) {
                printed.push(line,);
              },
            },);
            expect(overlapped,).toBe(false,);
            expect(events,).toStrictEqual([
              'start package/fs-path/core',
              'end package/fs-path/core',
              'start package/pipe/core',
              'end package/pipe/core',
            ],);
            expect(printed.some(function saysAlone(line: string,): boolean {
              return line.includes('every package runs alone',);
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: runStreamed.name,
      children: [
        it({
          name: 'stops a task that outlasts its limit, with the process it started, and says so',
          fn: async () => {
            /**
             A program that starts a child of its own and ends for neither.
             */
            const run = await runStreamed({
              file: process.execPath,
              args: [
                '--eval',
                'require("node:child_process").spawn(process.execPath, ["--eval", "setTimeout(() => {}, 60_000)"], { stdio: "inherit" }); setTimeout(() => {}, 60_000)',
              ],
              cwd: process.cwd(),
              limitMilliseconds: 500,
            },);
            expect(redReasonOf({ run, },),).toBe('its test task was stopped after running for 0.5 s',);
          },
        },),
        it({
          name: 'leaves a task its own time limit when the step gives none, and reports no step stop',
          fn: async () => {
            const run = await runStreamed({
              file: process.execPath,
              args: ['--eval', 'process.stdout.write("done")'],
              cwd: process.cwd(),
              limitMilliseconds: TASK_ENDS_ITSELF,
            },);
            expect(run.status,).toBe(0,);
            expect(run.output,).toBe('done',);
            expect(run.stoppedAfterMilliseconds,).toBeUndefined();
          },
        },),
        it({
          name: 'keeps the signal a program ended with, beside the status it leaves',
          fn: async () => {
            const run = await runStreamed({
              file: process.execPath,
              args: [
                '--eval',
                'process.kill(process.pid, "SIGKILL")',
              ],
              cwd: process.cwd(),
              limitMilliseconds: TASK_ENDS_ITSELF,
            },);
            expect(run.signal,).toBe('SIGKILL',);
            expect(run.status,).toBe(1,);
            expect(run.stoppedAfterMilliseconds,).toBeUndefined();
          },
        },),
        it({
          name: 'stops what a task started in a group of its own, as Pants starts its tasks',
          fn: async () => {
            for await (const run of runsUnderGrowingLimits()) {
              // A busy machine can pass a short limit before the program has started anything, so the next is longer.
              if (!run.output
                .includes(HOLDER_MARK,)) continue;
              expect(run.stoppedAfterMilliseconds,).toBeGreaterThan(0,);
              // Its output ended because the process that held it was gone, not because the run gave up on it.
              expect(run.output,).not
                .toContain(STILL_HELD_MARK,);
              return;
            }
            throw new Error('the program started nothing under any limit',);
          },
        },),
        it({
          name: 'ends although a process that a finished program left running still holds its output',
          fn: async () => {
            /**
             A program that ends at once and leaves a process that never does.
             */
            const run = await runStreamed({
              file: process.execPath,
              args: [
                '--eval',
                `${STARTS_A_HOLDER} holder.unref();`,
              ],
              cwd: process.cwd(),
              heldOutputMilliseconds: SHORT_HELD_OUTPUT_MILLISECONDS,
            },);
            process.kill(
              Number(run.output
                .split(HOLDER_MARK,)[1]
                ?.split('\n',)[0],),
              'SIGKILL',
            );
            expect(run.output,).toContain(STILL_HELD_MARK,);
            expect(run.status,).toBe(0,);
          },
        },),
        it({
          name: 'prints a line longer than the limit cut, whichever pieces it arrives in, and the lines around it whole',
          fn: async () => {
            /**
             What was passed on.
             */
            const printed: string[] = [];
            /**
             A writer that keeps eight characters of a line.
             */
            const print = boundedLinesWriter({
              limit: 8,
              write: function keep(text: string,) {
                printed.push(text,);
              },
            },);
            print('short\nabcdef',);
            print('ghijkl',);
            print('mnop\nnext\n',);
            expect(printed.join('',),).toBe('short\nabcdefgh [the rest of this line is not printed]\nnext\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'the environment of a task',
      children: [
        it({
          name: 'holds the variables given beside this process\'s own, and adds none when none is given',
          fn: async () => {
            /**
             Prints the variable and whether the process kept its search path.
             */
            const script = 'process.stdout.write((process.env.STATED_ABSENCE || "unset") + " " + (process.env.PATH ? "path" : "no path"))';
            expect((await runStreamed({
              file: process.execPath,
              args: [
                '--eval',
                script,
              ],
              cwd: process.cwd(),
              environment: { STATED_ABSENCE: '1', },
            },)).output,).toBe('1 path',);
            expect((await runStreamed({
              file: process.execPath,
              args: [
                '--eval',
                script,
              ],
              cwd: process.cwd(),
            },)).output,).toBe('unset path',);
          },
        },),
      ],
    },),
    describe({
      name: redReasonOf.name,
      children: [
        it({
          name: 'reads a run in which Pants ran no target as red although it ended with status 0',
          fn: async () => {
            expect(redReasonOf({
              run: {
                status: 0,
                output: 'No codegen files/targets matched.\n',
              },
            },),).toBe('its test task ran no target',);
            expect(redReasonOf({
              run: {
                status: 0,
                output: '',
              },
            },),).toBe('',);
            expect(redReasonOf({
              run: {
                status: 1,
                signal: 'SIGTERM',
                output: '',
              },
            },),).toBe('its test task ended with signal SIGTERM',);
            expect(partRedReasonOf({
              run: {
                status: 1,
                signal: 'SIGTERM',
                output: '',
              },
            },),).toBe('its part ended with signal SIGTERM',);
          },
        },),
      ],
    },),
    describe({
      name: failingLinesOf.name,
      children: [
        it({
          name: 'names the failed file and the assertion before the error lines a passing test printed on purpose',
          fn: async () => {
            expect(failingLinesOf({
              output: [
                '[error] an expected error path',
                'unit test file failed: src/a.unit.test.ts',
                'AssertionError: expected 1 to equal 2',
              ].join('\n',),
            },),).toStrictEqual([
              'unit test file failed: src/a.unit.test.ts',
              'AssertionError: expected 1 to equal 2',
              '[error] an expected error path',
            ],);
          },
        },),
      ],
    },),
  ],
},);
