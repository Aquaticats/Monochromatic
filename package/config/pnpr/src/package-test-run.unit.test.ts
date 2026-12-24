/**
 Unit tests for running a package's own tests before the registry takes it.

 @module
 */

import {
  describe,
  expect,
  it,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  failingTestLines,
  PackageTestsFailedError,
  PackageTestsNotRunError,
  runAndForward,
  type TaskRunResult,
  testIfDeclared,
  type WorkspaceEntry,
} from '../dist/final/node/index.mjs';

import {
  BUILD_WITH_UNIT_TEST,
  BUILD_WITHOUT_TEST,
  caughtBy,
  FAILED_TEST_OUTPUT,
  FAILING_LINES,
  fixtureRepository,
  NO_TEST_FILE_LINE,
  NOTHING_RUN_LINE,
} from './package-test-fixtures.ts';

//region Fixtures

/**
 Package the cases test.
 */
const ENTRY: WorkspaceEntry = {
  name: '@monochromatic-dev/example-core',
  directory: 'package/example/core',
  manifest: { name: '@monochromatic-dev/example-core', },
};

/**
 Command the publish program runs for {@link ENTRY}.
 */
const COMMAND = 'pants --no-pantsd export-codegen //package/example/core:test.unit';

/**
 One call the program made to run a task.
 */
type Call = {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
};

/**
 What one run of {@link testIfDeclared} did.
 */
type Observed = {
  readonly calls: readonly Call[];
  readonly root: string;
  readonly caught: unknown;
  readonly warnings: readonly string[];
};

/**
 Tests {@link ENTRY} in a disposable repository, answering every task run with the given result.

 @param context - Test context, whose sandbox records warnings.

 @param buildText - The package's `BUILD`.

 @param result - What the task run shows.

 @returns The calls made, the error thrown and the warnings logged.

 @example
 ```ts
 await observe({ context, buildText: BUILD_WITH_UNIT_TEST, result: { succeeded: true, lines: [] } });
 ```
 */
async function observe(
  {
    context,
    buildText,
    result,
  }: {
    readonly context: TestContext;
    readonly buildText: string;
    readonly result: TaskRunResult;
  },
): Promise<Observed> {
  await using repository = await fixtureRepository({ [`${ENTRY.directory}/BUILD`]: buildText, },);
  const warning = context.sinon.spy(
    console,
    'warn',
  );
  const calls: Call[] = [];
  const caught = await caughtBy(async () => {
    await testIfDeclared({
      entry: ENTRY,
      repositoryRoot: repository.root,
      run: async function record(call,) {
        calls.push(call,);
        return result;
      },
    },);
  },);
  return {
    calls,
    root: repository.root,
    caught,
    warnings: warning.getCalls()
      .map(function toText(call,) {
        return String(call.args[0],);
      },),
  };
}

//endregion Fixtures

await describe({
  name: '',
  // The logger writes on a microtask and may join two cases' warnings into one call, so each case runs alone.
  concurrency: 1,
  children: [
    describe({
      name: testIfDeclared.name,
      children: [
        it({
          name: 'runs the package test.unit task from the repository root',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: true,
                lines: [],
              },
            },);
            expect(observed.caught,).toBeUndefined();
            expect(observed.calls,).toEqual([{
              program: 'pants',
              args: [
                '--no-pantsd',
                'export-codegen',
                '//package/example/core:test.unit',
              ],
              cwd: observed.root,
            },],);
          },
        },),
        it({
          name: 'runs a run_shell_command test with pants run',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: 'run_shell_command(\n    name="test.unit",\n    command="true",\n)\n',
              result: {
                succeeded: true,
                lines: [],
              },
            },);
            expect(observed.calls[0]?.args,).toEqual([
              '--no-pantsd',
              'run',
              '//package/example/core:test.unit',
            ],);
          },
        },),
        it({
          name: 'throws an error naming the command and each failing test when the task fails',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: false,
                lines: FAILED_TEST_OUTPUT,
              },
            },);
            expect(observed.caught,).toBeInstanceOf(PackageTestsFailedError,);
            const message = String(observed.caught,);
            expect(message,).toContain(COMMAND,);
            for (const line of FAILING_LINES)
              expect(message,).toContain(line,);
          },
        },),
        it({
          name: 'says so when a failed task names no test',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: false,
                lines: [],
              },
            },);
            expect(observed.caught,).toBeInstanceOf(PackageTestsFailedError,);
            expect(String(observed.caught,),).toContain('names no failing test',);
            expect(String(observed.caught,),).toContain(COMMAND,);
          },
        },),
        it({
          name: 'does not count a command that exited 0 having run nothing as tested',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: true,
                lines: [NOTHING_RUN_LINE,],
              },
            },);
            expect(observed.caught,).toBeInstanceOf(PackageTestsNotRunError,);
          },
        },),
        it({
          name: 'lets a package with no test target through, naming it in a log line, without running anything',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITHOUT_TEST,
              result: {
                succeeded: false,
                lines: [],
              },
            },);
            expect(observed.caught,).toBeUndefined();
            expect(observed.calls,).toEqual([],);
            expect(observed.warnings.join('\n',),).toContain(`${ENTRY.name}: untested: `,);
          },
        },),
        it({
          name: 'names a package whose test task ran no test file in a log line',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: true,
                lines: [NO_TEST_FILE_LINE,],
              },
            },);
            expect(observed.caught,).toBeUndefined();
            expect(observed.warnings.join('\n',),).toContain(`${ENTRY.name}: untested: `,);
          },
        },),
        it({
          name: 'logs no untested line for a package whose tests passed',
          fn: async (context,) => {
            const observed = await observe({
              context,
              buildText: BUILD_WITH_UNIT_TEST,
              result: {
                succeeded: true,
                lines: [],
              },
            },);
            expect(observed.warnings.join('\n',),).not
              .toContain(`${ENTRY.name}: untested: `,);
          },
        },),
      ],
    },),
    describe({
      name: failingTestLines.name,
      children: [
        it({
          name: 'keeps each failed test, suite and file line once, without Pants prefixes or quoted source',
          fn: async () => {
            expect(failingTestLines(FAILED_TEST_OUTPUT,),).toEqual(FAILING_LINES,);
          },
        },),
      ],
    },),
    describe({
      name: runAndForward.name,
      children: [
        it({
          name: 'keeps what the program printed on both streams and reports exit 0',
          fn: async () => {
            const result = await runAndForward({
              program: process.execPath,
              args: [
                '-e',
                'console.log("to stdout"); console.error("to stderr");',
              ],
              cwd: import.meta.dirname,
            },);
            expect(result.succeeded,).toBe(true,);
            expect(result.lines
              .toSorted(),).toEqual([
                'to stderr',
                'to stdout',
              ],);
          },
        },),
        it({
          name: 'reports a failed program and still keeps what it printed',
          fn: async () => {
            const result = await runAndForward({
              program: process.execPath,
              args: [
                '-e',
                'console.log("before failing"); process.exitCode = 1;',
              ],
              cwd: import.meta.dirname,
            },);
            expect(result,).toEqual({
              succeeded: false,
              lines: ['before failing',],
            },);
          },
        },),
        it({
          name: "starts the program without GitHub's ID token request variables",
          fn: async (context,) => {
            // The sandbox puts the real environment back when the case ends.
            context.sinon.replace(
              process,
              'env',
              {
                ...process.env,
                ACTIONS_ID_TOKEN_REQUEST_URL: 'stand-in-not-an-endpoint',
                ACTIONS_ID_TOKEN_REQUEST_TOKEN: 'stand-in-not-a-credential',
              },
            );
            const result = await runAndForward({
              program: process.execPath,
              args: [
                '-e',
                'console.log(Object.keys(process.env).filter((name) => name.startsWith("ACTIONS_ID_TOKEN_REQUEST_")).length);',
              ],
              cwd: import.meta.dirname,
            },);
            expect(result.lines,).toEqual(['0',],);
          },
        },),
      ],
    },),
  ],
},);
